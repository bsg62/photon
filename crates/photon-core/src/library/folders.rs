use super::Library;
use crate::edit::{Crop, Edit};
use crate::media::fingerprint;
use crate::paths;
use crate::{Error, Result};
use rusqlite::{OptionalExtension, Row, params};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedFolder {
    pub id: i64,
    pub path: String,
    pub online: bool,
}

/// The outcome of [`Library::relocate_watched_folder`]: the updated watched folder, its
/// previous root path (so the watcher can unregister it), and the `(old_key, new_key)`
/// thumbnail keys of every item whose path changed (so the cache can rename its files).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelocatedFolder {
    pub watched: WatchedFolder,
    pub old_path: String,
    pub moved_thumbs: Vec<(u64, u64)>,
    /// False when the new path is identical to the stored path and nothing was rewritten.
    pub changed: bool,
}

/// `watched_photo_counts`' query, shared with its plan test. The `+` keeps the planner from
/// walking `items_size` to find the live photos; see `library/mod.rs`.
const WATCHED_PHOTO_COUNTS_SQL: &str =
    "SELECT f.watched_id, count(*) FROM items i JOIN folders f ON f.id = i.folder_id
     WHERE +i.missing_since IS NULL
     GROUP BY f.watched_id";

impl Library {
    /// Registers a folder to watch after validating it. The path is canonicalised, and adding
    /// an already watched folder returns the existing entry. A folder that contains or sits
    /// inside another watched folder is refused, as is anything equal to or inside
    /// photon's own directories in `excluded`.
    pub fn add_watched_folder(&self, path: &Path, excluded: &[PathBuf]) -> Result<WatchedFolder> {
        let canonical =
            paths::canonicalize(path).map_err(|_| Error::FolderNotFound(path.to_path_buf()))?;
        if !canonical.is_dir() {
            return Err(Error::NotAFolder(path.to_path_buf()));
        }
        for ex in excluded {
            let ex = paths::canonicalize(ex).unwrap_or_else(|_| ex.clone());
            if paths::is_within(&canonical, &ex) {
                return Err(Error::FolderExcluded {
                    path: ex.display().to_string(),
                });
            }
        }
        for existing in self.watched_folders()? {
            let existing_path = Path::new(&existing.path);
            if paths::same_path(&canonical, existing_path) {
                return Ok(existing);
            }
            if paths::overlaps(&canonical, existing_path) {
                return Err(Error::FolderOverlap {
                    existing: existing.path,
                });
            }
        }
        let path_str = canonical
            .to_str()
            .ok_or_else(|| Error::NonUtf8Path(canonical.clone()))?;
        self.register_watched_folder(path_str)
    }

    /// Inserts a watched-folder row as given, without validation. Used by
    /// `add_watched_folder` and by tests that work with synthetic paths.
    pub(crate) fn register_watched_folder(&self, path: &str) -> Result<WatchedFolder> {
        let conn = self.writer();
        conn.execute(
            "INSERT OR IGNORE INTO watched_folders (path) VALUES (?1)",
            params![path],
        )?;
        let watched = conn.query_row(
            "SELECT id, path, online FROM watched_folders WHERE path = ?1",
            params![path],
            row_to_watched,
        )?;
        Ok(watched)
    }

