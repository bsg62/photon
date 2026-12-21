//! Autocomplete suggestions for the search box: parses the active token at the caret,
//! ranks matching prefixes or library values (`tag:`, `person:`, `album:`, `folder:`,
//! `camera:`, `lens:`, `is:`, `has:`), and replaces that token cleanly with quoting where
//! needed.
//!
//! No egui here.

use crate::{grid::labels::grouped, search_help::SEARCH_HELP, viewer_info::camera_name};
use photon_core::library::{AlbumSummary, CameraCount, Folder, LensCount, Person, TagCount};
use std::collections::{HashMap, HashSet};

/// The most suggestions shown at once under the search box.
pub const MAX_SUGGESTIONS: usize = 8;

/// What the library holds that autocomplete draws its suggestions from.
#[derive(Clone, Copy, Default)]
pub struct CompleteSources<'a> {
    pub tags: &'a [TagCount],
    pub people: &'a [Person],
    pub albums: &'a [AlbumSummary],
    pub folders: Option<&'a HashMap<i64, Folder>>,
    /// The folders that hold a photo in sight: only these are named.
    pub shown_folders: Option<&'a HashSet<i64>>,
    pub cameras: &'a [CameraCount],
    pub lenses: &'a [LensCount],
}

/// One row offered under the search box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    /// Shown on the left of the row (e.g. `is:starred`, `Anna`, `camera:`).
    pub label: String,
    /// Optional dim detail on the right (a photo count or short hint).
    pub detail: Option<String>,
    /// The text that replaces the active token in the search box.
    pub replacement: String,
    /// Whether picking this suggestion inserts a prefix that expects a value next (so the
    /// popup stays open for values rather than adding a trailing space).
    pub is_prefix: bool,
}

/// The active token and the suggestions that fit it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Completions {
    /// Byte span in the query that picking any suggestion replaces.
    pub start: usize,
    pub end: usize,
    pub items: Vec<Suggestion>,
}

impl Completions {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Applies suggestion `index` to `query`, returning `(new_query, new_cursor_chars)`.
    pub fn apply(&self, query: &str, index: usize) -> Option<(String, usize)> {
        let item = self.items.get(index)?;
        let before = &query[..self.start];
        let after = &query[self.end..];
        let add_space = !item.is_prefix && !after.starts_with(char::is_whitespace);
        let mut out = String::with_capacity(
            before.len() + item.replacement.len() + usize::from(add_space) + after.len(),
        );
        out.push_str(before);
        out.push_str(&item.replacement);
        if add_space {
            out.push(' ');
        }
        let cursor = out.chars().count();
        out.push_str(after);
        Some((out, cursor))
    }
}

/// Computes autocomplete suggestions for `query` with the caret at `cursor_chars`.
pub fn suggest(query: &str, cursor_chars: usize, sources: CompleteSources<'_>) -> Completions {
    let cursor_byte = char_to_byte(query, cursor_chars);
    let Some((start, end)) = active_token_span(query, cursor_byte) else {
        return Completions::default();
    };
    let raw = &query[start..cursor_byte];
    let (negated, body) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    if body.is_empty() {
        return Completions::default();
    }
    let neg = if negated { "-" } else { "" };

    let items = if let Some((prefix, rest)) = body.split_once(':') {
        let prefix_lc = prefix.to_ascii_lowercase();
        let needle = rest.trim_matches('"');
        value_suggestions(&prefix_lc, needle, neg, sources)
    } else if !body.starts_with('"')
        && body.chars().count() >= 2
        && body.bytes().all(|b| b.is_ascii_alphabetic())
    {
        prefix_suggestions(&body.to_ascii_lowercase(), neg)
    } else {
        Vec::new()
    };

    if items.is_empty() {
        return Completions::default();
    }
    Completions { start, end, items }
}

fn char_to_byte(s: &str, chars: usize) -> usize {
    s.char_indices()
        .nth(chars)
        .map_or(s.len(), |(byte, _)| byte)
}