    pub fn watched_folders(&self) -> Result<Vec<WatchedFolder>> {
        let conn = self.reader()?;
        let mut stmt =
            conn.prepare("SELECT id, path, online FROM watched_folders ORDER BY path")?;
        let rows = stmt
            .query_map([], row_to_watched)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Photos per watched folder, keyed by watched id. A root with no photos is absent.
    ///
    /// Soft-deleted items are left out so the figure agrees with the All view; an offline
    /// root's items are not soft-deleted, so its count survives the drive going away.
    pub fn watched_photo_counts(&self) -> Result<Vec<(i64, i64)>> {
        let conn = self.reader()?;
        let mut stmt = conn.prepare(WATCHED_PHOTO_COUNTS_SQL)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn set_watched_online(&self, id: i64, online: bool) -> Result<()> {
        self.writer().execute(
            "UPDATE watched_folders SET online = ?2 WHERE id = ?1",
            params![id, online],
        )?;
        Ok(())
    }

    /// Forgets a watched folder and everything indexed under it. Files on disk are untouched.
    pub fn remove_watched_folder(&self, id: i64) -> Result<()> {
        let mut conn = self.writer();
        let tx = conn.transaction()?;
        let removed = tx.execute("DELETE FROM watched_folders WHERE id = ?1", params![id])?;
        if removed > 0 {
            // The cascade takes every item under it, and their thumbnails with no item are
            // garbage the next collection has to know to look for.
            super::settings::bump_thumb_gc_epoch(&tx)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// How many of the photos of watched folder `id` are where a relocation to `new_root`
    /// would look for them. Nothing is looked for when it is the folder's own path.
    fn photos_there(&self, id: i64, new_root: &Path) -> Result<There> {
        let photos: Vec<(String, bool)> = {
            let conn = self.reader()?;
            let old_root: Option<String> = conn
                .query_row(
                    "SELECT path FROM watched_folders WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(old_root) = old_root.filter(|old| Path::new(old) != new_root) else {
                return Ok(There::default());
            };
            let mut stmt = conn.prepare(
                "SELECT i.path, i.missing_since IS NULL
                 FROM items i JOIN folders f ON f.id = i.folder_id
                 WHERE f.watched_id = ?1",
            )?;
            let rows = stmt
                .query_map(params![id], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            (rows.into_iter())
                .filter_map(|(path, live)| Some((rebase_path(&path, &old_root, new_root)?, live)))
                .collect()
        };
        let mut listings = Listings::default();
        let mut there = There::default();
        for (path, live) in &photos {
            let found = listings.hold(Path::new(path));
            there.any |= found;
            there.found += usize::from(found && *live);
            there.total += usize::from(*live);
        }
        Ok(there)
    }

    /// Re-roots a watched folder and every folder and item under it to `new_path` in one
    /// transaction, keeping every row id so albums, user keywords, edits, faces, people,
    /// hidden flags, folder aliases and `last_folder` survive moving a drive or copying
    /// `library.db` to another machine.
    ///
    /// `new_path` must exist as a directory, lie outside `excluded`, and not overlap any
    /// *other* watched folder. At least one photo of the folder has to be there: the scans
    /// that follow mark what they do not find missing and then purge it, so a folder picked
    /// by mistake would cost every photo its albums, edits and people. Where only some are,
    /// the others would be purged the same way, so the user is told how many and asked
    /// (`PartialCopy`): `agreed` is how many they have agreed to lose, nought until asked.
    /// More than that missing is asked about again - a drive may be failing, or half mounted.
    ///
    /// Relocating to the exact stored path writes nothing. Whether the folder is online is
    /// the scan's to say: a mount point can be there with no drive in it.
    pub fn relocate_watched_folder(
        &self,
        id: i64,
        new_path: &Path,
        excluded: &[PathBuf],
        agreed: usize,
    ) -> Result<RelocatedFolder> {
        let canonical = paths::canonicalize(new_path)
            .map_err(|_| Error::FolderNotFound(new_path.to_path_buf()))?;
        if !canonical.is_dir() {
            return Err(Error::NotAFolder(new_path.to_path_buf()));
        }
        for ex in excluded {
            let ex = paths::canonicalize(ex).unwrap_or_else(|_| ex.clone());
            if paths::is_within(&canonical, &ex) {
                return Err(Error::FolderExcluded {
                    path: ex.display().to_string(),
                });
            }
        }
        let new_root_str = canonical
            .to_str()
            .ok_or_else(|| Error::NonUtf8Path(canonical.clone()))?
            .to_owned();

        // Before the writer is taken: the new place may be a slow share.
        let there = self.photos_there(id, &canonical)?;

        let mut conn = self.writer();
        let tx = conn.transaction()?;

        let existing: Option<WatchedFolder> = tx
            .query_row(
                "SELECT id, path, online FROM watched_folders WHERE id = ?1",
                params![id],
                row_to_watched,
            )
            .optional()?;
        let existing = existing.ok_or(Error::NotFound(id))?;

        let others: Vec<(i64, String)> = {
            let mut stmt = tx.prepare("SELECT id, path FROM watched_folders WHERE id != ?1")?;
            stmt.query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        for (_, other_path) in &others {
            if paths::overlaps(&canonical, Path::new(other_path)) {
                return Err(Error::FolderOverlap {
                    existing: other_path.clone(),
                });
            }
        }

        let old_root = existing.path.clone();
        if new_root_str == old_root {
            return Ok(RelocatedFolder {
                watched: existing,
                old_path: old_root,
                moved_thumbs: Vec::new(),
                changed: false,
            });
        }

        let root_name = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&new_root_str)
            .to_owned();

        struct FolderUpdate {
            id: i64,
            path: String,
            name: Option<String>,
            alias: Option<String>,
            is_root: bool,
        }

        // Collect all folder rows belonging to this watched root and compute their rebased paths.
        let folder_updates: Vec<FolderUpdate> = {
            let mut stmt =
                tx.prepare("SELECT id, path, alias FROM folders WHERE watched_id = ?1")?;
            let rows = stmt
                .query_map(params![id], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Option<String>>(2)?,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.into_iter()
                .filter_map(|(fid, fpath, alias)| {
                    let rebased = rebase_path(&fpath, &old_root, &canonical)?;
                    let is_root = rebased == new_root_str;
                    let name = is_root.then(|| root_name.clone());
                    let alias = if is_root {
                        alias.filter(|a| !repeats_name(a, &root_name))
                    } else {
                        alias
                    };
                    Some(FolderUpdate {
                        id: fid,
                        path: rebased,
                        name,
                        alias,
                        is_root,
                    })
                })
                .collect()
        };

        // Collect all item rows belonging to this watched root and compute their rebased paths
        // and before/after thumbnail keys.
        let mut item_updates: Vec<(i64, String)> = Vec::new();
        let mut moved_thumbs: Vec<(u64, u64)> = Vec::new();
        {
            let mut stmt = tx.prepare(
                "SELECT i.id, i.path, i.size, i.mtime_ms, i.edit_turns, i.edit_crop
                 FROM items i JOIN folders f ON f.id = i.folder_id
                 WHERE f.watched_id = ?1",
            )?;
            let mut rows = stmt.query(params![id])?;
            while let Some(r) = rows.next()? {
                let item_id: i64 = r.get(0)?;
                let item_path: String = r.get(1)?;
                let size: i64 = r.get(2)?;
                let mtime_ms: i64 = r.get(3)?;
                let turns: i64 = r.get(4)?;
                let crop: Option<i64> = r.get(5)?;
                if let Some(rebased) = rebase_path(&item_path, &old_root, &canonical)
                    && rebased != item_path
                {
                    let edit = Edit::new(turns as u8, crop.map(Crop::from_db)).unwrap_or_default();
                    let old_key = edit.thumb_key(fingerprint(&item_path, size, mtime_ms));
                    let new_key = edit.thumb_key(fingerprint(&rebased, size, mtime_ms));
                    moved_thumbs.push((old_key, new_key));
                    item_updates.push((item_id, rebased));
                }
            }
        }

        if !item_updates.is_empty() && !there.any {
            return Err(Error::NotTheFolder {
                from: old_root,
                to: new_root_str,
            });
        }
        if there.total - there.found > agreed {
            return Err(Error::PartialCopy {
                to: new_root_str,
                found: there.found,
                total: there.total,
            });
        }

        // Update watched_folders first.
        tx.execute(
            "UPDATE watched_folders SET path = ?2, online = 1 WHERE id = ?1",
            params![id, new_root_str],
        )?;

        // Two-pass updates on UNIQUE(path) columns avoid transient collisions when relocating
        // between overlapping old/new paths (for example a parent/child move or case-only change).
        if !folder_updates.is_empty() {
            let mut park = tx.prepare_cached("UPDATE folders SET path = ?2 WHERE id = ?1")?;
            for upd in &folder_updates {
                park.execute(params![upd.id, format!("\0relocate\0{}", upd.id)])?;
            }
            drop(park);
            let mut set_root = tx.prepare_cached(
                "UPDATE folders SET path = ?2, sort_key = ?3, name = ?4, alias = ?5 WHERE id = ?1",
            )?;
            let mut set_child =
                tx.prepare_cached("UPDATE folders SET path = ?2, sort_key = ?3 WHERE id = ?1")?;
            for upd in &folder_updates {
                let key = sort_key(&upd.path);
                if upd.is_root {
                    set_root.execute(params![
                        upd.id,
                        &upd.path,
                        key,
                        upd.name.as_deref().unwrap_or(&root_name),
                        &upd.alias
                    ])?;
                } else {
                    set_child.execute(params![upd.id, &upd.path, key])?;
                }
            }
        }

        if !item_updates.is_empty() {
            let mut park = tx.prepare_cached("UPDATE items SET path = ?2 WHERE id = ?1")?;
            for (item_id, _) in &item_updates {
                park.execute(params![item_id, format!("\0relocate\0{item_id}")])?;
            }
            drop(park);
            // A hidden photo forgets what Picasa's INI said of it, for the reason
            // `move_items` gives: a copy made without its dot-files has no line for it, and
            // a stored "yes" against that reads as Picasa un-hiding the photo.
            let mut set_item = tx.prepare_cached(
                "UPDATE items SET path = ?2, thumb_state = 0, thumb_error = NULL,
                        picasa_hidden = CASE WHEN hidden = 1 THEN NULL ELSE picasa_hidden END
                 WHERE id = ?1",
            )?;
            for (item_id, rebased) in &item_updates {
                set_item.execute(params![item_id, rebased])?;
            }
            super::settings::bump_thumb_gc_epoch(&tx)?;
        }

        tx.commit()?;
        Ok(RelocatedFolder {
            watched: WatchedFolder {
                id,
                path: new_root_str,
                online: true,
            },
            old_path: old_root,
            moved_thumbs,
            changed: true,
        })
    }
}

fn row_to_watched(row: &Row<'_>) -> rusqlite::Result<WatchedFolder> {
    Ok(WatchedFolder {
        id: row.get(0)?,
        path: row.get(1)?,
        online: row.get(2)?,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: i64,
    pub watched_id: i64,
    pub parent_id: Option<i64>,
    pub path: String,
    pub name: String,
    /// Whether the user hid the folder: its photos are hidden, and so is any photo added to
    /// it later (`Library::set_folder_hidden`).
    pub hidden: bool,
    /// The user's name for the folder in photon, shown in place of `name`; `None` for none.
    pub alias: Option<String>,
}

/// The longest alias kept, in characters: a folder name, not a caption.
pub const MAX_FOLDER_ALIAS_CHARS: usize = 255;

impl Library {
    /// Inserts a folder, or refreshes its parent and scan marker if it already exists.
    pub fn upsert_folder(
        &self,
        watched_id: i64,
        parent_id: Option<i64>,
        path: &str,
        scan_id: i64,
    ) -> Result<i64> {
        let name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path)
            .to_string();
        let conn = self.writer();
        let mut stmt = conn.prepare_cached(
            "INSERT INTO folders (watched_id, parent_id, path, name, sort_key, seen_scan)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(path) DO UPDATE SET parent_id = excluded.parent_id, seen_scan = excluded.seen_scan
             RETURNING id",
        )?;
        let id = stmt.query_row(
            params![watched_id, parent_id, path, name, sort_key(path), scan_id],
            |r| r.get(0),
        )?;
        Ok(id)
    }

    /// Every folder row under one watched folder, as `path -> (id, parent_id)`: what a scan
    /// compares its walk against, so it writes only the folders that are new or moved.
    pub fn folder_rows(&self, watched_id: i64) -> Result<HashMap<String, (i64, Option<i64>)>> {
        let conn = self.reader()?;
        let mut stmt =
            conn.prepare_cached("SELECT path, id, parent_id FROM folders WHERE watched_id = ?1")?;
        let rows = stmt
            .query_map(params![watched_id], |r| {
                Ok((r.get(0)?, (r.get(1)?, r.get(2)?)))
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// Marks folders as seen by scan `scan_id`, which is what keeps `prune_folders` off them,
    /// in one transaction. The caller chunks.
    pub fn mark_folders_seen(&self, ids: &[i64], scan_id: i64) -> Result<()> {
        let mut conn = self.writer();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached("UPDATE folders SET seen_scan = ?2 WHERE id = ?1")?;
            for id in ids {
                stmt.execute(params![id, scan_id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Deletes folders not seen in scan `scan_id` that hold no items and no subfolders.
    /// Folders still holding soft-deleted items survive until those items are purged.
    pub fn prune_folders(&self, watched_id: i64, scan_id: i64) -> Result<usize> {
        let conn = self.writer();
        delete_until_stable(|| {
            conn.execute(
                "DELETE FROM folders
                 WHERE watched_id = ?1 AND seen_scan < ?2
                   AND NOT EXISTS (SELECT 1 FROM items WHERE items.folder_id = folders.id)
                   AND NOT EXISTS (SELECT 1 FROM folders c WHERE c.parent_id = folders.id)",
                params![watched_id, scan_id],
            )
        })
    }

    /// `prune_folders`, restricted to `dir` and everything beneath it. A subtree scan must
    /// never prune folders it did not walk.
    pub fn prune_folders_under(&self, watched_id: i64, scan_id: i64, dir: &str) -> Result<usize> {
        let conn = self.writer();
        delete_until_stable(|| {
            conn.execute(
                "WITH RECURSIVE sub(id) AS (
                     SELECT id FROM folders WHERE watched_id = ?1 AND path = ?3
                     UNION ALL
                     SELECT f.id FROM folders f JOIN sub ON f.parent_id = sub.id
                 )
                 DELETE FROM folders
                 WHERE id IN (SELECT id FROM sub) AND seen_scan < ?2
                   AND NOT EXISTS (SELECT 1 FROM items WHERE items.folder_id = folders.id)
                   AND NOT EXISTS (SELECT 1 FROM folders c WHERE c.parent_id = folders.id)",
                params![watched_id, scan_id, dir],
            )
        })
    }

    /// All folders in tree order (parents before children, siblings alphabetical; `path`
    /// breaks ties between names that differ only in case).
    pub fn folders(&self) -> Result<Vec<Folder>> {
        let conn = self.reader()?;
        let mut stmt = conn.prepare(
            "SELECT id, watched_id, parent_id, path, name, hidden, alias FROM folders ORDER BY sort_key, path",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Folder {
                    id: r.get(0)?,
                    watched_id: r.get(1)?,
                    parent_id: r.get(2)?,
                    path: r.get(3)?,
                    name: r.get(4)?,
                    hidden: r.get(5)?,
                    alias: r.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Names a folder in photon, or clears the name with `None`. The input is trimmed and
    /// cut to `MAX_FOLDER_ALIAS_CHARS` on a character boundary. An empty result, or one equal
    /// to the directory's own name, is stored as NULL: "renaming it back" must not leave an
    /// alias that merely repeats the name, which would go on matching search as a second
    /// copy and outlive a later rename of the directory's row. Returns whether the stored
    /// value changed, so the engine rebuilds only when something did; `NotFound` for a
    /// folder that does not exist.
    pub fn set_folder_alias(&self, folder_id: i64, alias: Option<&str>) -> Result<bool> {
        let mut conn = self.writer();
        let tx = conn.transaction()?;
        let (name, current): (String, Option<String>) = tx
            .query_row(
                "SELECT name, alias FROM folders WHERE id = ?1",
                params![folder_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
            .ok_or(Error::NotFound(folder_id))?;
        // Trimmed again after the cut, which can land just after a space.
        let alias = alias
            .map(|a| {
                let cut: String = a.trim().chars().take(MAX_FOLDER_ALIAS_CHARS).collect();
                cut.trim_end().to_string()
            })
            .filter(|a| !a.is_empty() && !repeats_name(a, &name));
        if alias == current {
            return Ok(false);
        }
        tx.execute(
            "UPDATE folders SET alias = ?2 WHERE id = ?1",
            params![folder_id, alias],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Gives folder `to` the alias and Hide-folder flag of `from`, when `to` has neither: a
    /// renamed directory is a new folder row, and what the user set on the old one follows
    /// the photos that followed it. A folder with a name or a flag of its own keeps them.
    /// The flag goes through `set_folder_hidden`, so photos of `to` indexed before the move
    /// was noticed are hidden with it. Returns whether anything was written.
    ///
    /// An alias that is `to`'s own name is not carried, by the comparison `set_folder_alias`
    /// stores by (`repeats_name`): "Holiday" on `trip/`, and the directory then renamed to
    /// `Holiday`, is a folder with no alias. Copied as it stood it was one that stuck: the
    /// directory renamed once more to `Summer 2019` was still shown as "Holiday". The flag
    /// is carried either way.
    ///
    /// A folder that has no row any more gives nothing and takes nothing, and that is
    /// `Ok(false)`, not `NotFound`: the scanner calls this after it has re-pointed photos out
    /// of `from`, which can leave `from` empty, and an empty folder whose directory is gone
    /// is pruned by the next scan of the watched folder it is in to finish (`prune_folders`
    /// deletes only its own watched folder's rows). When the photos went to another watched
    /// folder, that scan has its own slot and can finish between the two writes; removing
    /// the watched folder deletes the row as well. Answered as an error it failed a scan
    /// over a name that was already past saving.
    pub fn inherit_folder_flags(&self, from: i64, to: i64) -> Result<bool> {
        let (alias, hidden, to_alias, to_hidden) = {
            let conn = self.reader()?;
            let read = |id: i64| -> Result<Option<(Option<String>, bool, String)>> {
                Ok(conn
                    .query_row(
                        "SELECT alias, hidden, name FROM folders WHERE id = ?1",
                        params![id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                    .optional()?)
            };
            let (Some((alias, hidden, _)), Some((to_alias, to_hidden, to_name))) =
                (read(from)?, read(to)?)
            else {
                return Ok(false);
            };
            let alias = alias.filter(|alias| !repeats_name(alias, &to_name));
            (alias, hidden, to_alias, to_hidden)
        };
        if to_alias.is_some() || to_hidden || (alias.is_none() && !hidden) {
            return Ok(false);
        }
        if alias.is_some() {
            // Trimmed and cut when it was set on `from`.
            self.writer().execute(
                "UPDATE folders SET alias = ?2 WHERE id = ?1",
                params![to, alias],
            )?;
        }
        if hidden {
            self.set_folder_hidden(to, true)?;
        }
        Ok(true)
    }
}

/// Whether `alias` only repeats the directory's own `name`, which makes it no alias at all:
/// stored, it would match search as a second copy of the name and outlive the next rename
/// of the directory. One comparison for the two writers of the column - `set_folder_alias`,
/// which stores NULL for it, and `inherit_folder_flags`, which does not carry it to a
/// directory of that name - so that they cannot come to disagree about what repeats.
/// Exact, case and all: "holiday" over a directory `Holiday` is a name the user chose.
fn repeats_name(alias: &str, name: &str) -> bool {
    alias == name
}

/// Runs `delete` until it removes nothing, returning the total.
///
/// Both prunes need the repeat and for the same reason: the statement only deletes a folder
/// with no children, so emptying a leaf is what makes its parent deletable on the next pass.
/// One `DELETE` cannot express that, and one pass would leave a deleted tree's upper levels
/// behind until some later scan happened to run enough times.
fn delete_until_stable(mut delete: impl FnMut() -> rusqlite::Result<usize>) -> Result<usize> {
    let mut total = 0;
    loop {
        let removed = delete()?;
        if removed == 0 {
            return Ok(total);
        }
        total += removed;
    }
}

/// How many of a watched folder's photos are at a place it is to be relocated to.
#[derive(Default)]
struct There {
    /// Of the photos not marked missing where the folder is now.
    found: usize,
    total: usize,
    /// Whether any photo is there at all, those marked missing among them: they are found
    /// again by a relocation to where they went.
    any: bool,
}

/// The files of the folders looked into so far; None for one that could not be read.
#[derive(Default)]
struct Listings(HashMap<PathBuf, Option<HashSet<OsString>>>);

impl Listings {
    /// Whether the file `path` is there under exactly that name, as the scanner matches it.
    /// Each folder is listed once: a look at every photo is a round trip each on a share.
    fn hold(&mut self, path: &Path) -> bool {
        let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
            return false;
        };
        if !self.0.contains_key(dir) {
            // Not through a link: the scanner follows none, and would not find the photo.
            let files = std::fs::read_dir(dir).ok().map(|entries| {
                (entries.flatten())
                    .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
                    .map(|entry| entry.file_name())
                    .collect()
            });
            self.0.insert(dir.to_path_buf(), files);
        }
        (self.0.get(dir)).is_some_and(|files| files.as_ref().is_some_and(|f| f.contains(name)))
    }
}

/// Replaces a leading `old_root` in `path` with `new_root`, splitting the relative tail at
/// the separators of the system that wrote it, so a library copied across OSes relocates
/// cleanly. A stored path is absolute: one that begins with `/` is not Windows', and there a
/// `\` is a letter of a name.
/// Returns `None` when `path` does not sit at or under `old_root`.
pub(crate) fn rebase_path(path: &str, old_root: &str, new_root: &Path) -> Option<String> {
    let separators: &[char] = if old_root.starts_with('/') {
        &['/']
    } else {
        &['/', '\\']
    };
    let old_trimmed = old_root.trim_end_matches(separators);
    let rel = if old_trimmed.is_empty() {
        path.strip_prefix(separators).unwrap_or(path)
    } else if path == old_trimmed || path == old_root {
        ""
    } else {
        let rest = path.strip_prefix(old_trimmed)?;
        rest.strip_prefix(separators)?
    };
    let mut out = new_root.to_path_buf();
    for segment in rel.split(separators).filter(|s| !s.is_empty()) {
        out.push(segment);
    }
    out.to_str().map(str::to_owned)
}

/// Case-insensitive key whose byte order is depth-first tree order: separators map to
/// \u{1}, which sorts below every printable character, so "/p/a/z" < "/p/a b".
pub(crate) fn sort_key(path: &str) -> String {
    path.to_lowercase().replace(['/', '\\'], "\u{1}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use crate::testutil::{new_item, temp_library, watch};
    use std::path::PathBuf;

    /// Creates each directory under `root` and returns its canonical path.
    fn dirs(root: &Path, names: &[&str]) -> Vec<PathBuf> {
        names
            .iter()
            .map(|name| {
                let path = name
                    .split('/')
                    .fold(root.to_path_buf(), |p, part| p.join(part));
                std::fs::create_dir_all(&path).unwrap();
                paths::canonicalize(path).unwrap()
            })
            .collect()
    }

    #[test]
    fn add_watched_folder_canonicalises_and_dedupes() {
        let (dir, lib) = temp_library();
        let d = dirs(dir.path(), &["photos"]);
        let a = lib
            .add_watched_folder(&dir.path().join("photos").join("."), &[])
            .unwrap();
        assert_eq!(Path::new(&a.path), d[0].as_path());
        assert_eq!(lib.add_watched_folder(&d[0], &[]).unwrap(), a);
        assert_eq!(lib.watched_folders().unwrap().len(), 1);
    }

    #[test]
    fn add_watched_folder_rejects_missing_and_overlapping_folders() {
        let (dir, lib) = temp_library();
        let d = dirs(dir.path(), &["photos/2024", "other"]);
        let photos = d[0].parent().unwrap().to_path_buf();
        lib.add_watched_folder(&photos, &[]).unwrap();

        assert!(matches!(
            lib.add_watched_folder(&d[0], &[]),
            Err(Error::FolderOverlap { .. })
        ));
        assert!(matches!(
            lib.add_watched_folder(dir.path(), &[]),
            Err(Error::FolderOverlap { .. })
        ));
        assert!(lib.add_watched_folder(&d[1], &[]).is_ok());
        assert!(matches!(
            lib.add_watched_folder(&dir.path().join("missing"), &[]),
            Err(Error::FolderNotFound(_))
        ));
        // A file is there, so it is not "not found": what a photo dropped on the window is.
        let file = dir.path().join("photo.jpg");
        std::fs::write(&file, b"x").unwrap();
        let refused = lib.add_watched_folder(&file, &[]).unwrap_err();
        assert!(matches!(refused, Error::NotAFolder(_)));
        // The path as the user knows it: not Debug's quotes and doubled backslashes.
        assert_eq!(
            refused.to_string(),
            format!(
                "{} is a file, not a folder: add the folder it is in",
                file.display()
            )
        );
        assert!(
            lib.watched_folders()
                .unwrap()
                .iter()
                .all(|w| !w.path.ends_with("photo.jpg"))
        );
    }

    #[test]
    fn add_watched_folder_rejects_photons_own_directories() {
        let (dir, lib) = temp_library();
        let d = dirs(dir.path(), &["cache/thumbs"]);
        let cache = d[0].parent().unwrap().to_path_buf();
        let excluded = [cache.clone()];
        assert!(matches!(
            lib.add_watched_folder(&cache, &excluded),
            Err(Error::FolderExcluded { .. })
        ));
        assert!(matches!(
            lib.add_watched_folder(&d[0], &excluded),
            Err(Error::FolderExcluded { .. })
        ));
        // A folder containing an excluded one is fine: the scanner skips the excluded part.
        assert!(lib.add_watched_folder(dir.path(), &excluded).is_ok());
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn duplicate_detection_ignores_case() {
        let (dir, lib) = temp_library();
        let d = dirs(dir.path(), &["Photos"]);
        let a = lib.add_watched_folder(&d[0], &[]).unwrap();
        let again = lib
            .add_watched_folder(&dir.path().join("PHOTOS"), &[])
            .unwrap();
        assert_eq!(again.id, a.id);
    }

    #[test]
    fn photo_counts_are_per_watched_root_and_skip_missing_items() {
        let (_dir, lib) = temp_library();
        let a = watch(&lib, "/a");
        let b = watch(&lib, "/b");
        watch(&lib, "/empty");
        let a_root = lib.upsert_folder(a.id, None, "/a", 1).unwrap();
        let a_sub = lib.upsert_folder(a.id, Some(a_root), "/a/sub", 1).unwrap();
        let b_root = lib.upsert_folder(b.id, None, "/b", 1).unwrap();
        let ids = lib
            .insert_items(&[
                new_item(a_root, "/a/1.jpg", 0),
                new_item(a_sub, "/a/sub/2.jpg", 0),
                new_item(b_root, "/b/3.jpg", 0),
                new_item(b_root, "/b/gone.jpg", 0),
            ])
            .unwrap();
        lib.mark_missing(&ids[3..], 1).unwrap();

        let mut counts = lib.watched_photo_counts().unwrap();
        counts.sort();
        assert_eq!(counts, [(a.id, 2), (b.id, 1)]);
    }

    #[test]
    fn folders_serialise_as_camel_case() {
        let folder = Folder {
            id: 1,
            watched_id: 2,
            parent_id: None,
            path: "p".into(),
            name: "p".into(),
            hidden: false,
            alias: None,
        };
        let json = serde_json::to_string(&folder).unwrap();
        assert!(json.contains("\"watchedId\":2") && json.contains("\"parentId\":null"));
    }

    #[test]
    fn upsert_folder_is_idempotent_and_tracks_parent() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/photos");
        let root = lib.upsert_folder(w.id, None, "/photos", 1).unwrap();
        let child = lib
            .upsert_folder(w.id, Some(root), "/photos/2024", 1)
            .unwrap();
        assert_eq!(
            lib.upsert_folder(w.id, Some(root), "/photos/2024", 2)
                .unwrap(),
            child
        );

        let folders = lib.folders().unwrap();
        assert_eq!(folders.len(), 2);
        assert_eq!(
            folders[1],
            Folder {
                id: child,
                watched_id: w.id,
                parent_id: Some(root),
                path: "/photos/2024".into(),
                name: "2024".into(),
                hidden: false,
                alias: None,
            }
        );
    }

    fn alias_of(lib: &Library, folder_id: i64) -> Option<String> {
        let folders = lib.folders().unwrap();
        folders
            .into_iter()
            .find(|f| f.id == folder_id)
            .unwrap()
            .alias
    }

    #[test]
    fn a_folder_alias_is_trimmed_and_cleared_by_empty_or_the_real_name() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/p");
        let folder = lib.upsert_folder(w.id, None, "/p/dcim-0412", 1).unwrap();

        assert!(lib.set_folder_alias(folder, Some("  Easter  ")).unwrap());
        assert_eq!(alias_of(&lib, folder).as_deref(), Some("Easter"));
        assert!(
            !lib.set_folder_alias(folder, Some("Easter")).unwrap(),
            "the same alias again reported a change"
        );

        assert!(lib.set_folder_alias(folder, Some("   ")).unwrap());
        assert_eq!(alias_of(&lib, folder), None, "a blank alias was kept");

        lib.set_folder_alias(folder, Some("Easter")).unwrap();
        assert!(lib.set_folder_alias(folder, Some("dcim-0412")).unwrap());
        assert_eq!(
            alias_of(&lib, folder),
            None,
            "an alias equal to the directory name was kept"
        );

        lib.set_folder_alias(folder, Some("Easter")).unwrap();
        assert!(lib.set_folder_alias(folder, None).unwrap());
        assert_eq!(alias_of(&lib, folder), None);

        assert!(matches!(
            lib.set_folder_alias(999, Some("x")),
            Err(Error::NotFound(999))
        ));
    }

    #[test]
    fn a_long_folder_alias_is_cut_on_a_character_boundary() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/p");
        let folder = lib.upsert_folder(w.id, None, "/p/a", 1).unwrap();
        lib.set_folder_alias(folder, Some(&"é".repeat(300)))
            .unwrap();
        assert_eq!(
            alias_of(&lib, folder),
            Some("é".repeat(MAX_FOLDER_ALIAS_CHARS))
        );

        // A cut landing just after a space leaves no trailing space behind.
        let spaced = format!("{} tail", "a".repeat(MAX_FOLDER_ALIAS_CHARS - 1));
        lib.set_folder_alias(folder, Some(&spaced)).unwrap();
        assert_eq!(
            alias_of(&lib, folder),
            Some("a".repeat(MAX_FOLDER_ALIAS_CHARS - 1))
        );
    }

    #[test]
    fn an_alias_survives_upsert_folder() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/p");
        let folder = lib.upsert_folder(w.id, None, "/p/a", 1).unwrap();
        lib.set_folder_alias(folder, Some("Easter")).unwrap();
        assert_eq!(lib.upsert_folder(w.id, None, "/p/a", 2).unwrap(), folder);
        assert_eq!(alias_of(&lib, folder).as_deref(), Some("Easter"));
    }

    #[test]
    fn folders_are_listed_in_tree_order() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/p");
        let root = lib.upsert_folder(w.id, None, "/p", 1).unwrap();
        lib.upsert_folder(w.id, Some(root), "/p/a b", 1).unwrap();
        let a = lib.upsert_folder(w.id, Some(root), "/p/a", 1).unwrap();
        lib.upsert_folder(w.id, Some(a), "/p/a/z", 1).unwrap();

        let names: Vec<String> = lib.folders().unwrap().into_iter().map(|f| f.name).collect();
        assert_eq!(names, ["p", "a", "z", "a b"]);
    }

    #[test]
    fn folders_have_a_parent_index() {
        let (_dir, lib) = temp_library();
        let found: i64 = lib
            .reader()
            .unwrap()
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'index' AND name = 'folders_parent'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(found, 1);
    }

    #[test]
    fn prune_removes_only_unseen_empty_leaf_folders() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/p");
        let root = lib.upsert_folder(w.id, None, "/p", 1).unwrap();
        lib.upsert_folder(w.id, Some(root), "/p/gone", 1).unwrap();
        let kept = lib.upsert_folder(w.id, Some(root), "/p/kept", 1).unwrap();
        let parent = lib.upsert_folder(w.id, Some(root), "/p/parent", 1).unwrap();
        let child = lib
            .upsert_folder(w.id, Some(parent), "/p/parent/child", 1)
            .unwrap();
        lib.insert_items(&[
            new_item(kept, "/p/kept/a.jpg", 0),
            new_item(child, "/p/parent/child/b.jpg", 0),
        ])
        .unwrap();

        // Second scan only saw the root.
        lib.upsert_folder(w.id, None, "/p", 2).unwrap();
        assert_eq!(lib.prune_folders(w.id, 2).unwrap(), 1);

        let paths: Vec<String> = lib.folders().unwrap().into_iter().map(|f| f.path).collect();
        assert_eq!(paths, ["/p", "/p/kept", "/p/parent", "/p/parent/child"]);
    }

    #[test]
    fn prune_folders_under_stays_inside_the_subtree() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/p");
        let root = lib.upsert_folder(w.id, None, "/p", 1).unwrap();
        let a = lib.upsert_folder(w.id, Some(root), "/p/a", 1).unwrap();
        lib.upsert_folder(w.id, Some(a), "/p/a/gone", 1).unwrap();
        lib.upsert_folder(w.id, Some(root), "/p/b", 1).unwrap();
        lib.upsert_folder(w.id, Some(root), "/p/c-stale", 1)
            .unwrap();

        // A later scan of /p/a only saw /p/a itself.
        lib.upsert_folder(w.id, Some(root), "/p/a", 2).unwrap();
        assert_eq!(lib.prune_folders_under(w.id, 2, "/p/a").unwrap(), 1);

        let paths: Vec<String> = lib.folders().unwrap().into_iter().map(|f| f.path).collect();
        assert_eq!(paths, ["/p", "/p/a", "/p/b", "/p/c-stale"]);
    }

    #[test]
    fn prune_folders_under_removes_an_empty_chain() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/p");
        let root = lib.upsert_folder(w.id, None, "/p", 1).unwrap();
        let a = lib.upsert_folder(w.id, Some(root), "/p/a", 1).unwrap();
        let mid = lib.upsert_folder(w.id, Some(a), "/p/a/mid", 1).unwrap();
        lib.upsert_folder(w.id, Some(mid), "/p/a/mid/leaf", 1)
            .unwrap();

        lib.upsert_folder(w.id, Some(root), "/p/a", 2).unwrap();
        assert_eq!(lib.prune_folders_under(w.id, 2, "/p/a").unwrap(), 2);
        let paths: Vec<String> = lib.folders().unwrap().into_iter().map(|f| f.path).collect();
        assert_eq!(paths, ["/p", "/p/a"]);
    }

    /// Pins the `+` in `WATCHED_PHOTO_COUNTS_SQL`: without it the planner walks
    /// `items_size` to find the live photos (`library/mod.rs`). Reaching them folder by
    /// folder through `items_folder`, or scanning the table, are both fine; walking a
    /// partial index end to end is what the `+` is there to stop.
    #[test]
    fn watched_photo_counts_do_not_walk_the_size_index() {
        let (_dir, lib) = temp_library();
        let plan = lib.query_plan(WATCHED_PHOTO_COUNTS_SQL, &[]);
        assert!(
            !plan.iter().any(|step| step.contains("items_size")),
            "walks the size index: {plan:?}"
        );
        assert!(
            !plan.iter().any(|step| step.starts_with("SCAN i USING")),
            "photos must not be read in an index's order: {plan:?}"
        );
    }

    #[test]
    fn a_folder_inherits_an_alias_and_the_hide_flag_only_when_it_has_neither() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/photos");
        let from = lib.upsert_folder(w.id, None, "/photos/old", 1).unwrap();
        let to = lib.upsert_folder(w.id, None, "/photos/new", 1).unwrap();
        let named = lib.upsert_folder(w.id, None, "/photos/named", 1).unwrap();
        lib.set_folder_alias(from, Some("Holiday")).unwrap();
        lib.set_folder_hidden(from, true).unwrap();
        lib.set_folder_alias(named, Some("Mine")).unwrap();
        let item = lib
            .insert_items(&[new_item(to, "/photos/new/a.jpg", 1)])
            .unwrap()[0];

        assert!(lib.inherit_folder_flags(from, to).unwrap());
        let folder = |id| {
            lib.folders()
                .unwrap()
                .into_iter()
                .find(|f| f.id == id)
                .unwrap()
        };
        assert_eq!(folder(to).alias.as_deref(), Some("Holiday"));
        assert!(folder(to).hidden);
        assert!(lib.item(item).unwrap().unwrap().hidden);
        assert!(
            !lib.inherit_folder_flags(from, to).unwrap(),
            "now it has both"
        );

        assert!(!lib.inherit_folder_flags(from, named).unwrap());
        assert_eq!(folder(named).alias.as_deref(), Some("Mine"));
        assert!(!folder(named).hidden);
    }

    /// An alias that is the new directory's own name is not an alias: `set_folder_alias`
    /// stores NULL for it, and handed on as it stands it would stick - the directory renamed
    /// once more went on being shown under the name it had left. The Hide folder flag is
    /// another matter and is still handed on.
    #[test]
    fn an_alias_that_is_the_new_folders_own_name_is_not_inherited() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/photos");
        let from = lib.upsert_folder(w.id, None, "/photos/trip", 1).unwrap();
        let to = lib.upsert_folder(w.id, None, "/photos/Holiday", 1).unwrap();
        let folder = |id| {
            lib.folders()
                .unwrap()
                .into_iter()
                .find(|f| f.id == id)
                .unwrap()
        };
        lib.set_folder_alias(from, Some("Holiday")).unwrap();

        assert!(
            !lib.inherit_folder_flags(from, to).unwrap(),
            "nothing was there to hand on"
        );
        assert_eq!(folder(to).alias, None);

        lib.set_folder_hidden(from, true).unwrap();
        assert!(lib.inherit_folder_flags(from, to).unwrap());
        assert_eq!(folder(to).alias, None);
        assert!(folder(to).hidden, "the flag was dropped with the alias");

        // Another spelling is another name, as it is to `set_folder_alias`.
        let cased = lib.upsert_folder(w.id, None, "/photos/holiday", 1).unwrap();
        assert!(lib.inherit_folder_flags(from, cased).unwrap());
        assert_eq!(folder(cased).alias.as_deref(), Some("Holiday"));
    }

    /// The folder a photo left can be pruned before its name is handed on: by a scan of the
    /// watched folder it is in, when the photo went to another. That is a state, not an
    /// error: answered as one, it failed the scan that had just followed the photo.
    #[test]
    fn a_folder_row_that_is_gone_gives_and_takes_nothing() {
        let (_dir, lib) = temp_library();
        let w = watch(&lib, "/photos");
        let here = lib.upsert_folder(w.id, None, "/photos/here", 1).unwrap();
        let gone = here + 1000;

        let before = lib.folders().unwrap();
        assert!(!lib.inherit_folder_flags(gone, here).unwrap());
        assert_eq!(lib.folders().unwrap(), before);

        lib.set_folder_alias(here, Some("Holiday")).unwrap();
        lib.set_folder_hidden(here, true).unwrap();
        let before = lib.folders().unwrap();
        assert!(!lib.inherit_folder_flags(here, gone).unwrap());
        assert_eq!(lib.folders().unwrap(), before);
    }

    #[test]
    fn rebase_path_handles_same_and_cross_os_roots() {
        let target = Path::new("/mnt/drive/Photos");
        assert_eq!(
            rebase_path("/old/Photos", "/old/Photos", target).as_deref(),
            Some("/mnt/drive/Photos")
        );
        assert_eq!(
            rebase_path("/old/Photos/2024/a.jpg", "/old/Photos", target),
            Some(
                target
                    .join("2024")
                    .join("a.jpg")
                    .to_string_lossy()
                    .into_owned()
            )
        );
        // Must not match a sibling whose name starts with the same prefix.
        assert_eq!(
            rebase_path("/old/Photos2/a.jpg", "/old/Photos", target),
            None
        );
        // Cross-OS: Windows root into POSIX target.
        assert_eq!(
            rebase_path(
                r"C:\Users\Alice\Photos\2024\trip\a.jpg",
                r"C:\Users\Alice\Photos",
                target
            ),
            Some(
                target
                    .join("2024")
                    .join("trip")
                    .join("a.jpg")
                    .to_string_lossy()
                    .into_owned()
            )
        );
        // Drive root / filesystem root edge cases.
        assert_eq!(
            rebase_path(r"C:\a.jpg", r"C:\", target),
            Some(target.join("a.jpg").to_string_lossy().into_owned())
        );
        assert_eq!(
            rebase_path("/a/b.jpg", "/", target),
            Some(
                target
                    .join("a")
                    .join("b.jpg")
                    .to_string_lossy()
                    .into_owned()
            )
        );
    }

    /// A backslash is a separator only in a path Windows wrote. Anywhere else it is a letter
    /// of a name, and split there the row named a file that does not exist: the scans after
    /// it marked the photo missing and purged it.
    #[test]
    fn rebase_path_keeps_a_backslash_in_a_posix_name() {
        assert_eq!(
            rebase_path(r"/old/a\b/c\d.jpg", "/old", Path::new("/new")),
            Some(
                Path::new("/new")
                    .join(r"a\b")
                    .join(r"c\d.jpg")
                    .to_string_lossy()
                    .into_owned()
            )
        );
        // Nor does one end the root: this is a sibling of `/old`.
        assert_eq!(rebase_path(r"/old\a.jpg", "/old", Path::new("/new")), None);
    }

    /// The wrong folder picked: the first full scan of it marks every photo missing and the
    /// second purges them, with their albums, edits and faces.
    #[test]
    fn relocate_refuses_a_folder_that_holds_none_of_the_photos() {
        let (dir, lib) = temp_library();
        let d = dirs(dir.path(), &["photos", "downloads", "copy/2024"]);
        std::fs::write(d[1].join("other.jpg"), b"x").unwrap();
        let w = lib.add_watched_folder(&d[0], &[]).unwrap();
        let root = lib.upsert_folder(w.id, None, &w.path, 1).unwrap();
        let sub_path = d[0].join("2024");
        let sub = lib
            .upsert_folder(w.id, Some(root), sub_path.to_str().unwrap(), 1)
            .unwrap();
        let at = |p: PathBuf| p.to_str().unwrap().to_owned();
        let ids = lib
            .insert_items(&[
                new_item(root, &at(d[0].join("a.jpg")), 1),
                new_item(sub, &at(sub_path.join("b.jpg")), 2),
            ])
            .unwrap();

        let err = lib
            .relocate_watched_folder(w.id, &d[1], &[], 0)
            .expect_err("none of the photos are there");
        assert!(err.to_string().contains("none of the photos"), "{err}");
        assert_eq!(lib.watched_folders().unwrap()[0].path, w.path);
        assert_eq!(
            lib.item(ids[0]).unwrap().unwrap().path,
            at(d[0].join("a.jpg"))
        );
    }

    /// A copy that lacks some of the photos costs those their albums, edits and people in
    /// the second scan of it: how many is said first, and nothing is written until as many
    /// have been agreed to.
    #[test]
    fn relocate_to_a_copy_that_lacks_photos_waits_until_that_is_agreed_to() {
        let (dir, lib) = temp_library();
        let d = dirs(dir.path(), &["photos/2024", "copy/2024"]);
        let (old, copy) = (d[0].parent().unwrap(), d[1].parent().unwrap());
        let w = lib.add_watched_folder(old, &[]).unwrap();
        let root = lib.upsert_folder(w.id, None, &w.path, 1).unwrap();
        let sub = lib
            .upsert_folder(w.id, Some(root), d[0].to_str().unwrap(), 1)
            .unwrap();
        let at = |p: PathBuf| p.to_str().unwrap().to_owned();
        let ids = lib
            .insert_items(&[
                new_item(root, &at(old.join("a.jpg")), 1),
                new_item(root, &at(old.join("b.jpg")), 2),
                new_item(sub, &at(d[0].join("c.jpg")), 3),
                new_item(sub, &at(d[0].join("gone.jpg")), 4),
            ])
            .unwrap();
        // Already missing where the folder was: no loss of the relocation's, and not counted.
        lib.mark_missing(&ids[3..], 1).unwrap();
        std::fs::write(d[1].join("c.jpg"), b"x").unwrap();
        // A folder of a photo's name is not the photo.
        std::fs::create_dir(copy.join("a.jpg")).unwrap();

        for agreed in [0, 1] {
            let err = lib
                .relocate_watched_folder(w.id, copy, &[], agreed)
                .expect_err("two photos are not there");
            assert!(
                matches!(
                    err,
                    Error::PartialCopy {
                        found: 1,
                        total: 3,
                        ..
                    }
                ),
                "{err}"
            );
            assert_eq!(lib.watched_folders().unwrap()[0].path, w.path);
        }
        assert!(
            lib.relocate_watched_folder(w.id, copy, &[], 2)
                .unwrap()
                .changed
        );
    }

    #[test]
    fn relocate_rewrites_paths_and_preserves_metadata_and_ids() {
        let (dir, lib) = temp_library();
        let dests = dirs(dir.path(), &["new_root", "new_root/2024"]);
        let new_root = &dests[0];
        std::fs::write(new_root.join("a.jpg"), b"x").unwrap();
        std::fs::write(dests[1].join("b.jpg"), b"x").unwrap();

        // Seed an offline watched folder whose path is from another machine (Windows style).
        let w = watch(&lib, r"C:\Users\Alice\Pictures");
        lib.set_watched_online(w.id, false).unwrap();
        let root_f = lib
            .upsert_folder(w.id, None, r"C:\Users\Alice\Pictures", 1)
            .unwrap();
        let sub_f = lib
            .upsert_folder(w.id, Some(root_f), r"C:\Users\Alice\Pictures\2024", 1)
            .unwrap();
        lib.set_folder_alias(root_f, Some("new_root")).unwrap();
        lib.set_folder_alias(sub_f, Some("Holiday")).unwrap();
        lib.set_folder_hidden(sub_f, true).unwrap();
        lib.set_last_folder(sub_f).unwrap();

        let ids = lib
            .insert_items(&[
                new_item(root_f, r"C:\Users\Alice\Pictures\a.jpg", 10),
                new_item(sub_f, r"C:\Users\Alice\Pictures\2024\b.jpg", 20),
            ])
            .unwrap();
        let album = lib.create_album("Keep", 1).unwrap();
        lib.add_to_album(album.id, &ids, 1).unwrap();
        lib.add_item_tag(ids[0], "summer").unwrap();
        let edit = Edit::new(1, None).unwrap();
        lib.set_item_edit(ids[0], edit).unwrap();

        let old_key_0 = lib.item(ids[0]).unwrap().unwrap().thumb_key();
        let old_key_1 = lib.item(ids[1]).unwrap().unwrap().thumb_key();

        let relocated = lib.relocate_watched_folder(w.id, new_root, &[], 0).unwrap();
        assert!(relocated.changed);
        assert_eq!(relocated.old_path, r"C:\Users\Alice\Pictures");
        assert_eq!(Path::new(&relocated.watched.path), new_root.as_path());
        assert!(relocated.watched.online);

        // Folder rows keep their ids, aliases (except root alias matching new dir name), and hidden flag.
        let folders = lib.folders().unwrap();
        let rf = folders.iter().find(|f| f.id == root_f).unwrap();
        let sf = folders.iter().find(|f| f.id == sub_f).unwrap();
        assert_eq!(Path::new(&rf.path), new_root.as_path());
        assert_eq!(rf.name, "new_root");
        assert_eq!(
            rf.alias, None,
            "alias equal to the new root name is cleared"
        );
        assert_eq!(Path::new(&sf.path), new_root.join("2024").as_path());
        assert_eq!(sf.alias.as_deref(), Some("Holiday"));
        assert!(sf.hidden);
        assert_eq!(lib.last_folder().unwrap(), Some(sub_f));

        // Items keep their ids, albums, user tags, edits, and report accurate before/after thumb keys.
        let item0 = lib.item(ids[0]).unwrap().unwrap();
        let item1 = lib.item(ids[1]).unwrap().unwrap();
        assert_eq!(Path::new(&item0.path), new_root.join("a.jpg").as_path());
        assert_eq!(
            Path::new(&item1.path),
            new_root.join("2024").join("b.jpg").as_path()
        );
        assert_eq!(item0.edit, edit);
        assert_eq!(item0.thumb_state, crate::media::ThumbState::Pending);
        assert_eq!(lib.item_albums(ids[0]).unwrap(), vec![album.id]);
        assert_eq!(lib.item_tags(ids[0]).unwrap(), vec!["summer"]);
        assert_eq!(
            relocated.moved_thumbs,
            vec![
                (old_key_0, item0.thumb_key()),
                (old_key_1, item1.thumb_key())
            ]
        );
    }

    #[test]
    fn relocate_handles_nested_and_noop_and_rejects_invalid_targets() {
        let (dir, lib) = temp_library();
        let d = dirs(dir.path(), &["a/sub", "other", "cache"]);
        let a = d[0].parent().unwrap().to_path_buf();
        let other = &d[1];
        let cache = &d[2];

        let wa = lib.add_watched_folder(&a, &[]).unwrap();
        let _wother = lib.add_watched_folder(other, &[]).unwrap();
        let rf = lib
            .upsert_folder(wa.id, None, a.to_str().unwrap(), 1)
            .unwrap();
        let sf = lib
            .upsert_folder(wa.id, Some(rf), d[0].to_str().unwrap(), 1)
            .unwrap();
        lib.insert_items(&[new_item(sf, d[0].join("x.jpg").to_str().unwrap(), 1)])
            .unwrap();

        // Missing folder, file, excluded, overlap with another watched folder, unknown id.
        assert!(matches!(
            lib.relocate_watched_folder(wa.id, &dir.path().join("nope"), &[], 0),
            Err(Error::FolderNotFound(_))
        ));
        let file = dir.path().join("f.jpg");
        std::fs::write(&file, b"x").unwrap();
        assert!(matches!(
            lib.relocate_watched_folder(wa.id, &file, &[], 0),
            Err(Error::NotAFolder(_))
        ));
        assert!(matches!(
            lib.relocate_watched_folder(wa.id, cache, std::slice::from_ref(cache), 0),
            Err(Error::FolderExcluded { .. })
        ));
        assert!(matches!(
            lib.relocate_watched_folder(wa.id, other, &[], 0),
            Err(Error::FolderOverlap { .. })
        ));
        assert!(matches!(
            lib.relocate_watched_folder(999_999, &a, &[], 0),
            Err(Error::NotFound(999_999))
        ));

        // Same path is a no-op.
        let noop = lib.relocate_watched_folder(wa.id, &a, &[], 0).unwrap();
        assert!(!noop.changed);
        assert!(noop.moved_thumbs.is_empty());

        // Relocating into a child of the old path must not trip UNIQUE(path).
        dirs(&d[0], &["sub"]);
        std::fs::write(d[0].join("sub").join("x.jpg"), b"x").unwrap();
        let nested = lib.relocate_watched_folder(wa.id, &d[0], &[], 0).unwrap();
        assert!(nested.changed);
        assert_eq!(Path::new(&nested.watched.path), d[0].as_path());
    }
}