/// Finds the byte span `(start, end)` of the token touching `cursor_byte`.
/// Returns `None` when the caret sits right after unquoted whitespace or at the start of an
/// empty query.
fn active_token_span(query: &str, cursor_byte: usize) -> Option<(usize, usize)> {
    let before = &query[..cursor_byte];
    if before.is_empty() {
        return None;
    }
    let mut in_quotes = false;
    let mut token_start: Option<usize> = None;
    for (idx, ch) in before.char_indices() {
        if ch == '"' {
            if token_start.is_none() {
                token_start = Some(idx);
            }
            in_quotes = !in_quotes;
        } else if ch.is_whitespace() && !in_quotes {
            token_start = None;
        } else if token_start.is_none() {
            token_start = Some(idx);
        }
    }
    let start = token_start?;

    // Extend `end` to the end of the token after the caret so completing mid-token replaces
    // the whole token cleanly.
    let mut end = cursor_byte;
    let mut quotes_after = in_quotes;
    for (rel, ch) in query[cursor_byte..].char_indices() {
        if ch == '"' {
            end = cursor_byte + rel + ch.len_utf8();
            quotes_after = !quotes_after;
            if !quotes_after {
                break;
            }
        } else if ch.is_whitespace() && !quotes_after {
            break;
        } else {
            end = cursor_byte + rel + ch.len_utf8();
        }
    }
    Some((start, end))
}

fn prefix_suggestions(typed: &str, neg: &str) -> Vec<Suggestion> {
    let mut prefixes: Vec<(&'static str, &'static str)> = Vec::new();
    let mut seen: HashSet<&'static str> = HashSet::new();
    for group in SEARCH_HELP {
        for entry in group.entries {
            if !entry.insert {
                continue;
            }
            if entry.text.ends_with(':') {
                if seen.insert(entry.text) {
                    prefixes.push((entry.text, entry.does));
                }
            } else if let Some((head, _)) = entry.text.split_once(':') {
                let p = match head {
                    "is" => Some(("is:", "Photo kind or state: is:starred, is:video")),
                    "has" => Some(("has:", "Whether it has tags, faces, GPS, album…")),
                    _ => None,
                };
                if let Some((prefix, does)) = p
                    && seen.insert(prefix)
                {
                    prefixes.push((prefix, does));
                }
            }
        }
    }

    let mut out: Vec<Suggestion> = prefixes
        .into_iter()
        .filter(|(prefix, _)| prefix.starts_with(typed))
        .map(|(prefix, does)| Suggestion {
            label: format!("{neg}{prefix}"),
            detail: Some(does.to_owned()),
            replacement: format!("{neg}{prefix}"),
            is_prefix: true,
        })
        .collect();
    out.sort_by(|a, b| a.label.cmp(&b.label));
    out.truncate(MAX_SUGGESTIONS);
    out
}

fn value_suggestions(
    prefix: &str,
    needle: &str,
    neg: &str,
    sources: CompleteSources<'_>,
) -> Vec<Suggestion> {
    let needle_lc = needle.to_lowercase();
    match prefix {
        "is" | "has" => fixed_suggestions(prefix, &needle_lc, neg),
        "tag" => ranked_values(
            prefix,
            &needle_lc,
            neg,
            sources
                .tags
                .iter()
                // A keyword only hidden photos carry is listed, with none, for Settings.
                .filter(|t| t.count > 0)
                .map(|t| (t.tag.clone(), Some(t.count.max(0) as usize))),
        ),
        "person" => ranked_values(
            prefix,
            &needle_lc,
            neg,
            sources
                .people
                .iter()
                .map(|p| (p.name.clone(), Some(p.count.max(0) as usize))),
        ),
        "album" => ranked_values(
            prefix,
            &needle_lc,
            neg,
            sources
                .albums
                .iter()
                .map(|a| (a.name.clone(), Some(a.count.max(0) as usize))),
        ),
        "folder" => {
            let mut names: HashSet<String> = HashSet::new();
            let mut entries: Vec<(String, Option<usize>)> = Vec::new();
            for folder in sources.folders.into_iter().flat_map(|m| m.values()) {
                let shown = (sources.shown_folders).is_some_and(|ids| ids.contains(&folder.id));
                if folder.hidden || !shown {
                    continue;
                }
                for candidate in folder.alias.iter().chain(std::iter::once(&folder.name)) {
                    let key = candidate.to_lowercase();
                    if !key.is_empty() && names.insert(key) {
                        entries.push((candidate.clone(), None));
                    }
                }
            }
            ranked_values(prefix, &needle_lc, neg, entries.into_iter())
        }
        "camera" => {
            let mut merged: HashMap<String, (String, usize)> = HashMap::new();
            for cam in sources.cameras {
                if let Some(name) = camera_name(cam.make.as_deref(), cam.model.as_deref()) {
                    let key = name.to_lowercase();
                    let count = cam.count.max(0) as usize;
                    merged
                        .entry(key)
                        .and_modify(|(_, c)| *c += count)
                        .or_insert((name, count));
                }
            }
            ranked_values(
                prefix,
                &needle_lc,
                neg,
                merged.into_values().map(|(n, c)| (n, Some(c))),
            )
        }
        "lens" => ranked_values(
            prefix,
            &needle_lc,
            neg,
            sources
                .lenses
                .iter()
                .map(|l| (l.lens.clone(), Some(l.count.max(0) as usize))),
        ),
        _ => Vec::new(),
    }
}

fn fixed_suggestions(prefix: &str, needle_lc: &str, neg: &str) -> Vec<Suggestion> {
    let head = format!("{prefix}:");
    let mut matched: Vec<(&'static str, &'static str, bool)> = Vec::new();
    for group in SEARCH_HELP {
        for entry in group.entries {
            if let Some(value) = entry.text.strip_prefix(&head) {
                if needle_lc.is_empty() || value.starts_with(needle_lc) {
                    matched.push((value, entry.does, true));
                } else if value.contains(needle_lc) {
                    matched.push((value, entry.does, false));
                }
            }
        }
    }
    if matched.len() == 1 && !needle_lc.is_empty() && matched[0].0 == needle_lc {
        return Vec::new();
    }
    matched.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(b.0)));
    matched
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(value, does, _)| {
            let term = format!("{neg}{prefix}:{value}");
            Suggestion {
                label: term.clone(),
                detail: Some(does.to_owned()),
                replacement: term,
                is_prefix: false,
            }
        })
        .collect()
}

fn ranked_values(
    prefix: &str,
    needle_lc: &str,
    neg: &str,
    values: impl Iterator<Item = (String, Option<usize>)>,
) -> Vec<Suggestion> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut matched: Vec<(String, String, Option<usize>, bool)> = Vec::new();
    for (name, count) in values {
        let lc = name.to_lowercase();
        if lc.is_empty() || !seen.insert(lc.clone()) {
            continue;
        }
        let starts = needle_lc.is_empty() || lc.starts_with(needle_lc);
        if starts || lc.contains(needle_lc) {
            matched.push((name, lc, count, starts));
        }
    }
    if matched.len() == 1 && !needle_lc.is_empty() && matched[0].1 == needle_lc {
        return Vec::new();
    }
    matched.sort_by(|a, b| {
        b.3.cmp(&a.3)
            .then_with(|| b.2.unwrap_or(0).cmp(&a.2.unwrap_or(0)))
            .then_with(|| a.1.cmp(&b.1))
    });
    matched
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(name, _, count, _)| Suggestion {
            label: name.clone(),
            detail: count.map(grouped),
            replacement: format_term(neg, prefix, &name),
            is_prefix: false,
        })
        .collect()
}

/// Formats a prefixed value, quoting it when it contains whitespace or quotes.
fn format_term(neg: &str, prefix: &str, value: &str) -> String {
    if value.chars().any(char::is_whitespace) || value.contains('"') {
        format!("{neg}{prefix}:\"{}\"", value.replace('"', " ").trim())
    } else {
        format!("{neg}{prefix}:{value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        tags: Vec<TagCount>,
        people: Vec<Person>,
        albums: Vec<AlbumSummary>,
        folders: HashMap<i64, Folder>,
        shown_folders: HashSet<i64>,
        cameras: Vec<CameraCount>,
        lenses: Vec<LensCount>,
    }

    impl Fixture {
        fn sources(&self) -> CompleteSources<'_> {
            CompleteSources {
                tags: &self.tags,
                people: &self.people,
                albums: &self.albums,
                folders: Some(&self.folders),
                shown_folders: Some(&self.shown_folders),
                cameras: &self.cameras,
                lenses: &self.lenses,
            }
        }
    }

    fn sources_fixture() -> Fixture {
        let tags = vec![
            TagCount {
                tag: "family".into(),
                count: 50,
                total: 50,
            },
            TagCount {
                tag: "summer hike".into(),
                count: 12,
                total: 12,
            },
            TagCount {
                tag: "fauna".into(),
                count: 3,
                total: 3,
            },
        ];
        let people = vec![
            Person {
                key: "p:1".into(),
                name: "Anna".into(),
                count: 30,
            },
            Person {
                key: "p:2".into(),
                name: "Anna Maria".into(),
                count: 5,
            },
        ];
        let albums = vec![AlbumSummary {
            id: 1,
            name: "Best of 2024".into(),
            count: 20,
            picasa: false,
        }];
        let mut folders = HashMap::new();
        folders.insert(
            1,
            Folder {
                id: 1,
                watched_id: 1,
                parent_id: None,
                path: "/p/dcim".into(),
                name: "dcim".into(),
                hidden: false,
                alias: Some("Lisbon Trip".into()),
            },
        );
        folders.insert(
            2,
            Folder {
                id: 2,
                watched_id: 1,
                parent_id: None,
                path: "/p/secret".into(),
                name: "secret".into(),
                hidden: true,
                alias: None,
            },
        );
        let cameras = vec![
            CameraCount {
                make: Some("Canon".into()),
                model: Some("Canon EOS 5D".into()),
                count: 100,
            },
            CameraCount {
                make: Some("NIKON CORPORATION".into()),
                model: Some("NIKON D750".into()),
                count: 40,
            },
        ];
        let lenses = vec![LensCount {
            lens: "EF50mm f/1.8".into(),
            count: 80,
        }];
        Fixture {
            tags,
            people,
            albums,
            folders,
            shown_folders: HashSet::from([1, 2]),
            cameras,
            lenses,
        }
    }

    #[test]
    fn plain_words_that_match_no_prefix_suggest_nothing() {
        let f = sources_fixture();
        let src = f.sources();
        assert!(suggest("", 0, src).is_empty());
        assert!(suggest("IMG_00000", 9, src).is_empty());
        assert!(suggest("lake ", 5, src).is_empty());
        assert!(
            suggest("t", 1, src).is_empty(),
            "single letter is too short"
        );
    }

    #[test]
    fn partial_prefix_suggests_matching_prefixes_without_trailing_space() {
        let src = CompleteSources::default();
        let c = suggest("cam", 3, src);
        assert_eq!(c.items.len(), 1);
        assert_eq!(c.items[0].replacement, "camera:");
        assert!(c.items[0].is_prefix);
        assert_eq!(c.apply("cam", 0), Some(("camera:".into(), 7)));

        let neg = suggest("lake -ta", 8, src);
        assert_eq!(neg.items.len(), 1);
        assert_eq!(neg.items[0].replacement, "-tag:");
        assert_eq!(neg.apply("lake -ta", 0), Some(("lake -tag:".into(), 10)));
    }

    #[test]
    fn prefixed_values_rank_and_quote_and_suppress_exact_sole_match() {
        let f = sources_fixture();
        let src = f.sources();

        // `tag:` lists tags ordered by count desc.
        let c = suggest("tag:", 4, src);
        let labels: Vec<&str> = c.items.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["family", "summer hike", "fauna"]);
        // A value with spaces gets quoted on apply, plus trailing space.
        assert_eq!(
            c.apply("tag:", 1),
            Some(("tag:\"summer hike\" ".into(), 18))
        );

        // Negated `is:` completion.
        let is_c = suggest("-is:st", 6, src);
        assert_eq!(is_c.items.len(), 1);
        assert_eq!(is_c.items[0].replacement, "-is:starred");
        assert_eq!(is_c.apply("-is:st", 0), Some(("-is:starred ".into(), 12)));

        // Already exact sole match suppresses the popup.
        assert!(suggest("is:starred", 10, src).is_empty());

        // `person:` with exact match still shown when another name shares the prefix.
        let p = suggest("person:anna", 11, src);
        assert_eq!(p.items.len(), 2);

        // `folder:` includes aliases and excludes hidden folders.
        let f = suggest("folder:", 7, src);
        let flabels: Vec<&str> = f.items.iter().map(|s| s.label.as_str()).collect();
        assert!(flabels.contains(&"Lisbon Trip"));
        assert!(flabels.contains(&"dcim"));
        assert!(!flabels.contains(&"secret"));

        // `camera:` deduplicates make/model via `camera_name`.
        let cam = suggest("camera:can", 10, src);
        assert_eq!(cam.items[0].label, "Canon EOS 5D");
        assert_eq!(
            cam.apply("camera:can", 0),
            Some(("camera:\"Canon EOS 5D\" ".into(), 22))
        );

        // `lens:` matches substrings too.
        let lens = suggest("lens:50", 7, src);
        assert_eq!(lens.items[0].label, "EF50mm f/1.8");
    }

    #[test]
    fn mid_query_completion_replaces_only_the_active_token() {
        let f = sources_fixture();
        let src = f.sources();
        let query = "tag:fa 2024";
        let c = suggest(query, 6, src);
        assert_eq!(c.items[0].label, "family");
        // Trailing space already present after `tag:fa`, so no double space.
        assert_eq!(c.apply(query, 0), Some(("tag:family 2024".into(), 10)));
    }
}
