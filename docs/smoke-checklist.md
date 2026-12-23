# Manual smoke checklist

Run this before each release, on each OS. The installed-app checks can only be done from a
real installer, so run them against the draft release's artifacts before publishing it.

Since the switch-over (spec `2026-10-16-photon-native-switch-over-design.md`) photon's window
is the one drawn by egui; the items that checked the Svelte UI's web view itself - its find
bar, its page zoom, its side-button history, its loopback video server, the browser's height
cap - went with it. The items that came with the window as it was built, sub-project by
sub-project, are at the end.

- [ ] On first launch with a fresh profile, the Pictures folder is added and scanned without asking.
- [ ] First launch with a fresh profile and photos in Pictures: the grid never says "Add a folder" and never says photon has found nothing. From the first moment it says "Looking for photos…" and the status bar shows the scan of Pictures; then the photos appear. The sidebar does not say "No folders yet". Try it with a Pictures folder that holds thousands of other files before its first photo, or on a slow share: the same, for as long as the scan takes.
- [ ] Settings → Folders → Rescan on a large folder: the status bar shows the scan at once, not only after its first 64 photos. Change one file in a watched folder: the status bar does not flash a scan line. With a watched drive unplugged, the status bar shows no scan line coming and going every half minute.
- [ ] First launch with a fresh profile and an empty Pictures folder: the grid says photon watches that folder (its path) and has found no photos or videos there, with "Add folder…" and "Watched folders…". "Add folder…" opens the system's picker directly; pick a folder with photos: at once the grid says "Looking for photos…" and the status bar shows the scan, then the photos appear, and the arrow keys work in the grid without a click. "Watched folders…" opens Settings → Folders.
- [ ] First launch with a fresh profile and no Pictures folder at all: "No photos yet", one sentence, "Add folder…" and "Or drop a folder onto this window". Cancel the picker: nothing changes. Drop a folder on the window: it is watched and scanned.
- [ ] With the only watched folder on an unplugged drive and nothing else in the library, the grid says photon cannot reach that folder, not that it has found no photos.
- [ ] Hide the only folder (Hide folder in its menu): All photos says every photo is hidden, with "Show hidden photos", which opens Hidden. It does not say photon found none.
- [ ] On the empty-library panel, Tab to "Add folder…" and change a file in the watched folder (so it is rescanned): the focus stays on the button and Enter still opens the picker. With the focus on the button, let a scan bring the first photos in: the arrow keys move the selection at once.
- [ ] In an empty library, type a search: the grid says "No photos match …", not the first-run panel. Starred says "No starred photos".
- [ ] Copy a few hundred photos into a watched folder while the grid shows it: as the scan adds them, the tiles already on screen never blink blank - they stay until the new rows replace them.
- [ ] Thumbnails appear within seconds, and scrolling stays smooth while indexing continues.
- [ ] **JPEG thumbnails through libjpeg-turbo.** Point photon at a copy of a folder of a few
  hundred real camera JPEGs (several cameras and a phone if you have them), with a fresh
  profile, on the previous release and then this one, with `RUST_LOG=photon_core=debug`.
  Note both imports' times until the last thumbnail is ready. On this release the thumbnails
  and the viewer's previews look as they did. Count the log's "libjpeg-turbo warned or failed"
  lines, each carrying the photo's path. More than a few percent of any one camera's files
  means a warning is sending them back after a nearly whole decode, and that goes back to
  the spec before release. Greyscale and CMYK files log "does not take this JPEG on" instead:
  that is a deliberate hand-back, expected, and not counted.
- [ ] **Edited photos through libjpeg-turbo's encoder, grid tiles through a box shrink.** Crop
  and turn a large camera JPEG, open it at 100% and pan around: no banding, blocking or colour
  fringes the previous release did not show, and it appears noticeably sooner. Export it with
  edits applied and open the copy in another viewer: the same picture, about the same file
  size as the previous release made. A fresh import's grid tiles look as sharp as the previous
  release's, with no moiré on fine patterns (fabric, fences, brickwork).
- [ ] **Previews at WebP method 1.** On a fresh import, open photos in the viewer before the
  full-size picture arrives (step quickly with the arrow keys): the preview looks as sharp and
  clean as the previous release's, with no new blocking in skies or smooth walls. The
  `preview` folder of the thumbnail cache is at most about a sixth larger for the same photos
  (a noisy photo's preview can come out smaller).
- [ ] In a large library, drag the grid's scrollbar (or the year strip) from one end to the other and let go: the photos on screen fill in within a moment of stopping. A slow wheel scroll shows each row's thumbnails as it arrives, with no wait, and End, Home and a sidebar folder click fill the screen at once. Open a photo, step through a few with the arrow keys, close it: the grid behind shows its thumbnails straight away.
- [ ] In a large library whose thumbnails are all cached, spin the mouse wheel as fast as it goes, then flick a trackpad hard, both down and back up: rows come onto the screen with their photos already in place, with no blank tiles filling in as they arrive. Only a scrollbar or year-strip drag, fast enough that whole screens go by at once, leaves the screen blank until it stops. End, Home and a folder click show cached photos at once, with no fade; on a fresh import, where thumbnails are still being made, each one still fades in as it arrives.
- [ ] In the viewer press `R`: within about half a second the photo is shown turned (preview first, then sharp), the caption's pixel size swaps, and back in the grid its tile is turned too. Press `R` four times quickly: it ends upright, not one turn short. Close and reopen photon: the turn is still there. The file on disk is unchanged (same size and date in the file manager).
- [ ] Press `C`: the whole photo shows with a bright rectangle and the rest dimmed; the eight handles resize, dragging inside moves, and nothing can be dragged off the photo. Choose 1:1: the rectangle becomes square *on screen* and stays square from every handle. Enter applies: the viewer shows only the crop, sharp at 100%, and the grid tile matches. `C` again shows the whole photo with the same rectangle. "Whole photo" then Enter removes the crop. Escape cancels without saving, and a second Escape is needed to close the viewer.
- [ ] Turn a cropped photo: the same part of the picture stays framed. With the info panel open on a photo with Picasa faces, the outlines still sit on the faces after a turn, and a face cropped out of the frame has no outline.
- [ ] "Original" appears in the bar only for an edited photo and restores it; its old thumbnail appears at once (it was still cached). A slideshow shows edited photos edited.
- [ ] Upgrade a real library from schema 8: no thumbnail is regenerated (the grid fills from cache as before).
- [ ] Copy a photo into another watched folder: within a scan the sidebar gains "⧉ Duplicates (2)", the view shows both files under their folders, and each one's info panel lists the other under "Identical"; clicking the path closes the viewer and lands on that copy. Edit or delete one of the two: after the next scan the row disappears.
- [ ] Save a copy of one photo at half its size into a watched folder, let the scan finish, and check both turn up under Duplicates with the copy marked "Looks the same" and its dimensions shown; clicking it locates it in the grid.
- [ ] Right-click a photo with copies: "Show N duplicates" appears with the right count, and does not appear for a photo without copies or for a multi-photo selection. Choose it: the grid holds the photo and its copies, the clicked photo is selected, and the sidebar shows "Copies of <name>" under Duplicates. Right-click one photo then quickly another: the item names the second one's count. Delete a copy on disk and wait for the rescan: the group shrinks, and with none left the grid says "No other copies of <name> any more."
- [ ] Open the Copies view on a photo that has a byte-identical copy and a look-alike, delete that photo and wait for two scans: the identical copy stays, the look-alike leaves, and the grid says the photo is no longer in the library and points to Duplicates.
- [ ] In All, a folder or a search, a photo with a copy shows a small copy mark bottom-left (a starred one shows both marks); a photo without one shows none, and in Duplicates and in a Copies view no tile is marked. Delete a photo's only copy and let the scan finish: its mark goes.
- [ ] In the viewer's info panel, a photo with copies shows "Show N duplicates in the grid" under the copies list, with the same N as the tile menu; clicking it closes the viewer and lands the grid on the Copies view with that photo selected, and the arrow keys work straight away.
- [ ] Open a camera photo's info panel: under Dates, "Taken, digitized" (or all three EXIF dates on one row) shows the capture time the caption shows, and "File modified" the time your file manager shows, in your own zone. A photo with no EXIF shows only the file's dates. On Linux, "File created" appears on ext4/btrfs and is simply absent on a filesystem or share that keeps no birth time.
- [ ] Open a photo that has both an identical copy and a look-alike: the info panel shows two headings, Identical first, and only the "Looks the same" entry shows dimensions.
- [ ] Settings → Duplicates → Find look-alikes: click through Off / Conservative / Loose. Each becomes pressed, the hint text below changes, and the Loose hint reads "Finds most look-alikes, not all of them." With it set to Off, Duplicates falls back to byte-identical files only; set it back to Conservative and the look-alikes return without a scan.
- [ ] Upgrade a real library indexed by an older photon: look-alikes appear without anything being re-scanned — the hashes come from thumbnails that already exist.
- [ ] Upgrade a real library from schema 7: the first scans finish as quickly as before, and duplicates appear shortly after the status bar stops showing a scan.
- [ ] In the viewer, `S` starts a slideshow: the window goes fullscreen, photos crossfade (no flash of black between them) at the interval from Settings → Slideshow, and the last photo is followed by the first. Space pauses and resumes; ←/→ step and the next photo then stays a full interval; the bar, zoom and ✕ fade out after the pointer rests about 2.5 s and return when it moves. Escape ends the show, leaves fullscreen and stays in the viewer; a second Escape closes the viewer.
- [ ] Press `?` in the grid: the shortcut sheet opens over it and lists the keys in seven groups, with ⌘ on a Mac where the others say Ctrl. Escape closes it and the arrow keys move the grid's selection again without a click. `?` in the search box types a question mark and opens nothing. Settings → Shortcuts shows the same list, and `?` does nothing while Settings is open.
- [ ] Press `Ctrl+F` (⌘F on a Mac) with the grid focused, with the sidebar focused, and on the People page: the caret is in the search box with its text selected. `/` does the same; typed *in* the search box or a name field it is the character. Hold `/` down from the grid: the box is focused and no slash is typed into it. On a Mac, Ctrl+F in a name field moves the caret a character (it is ⌘F that goes to the search box). Neither key does anything while a rubber band is held in the grid.
- [ ] In the search box, type a query and press Enter: the grid has the focus and the arrow keys move the selection. Back in the box, Escape clears the search; Escape again on the empty box hands the focus to the grid. `Ctrl+F` with the viewer or Settings open does nothing.
- [ ] Click the `?` at the end of the search box: a panel opens under the box listing what it understands, in two columns, all of it inside the window at the smallest window size (it scrolls if not). Click `is:starred`: the panel closes, the box reads `is:starred` with the caret after it, and the grid shows the starred photos. Type `lisbon`, open the panel and click `camera:`: the box reads `lisbon camera:` and what is typed next finishes the term. On the People page a click on a term leaves the page for the grid.
- [ ] Right-click a photo in the grid: the menu is in groups divided by hairlines (the file; star, compare, hide; keywords and people; export and duplicates; albums), with the keys at the right edge - `Ctrl+Shift+R`, `Ctrl+C`, `.`, `H`, and `C` when two to four photos are selected (⌘ on a Mac). One photo offers "Star photo" or "Unstar photo", whichever applies; several offer both, with `.` beside the one the key would do.
- [ ] With any context menu open (a tile's, a folder's, an album's, a saved search's, the viewer's, the People page's "Merge into…"): ArrowDown and ArrowUp move a highlight through the items and wrap, Home and End go to the ends, a disabled item (Rescan during a scan) is skipped, Enter does the item. Escape closes the menu and the keys work where they did before it opened - the grid's arrows move the selection without a click, and no tile is left with a focus ring of its own beside the selection's. Right-click a second photo while the first one's menu is open: the menu moves, the arrows still walk it, and `h` hides nothing. F11 with a menu open still toggles fullscreen. In the viewer's menu the hairline under the face items runs the menu's whole width.
- [ ] Viewer, menu open: press `h`, `r`, an arrow: the photo behind is not hidden, turned or stepped past; the arrow moves through the menu. Ctrl+A with a menu open does not paint the window in selection highlight.
- [ ] With the panel open: Escape in the box closes the panel and keeps the search; Escape on a term closes it and the `?` has the focus; a click on the grid or the sidebar closes it; Tab from the `?` walks the terms. With the panel open, Enter in the box, Tab on to the gear, or `?` pressed on the help button: the panel closes as the focus leaves the box, and nothing opens underneath it. Switching to another window and back leaves it open. The placeholder is not cut short in an empty box, and typed text stops short of the bookmark and the `?`.
- [ ] Select an unstarred photo in the grid and press `.`: it is starred; `.` again unstars it. Ctrl+click a starred and an unstarred photo, the starred one last: `.` unstars both; the other way round it stars both. `.` in the viewer and in compare flips the star on screen, and S in the viewer still starts the slideshow.
- [ ] Viewer: double-click a detail of a large photo. It zooms in with that detail still under the pointer, and once the full image has loaded it is sharp (one photo pixel per screen pixel, or 400% when the photo is larger than that). Double-click again: the whole photo, centred. Double-click a turn button: two turns, no zoom. A video does not zoom.
- [ ] Viewer: `+` (and `=`) zooms in, `-` out, `0` fits; the slider and the percentage follow. Hold Ctrl and turn the wheel: the photo zooms where the pointer is, and nothing else in the window scales. The plain wheel still moves between photos. A trackpad pinch zooms about as far as the fingers move (the rate is computed, not measured on hardware), and a mouse wheel notch about a fifth. Zooming with `+` while dragging a zoomed photo does not make it jump on the next move.
- [ ] Viewer: press `I` on a landscape photo with faces. The photo shrinks into the room left of the panel and nothing of it is under the panel; every face outline is on its face. Press `I` again: the photo fills the window again. At the window's smallest size the photo is still wholly visible beside the panel.
- [ ] Viewer, info panel open: double-click a detail. It zooms with that detail still under the pointer (not a panel's half-width away), and a zoomed photo stops at the panel's edge instead of running on under it. Zoom in, drag the photo as far as it goes to the left, then open the panel: no black appears between the photo and the panel.
- [ ] Viewer: the round buttons at the left and right edge step to the previous and the next photo. At the first photo the left one is dimmed and does nothing, at the last the right one; two quick clicks are two steps, not a zoom. With the info panel open the right button stands beside the panel. After a click on one, the arrow keys, `I` and Escape still work.
- [ ] Slideshow: the two buttons step through the show's order and fade with the other controls while the pointer rests; they are never dimmed, since the show goes round. While cropping they are gone.
- [ ] Slideshow with the info panel open (press `I` during a show): each photo fades out where it stood, beside the panel; it does not jump larger or run under the panel on its way out. A show of a single photo: both buttons fade with the other controls while the pointer rests.
- [ ] A photo that cannot be shown, info panel open, at the window's smallest size: the message is in the room beside the panel, between the two buttons, not under either.
- [ ] A video with the info panel open: its controls are centred under the video and end before the panel.
- [ ] Close the viewer with Escape, then press an arrow key: the selection moves in the grid at once, without a click first.
- [ ] Viewer: drag the zoom slider, then without clicking anything else press `0`, `i` and `.`: the photo fits, the info panel opens and the star flips. The arrow keys still move the slider while it has the focus. On a video, click the volume slider and press Space: it pauses.
- [ ] Open a photo, press `?`: the sheet opens over the viewer. While it is up, the arrow keys, `H` and `R` do nothing to the photo behind it and Tab stays inside the sheet; Escape closes the sheet and not the viewer, and the arrows step photos again. The same over Compare (select two photos, `C`, then `?`): `1`-`4` and `S` are held, and work again after it closes. During a slideshow the sheet holds the show; closing it carries on.
- [ ] Start a rubber band in the grid and press `?` with the button still down: nothing opens.
- [ ] Start a slideshow from a window that is already fullscreen (F11 first): ending the show leaves it fullscreen. F11 toggles fullscreen from the grid, the viewer and Settings.
- [ ] Settings → Slideshow: the field shows the stored interval; entering 0 or 999 snaps to 1 or 60; the next slideshow uses the new value.
- [ ] Settings → Slideshow → tick **Shuffle**, then play a folder of a few dozen photos: the order is mixed, neighbours in the grid do not follow each other, no photo repeats before all have shown, and videos are still skipped. Left goes back to the photo just seen, Right forward again. Each change still crossfades (the next photo is not preloaded in a shuffled show, so on a slow disk the old photo holds a moment longer rather than cutting to black). Start a second show: the order differs. Untick it: the next show plays in order. The checkbox is still ticked after a restart.
- [ ] Tab into the grid with nothing selected: a ring shows around the photo area, so the keys' target is visible. Press ArrowDown and the ring gives way to a tile's selection ring. Clicking a tile shows no ring around the whole area.
- [ ] Shrink the window to its minimum width with the viewer open on a photo with a long file name: the toolbar's buttons stay clear of the zoom slider and the name ellipsises. Widen it again and the whole name comes back.
- [ ] Open the info panel over a bright, nearly white photo: the camera, lens and duplicate-path links and the "Add a keyword" placeholder are all comfortably readable against the glass.
- [ ] Double-click or Enter opens the viewer with an image in about 100 ms. The full resolution follows. ←/→, Home/End, Esc and Backspace work.
- [ ] In a folder of large photos, hold → for two seconds and let go: the previews flick past, and the photo it stops on turns sharp within about half a second rather than after a wait for every photo passed. A single → shows the next photo's preview at once and the sharp one a moment later.
- [ ] The mouse's back side button closes the viewer. Worth checking on each OS: each delivers side buttons its own way.
- [ ] The gear at the right of the top bar opens Settings. Escape, the close button and a click outside the dialog close it, and focus returns to the gear.
- [ ] Settings → Folders lists every watched folder with its path, photo count and status, and the status shows scan progress live.
- [ ] "Add folder…" in Settings adds a folder. Adding a folder inside a watched one is refused with a clear message.
- [ ] Rescan works from Settings and from a sidebar folder's right-click menu. "Remove…" in Settings asks first, works during a scan, and leaves the files on disk.
- [ ] Settings → About shows the version matching the release tag, and its "Reveal" opens the folder holding `library.db`.
- [ ] Settings → Statistics: "Counting…" gives way to a summary line (photos, videos, size, years) that matches the status bar's photo count in All photos plus the Videos count, then Years, Cameras and Lenses with bars. Click a year: Settings closes, the search box reads `from:2019 to:2019`, the grid shows that year and the arrow keys work in it without a click. Click a camera, then a lens: the same, with `camera:"…"` and `lens:"…"`, and the grid's count equals the row's number. Hide a photo and reopen Statistics: the total drops by one. On a large library the section opens without the dialog freezing.
- [ ] Settings → About shows Memory, updating every couple of seconds while About is open. It is close to photon's own figure in the system monitor (PSS on Linux, Task Manager's Memory column on Windows, Activity Monitor's Memory on macOS).
- [ ] With a few hundred tags, Settings → Tags stays centred in the window and the list scrolls inside the dialog.
- [ ] Settings → Tags lists every tag with its photo count, and the filter box narrows it. Rename a tag: Enter saves, Escape or clicking away cancels (Escape does not close Settings), a blank name is refused. The sidebar's Tags list and an open Tag view follow the new name.
- [ ] Renaming a tag to another existing tag asks to merge, then shows one tag whose count is the photos carrying either. "Remove…" asks first, and the tag disappears from the sidebar and from search.
- [ ] With the viewer's info panel open on a tagged photo, rename one of its tags in Settings: the panel shows the new name without reopening the photo, and the zoom and pan stay as they were.
- [ ] Rename a tag onto an existing one and decline the merge: the field stays open with what you typed.
- [ ] Each rename or removal appears under Changes, and "Restore" brings the original tag back. Rescanning the folder does not undo a rename, and the photo files' keywords are unchanged (check in another app).
- [ ] After removing every folder, the sidebar offers "Add a folder in Settings…", which opens Settings on Folders.
- [ ] Unplugging a drive with a watched folder dims its folder and tiles after a rescan. Nothing disappears.
- [ ] Type a search, then click the bookmark at the right of the box: a **Searches** group appears in the sidebar with the query as its name, and the bookmark fills. Click the bookmark again: nothing happens (it is inert, not a toggle). Clear the box and type the same query again — the bookmark is filled straight away, and with a trailing space too.
- [ ] Click the saved search in the sidebar from a different view: the box fills with the query and the grid shows its photos. Type fast in the box and click a saved search before the typing settles: the grid shows the saved search, not the half-typed text.
- [ ] Right-click a saved search → Rename…: the field opens with the name selected, Enter saves, Escape cancels. Delete… asks first; after deleting, the photos stay on screen and the box still holds the query. Both `lake OR pond` and `lake or pond` can be saved separately (capitals are operators, so they are different searches).
- [ ] Upgrade a real library from schema 10: it opens, and an older photon then refuses it with a clear message rather than a crash.
- [ ] Drop a `.tif` and a `.bmp` into a watched folder: both appear after the scan with correct thumbnails, and their tiles show the right shape (not stretched or letterboxed). Open each in the viewer at 100%. A TIFF the decoder cannot read (16-bit, CMYK, or JPEG-compressed — save one from GIMP or Photoshop to get one) shows the failed-thumbnail placeholder rather than an empty tile, and does not stall the folder's other thumbnails.
- [ ] Drop AVIFs into a watched folder: one from a phone (tiled, rotated), one exported by an editor, one with transparency. All appear after the scan, upright, with thumbnails whose shape matches the tile. Open each in the viewer at 100% on Windows, macOS and Linux. The full-size picture must be framed the same as its thumbnail. Turn one and crop one: the edit shows in the grid and the viewer. A truncated `.avif` (cut a copy in half) shows the failed-thumbnail placeholder and does not stall its folder.
- [ ] **rav1d's assembly (x86-64 installers only).** On an x86-64 machine, with a fresh profile, import a folder of a few dozen AVIFs on the previous release and on this one, and note both times until the last thumbnail is ready: this one should take well under half as long. The thumbnails look the same. The arm64 dmg is built without it and imports at the previous speed.
- [ ] Ctrl/Cmd+Shift+R and "Reveal in file manager" open the system file manager at the file.
- [ ] On Windows, add an SMB share (`\\server\photos` or by IP) as a watched folder: Settings → Folders shows it as `\\server\photos`, not `\\?\UNC\server\photos`, and "Reveal" there, on a sidebar folder and on a photo in it all open Explorer rather than failing. A library that already held the share from an older photon shows the same after the upgrade, with its photos, stars and albums intact (the share's thumbnails are rebuilt once).
- [ ] The viewer's caption reads name, capture time, resolution, size and position, e.g. `IMG_1234.JPG · Jun 15, 2024, 12:30 PM · 4000 × 3000 · 3.2 MB · (12 / 240)`. The capture time matches what the camera wrote, not shifted by your time zone.
- [ ] Clicking the caption copies the file name to the clipboard and shows "Copied" for about a second. Paste somewhere to confirm.
- [ ] Right-click a single photo in the grid, and right-click in the viewer: "Open in default app" opens the file in the system's image viewer (not in photon). It is missing from the grid's menu when several photos are selected. On a turned or cropped photo it opens the untouched file.
- [ ] Right-click in the viewer: "Locate in photon" closes it and lands the grid on that photo, selected and in view — also from Starred, Recent or a search, where it switches back to All first. "Reveal in file manager" opens the file's folder. Escape closes the menu before it closes the viewer.
- [ ] A library that cannot be opened (for example a corrupt database, or one written by a newer photon) shows an error dialog and photon exits, with no empty window sitting behind it.
- [ ] A watched folder whose drive is offline and which has never been scanned appears in Settings → Folders as Offline, and can still be rescanned, revealed or removed from there.
- [ ] A release build (see Development above) starts and shows the library — not a blank window.
- [ ] If a scan removes photos while the viewer is open, the viewer shows "This photo is no longer available" rather than a blank frame, and Escape still returns to the grid.
- [ ] Select a few photos, one of them turned or cropped, and right-click → "Export 3 photos…". Choose a folder: the path shows in the dialog. Export: the status bar counts up, a toast says how many landed and where, and the folder holds the copies — the edited one as you see it in photon, the others byte-identical to the originals (same size in the file manager). **The watched folder itself is unchanged**: same files, same sizes, same dates.
- [ ] Untick "Apply edits to the copies" and export the edited photo again: the copy is the original, uncropped picture, and the checkbox is still unticked the next time you open the dialog (it is remembered).
- [ ] Export a selection holding a large photo, a small one (under 1280 px), a video and a GIF with **Longest edge** at 1280 px: the large photo's copy is 1280 px on its long edge and looks right (not soft, colours as before), the other three are byte-identical to their originals. Open the dialog again: it reads **Original size**. The size list opens upwards and Escape closes the list without closing the dialog.
- [ ] Export into a folder that photon watches: as soon as you pick it the dialog says so in red, keeps itself open and refuses to export. A folder that merely *contains* a watched one (your home folder, with `~/Pictures` watched) is accepted.  Export a second time into a folder that already holds a copy of the same name: the new file arrives as `name (2).jpg` and the first one is untouched.
- [ ] Press on the grid and drag: a rectangle follows the pointer, every tile it touches rings as you go, and releasing keeps them selected — the status bar's count agrees. Dragging back over a tile takes it out again. Start the drag on a photo, not just on the space between them, and it still bands rather than selecting that one photo.
- [ ] Press and release without moving: that is still an ordinary click, and it selects the one photo. Drag a band that *ends* on a photo: the band's selection survives the release rather than collapsing to that photo.
- [ ] Hold Ctrl/Cmd (or Shift) while dragging: the band adds to what was already selected. Press Escape mid-drag: the rectangle goes and the selection you had before the drag comes back.
- [ ] Scroll the wheel mid-drag: the rectangle stays over the photos it was drawn across rather than sliding off them. Drag over a folder header: no text gets selected.
- [ ] Press Enter or double-click mid-drag: the viewer does not open and the grid does not keep scrolling behind it. (Touchscreen, if you have one: flick the grid to scroll it — the flick must not leave a rectangle behind, and afterwards a normal drag still starts a band.)
- [ ] **Hold the band near the bottom edge**: the grid scrolls under it and the band keeps growing, faster the closer to the edge you hold it, and the tiles it passes ring. Hold it near the top edge and it scrolls back. Let go: the count in the status bar matches what the rectangle covered, including rows that were still loading as they went past. At the end of the library it simply stops scrolling.
- [ ] **Drag a box over empty space** — below the last row, or beside a short one — and release: the selection is cleared, not put back. With Ctrl/Cmd held, the same drag leaves what was already selected alone.
- [ ] **Drag the grid's own scrollbar**: it scrolls, and no rectangle appears. (The scrollbar belongs to the same element the band listens on, so a press on the thumb arrives looking like a press on the grid.)
- [ ] Right-click a photo to open the menu, then drag a band elsewhere: the menu closes rather than sitting over the new selection describing the old one.
- [ ] Select several photos spanning two folders and right-click → "Add keyword to 12 photos…": the dialog opens with the field focused and lists the library's keywords; typing narrows them; Enter (or clicking one) writes it to all of them and a toast says how many took it. The keyword then shows in the sidebar's Tags list, finds all of them in search, and appears in each photo's info panel.
- [ ] "Remove keyword from …" on the same selection takes it off every one of them, including photos that carry it as their own metadata keyword — and it stays gone after that folder is rescanned.
- [ ] In the dialog, Escape and the × close it without writing anything, and the selection behind it is still selected. **Then press an arrow key straight away: the grid moves.** (Closing the dialog has to hand the keyboard back; the grid's keys live on the grid, so focus left on nothing makes them all dead.) While the dialog is open, Tab must stay inside it — the gear, the sidebar and the tiles behind the dimming are not reachable.
- [ ] Type a keyword you have renamed in Settings → Tags: the toast names the *new* name, and that is the name the photos carry. Remove a keyword from a selection twice: the second toast says it changed nothing rather than repeating the count.
- [ ] Open a photo, type a keyword in the info panel and press Enter: the chip appears at once, and the keyword shows in the sidebar's Tags list and finds the photo in search.
- [ ] Click the × on a keyword that came from the photo's own metadata: it goes from this photo only, and stays gone after the folder is rescanned.
- [ ] Rename that keyword in Settings → Tags: the photo's chip follows to the new name.
- [ ] With the viewer open on a photo, zoomed and panned, copying a photo into a folder that sorts *ahead* of it leaves the viewer on the same photo, at the same zoom and pan, with its caption renumbered. (The offset the viewer holds shifts when the grid is rebuilt; this is the check that it re-finds its photo rather than sliding onto the next one.)
- [ ] Start an import of a few hundred photos into a folder that sorts *ahead* of the one you are viewing, and arrow through large photos while it runs: each one still turns sharp after the preview, rather than staying on the blurry preview. A video playing meanwhile keeps playing, and a slideshow started during the import keeps advancing.
- [ ] Open a photo, arrow a few hundred photos on, star one (or resize the window), then press Escape: the grid lands on the photo you closed on, ringed, and Ctrl+C and H act on it straight away.
- [ ] Copying a photo into a watched folder makes it appear in the grid within a few seconds, with no manual rescan.
- [ ] Deleting a photo on disk removes it from the grid.
- [ ] Renaming a folder on disk moves its photos in the tree within a few seconds.
- [ ] Unplugging a watched drive dims it; plugging it back in restores it within about a minute, unattended.
- [ ] Typing part of a folder's name in the search box finds its photos.
- [ ] `from:2019 to:2019` shows only photos taken in 2019. Typing `from:2019-0` on the way to `from:2019-06` never blanks the grid or shows the wrong month in between: the half-typed term is ignored until it is a date.
- [ ] The search box stays put at the top of the window while the folder list and the grid scroll.
- [ ] The bar between the folder list and the grid resizes the list along its full height: dragging it stops at a minimum width and at half the window, the grid reflows to the new width, and with the bar focused (Tab) the arrow keys resize it too. The list's lower-right corner no longer has a resize grip.
- [ ] With a few thousand folders, dragging that bar stays smooth. Scroll the folder list end to end: nothing jumps or resizes as years come into view. Tab through the folders: the focus ring is whole on the first and last folder of every year, and on folders far below the part of the list already shown.
- [ ] Clearing the search box restores the full library.
- [ ] With photos from several years, a year strip shows right of the grid's scrollbar: years sit where they start, a line marks the current position and follows scrolling, hovering shows a year bubble, and pressing or dragging scrolls there — pressing on a printed year lands on that year's first folder, the same folder the sidebar lists first under it. The strip is absent in Recent, with a single year, and when everything fits on screen.
- [ ] `lake bell` shows only photos matching both words; `lake OR bell` shows photos matching either; typing `lake OR` on the way there keeps showing the `lake` results rather than flashing empty.
- [ ] Open the info panel on a dark photo, a bright one and a contrasty one: the histogram under the exposure row leans left, leans right, and has two humps. Crop a photo to its sky: once the new thumbnail is drawn the histogram moves right. A photo with a blown sky shows a full-height column at the right edge with the rest of the curve still readable. A video shows no histogram, and neither does a photo whose thumbnail failed.
- [ ] In the viewer's info panel, click the camera (then, on another photo, the lens): the viewer closes, the search box reads `camera:"…"`, and the grid shows that camera's photos, the clicked one among them.
- [ ] Search `is:starred`: the grid shows what Starred shows. `-is:starred` shows the rest. `tag:` with one of the sidebar's tags, `person:` with a Picasa name, `album:` with an album's name and `folder:` with a folder's name each show that tag's, person's, album's or folder's photos; a bare person's name finds nothing unless a file or folder is named so. Rotate a photo, then `is:edited` finds it. Typing `is:st` on the way to `is:starred` does not flash an empty grid when other words are in the box.
- [ ] Open a phone photo's info panel: **Location** shows coordinates that match where it was taken (check the hemisphere letters). "Photos nearby" closes the viewer, fills the box with `near:…` and shows that photo among the ones taken around it; adding `,25km` widens it. "Open in OpenStreetMap" opens the browser on that spot with a marker. A photo with no GPS (a scan, most cameras) shows no Location section. `has:gps` lists every photo with a position. After upgrading an existing library, positions appear once each folder has been rescanned.
- [ ] Click **On this day** in the sidebar: the box reads `on:MM-DD` for today's date, the row is highlighted, and the grid shows photos from that day in several years (or "no matches" if there are none - copy a photo's date into the query to check one that has). Add `to:2020`: only the earlier years stay, and the row is no longer highlighted. Clear the box: the library returns.
- [ ] Clicking a folder in the sidebar while a search is active leaves search and lands on that folder, and the search box empties. So does clicking Starred, Recent, an album, a person or a tag.
- [ ] Type a query, pause briefly, then keep typing without pausing again (e.g. type "beach", wait, then add "es" to make "beaches"): the box keeps every character you typed and never snaps back to an earlier, shorter query.
- [ ] Edit the search box, then immediately (within ~150ms) click a folder or Starred: the click's destination is what stays on screen — the grid must not jump back into a search a moment later.
- [ ] Click Starred and start typing a search straight away: the typed text stays in the box and the grid ends up showing that search, not Starred under an empty box.
- [ ] With Starred active and the search box empty, press Escape in the box: it stays on Starred rather than switching to All.
- [ ] With Starred or a search active, click a watched root (a bold top-level row) rather than a year row: it lands on that root's photos, the same as a year row does.
- [ ] Type text into the search box, then click a folder within about 150ms: the pending search is cancelled, so the box keeps the text (filtering nothing) until you clear it or press Escape.
- [ ] While a folder is being rescanned, the status bar shows "Scanning <folder>… N of ~M files (P%)" with a bar that fills, where M is the folder's photo count before the scan; a folder's first scan shows a moving indeterminate bar and a plain file count instead. Photos the scan adds are reported as "new or changed". The bar disappears when the scan ends.
- [ ] On a library large enough to exhaust the system's watch limit, the status bar says live updates are limited rather than silently missing changes.
- [ ] A folder added with "Add folder…" while photon is running picks up changes on disk within a few seconds, with no restart.
- [ ] Once a folder whose live updates were limited recovers, the status bar stops saying so without a restart.
- [ ] Select three photos in the grid and press `C`. Zoom into one corner with the wheel and drag: all three should move together, over the same part of each photo.
- [ ] Zoom past 100% on the focused pane and check it sharpens while the others stay as they were — only the focused pane asks for the full-size render.
- [ ] Start a pan and press Escape: the pan should stop and compare should stay open. Press Escape again to leave.
- [ ] Leave compare and check the grid's arrow keys, Enter and Escape still work without clicking first.
- [ ] Select one photo, then five, and check `C` does nothing and the menu offers no Compare; right-click 2–4 selected photos instead and choose Compare from the menu — it opens the same overlay.
- [ ] Select two photos with different pixel dimensions and press `C`: both panes print their size; select two with the same dimensions and it is left off both.
- [ ] Press `1`–`4` and Tab/Shift+Tab: the focus ring moves pane to pane, and Tab cannot walk out of compare into the grid or topbar behind it.
- [ ] Press `S` on the focused pane: a star badge appears on it, and the grid shows it starred after closing compare with Escape.
- [ ] Press `Enter` on a pane: the viewer opens on that exact photo and compare is gone.
- [ ] Drag to pan, release, then drag again: the second drag still works (a leaked pointer capture would kill it). Click the ✕ in the corner instead of Escape: it closes compare the same way.
- [ ] The downloaded installer runs, and photon starts from the installed location — not from a checkout.
- [ ] photon appears in the applications menu (Start menu, Launchpad) with the right name and icon.
- [ ] On Windows, the `.msi`'s install-folder page has an unticked "Create a desktop shortcut" box. Installing with it left unticked makes no desktop shortcut; installing again (over the top) with it ticked makes one; uninstalling removes it. Installing over 0.25.2 or older with it unticked removes the shortcut that version made.
- [ ] A freshly installed photon watches the Pictures folder on first launch, with no folder added by hand.
- [ ] On macOS, the permission prompt for the Pictures folder appears. Denying it shows "Live updates limited" in the status bar rather than silently indexing nothing.
- [ ] On Linux, `sudo apt install ./photon_*.deb` pulls in what it links (GStreamer's libraries among them) on a clean machine, and photon starts rather than failing on a missing library.
- [ ] On Linux with NVIDIA's proprietary driver, under Wayland and under X11, photon starts and stays open.
- [ ] The security warning each OS shows matches what the README's "photon is not code-signed" section says to expect.
- [ ] `sha256sum -c SHA256SUMS --ignore-missing` passes against the downloaded files.
- [ ] On a freshly built library, photos rated in Picasa show under Starred with a matching count, once the first scan has finished.
- [ ] Clicking Starred shows only starred photos; clicking any folder returns to the full library at that folder.
- [ ] A library carried over from v0.2.0 picks up stars on the first scan of each folder, without being deleted and rebuilt.
- [ ] A folder starred in Picasa shows exactly those photos under Starred after a scan.
- [ ] Starring a photo in Picasa and rescanning makes it appear under Starred, without deleting the library.
- [ ] Un-starring a photo in Picasa and rescanning makes it disappear from Starred.
- [ ] After a full scan, no photo file's modification time has changed — photon never writes a photo file, and an INI changes only when a star is clicked.
- [ ] Starring a photo in the viewer writes `star=yes` into the folder's `.picasa.ini`; opening the folder in Picasa (or refreshing it) shows the star. Unstarring clears it there too.
- [ ] Starring a photo in a folder whose INI carries `faces=`, `filters=` or `backuphash=` lines leaves every one of those lines exactly as it was, and Picasa's face tags and edits for the folder survive.
- [ ] Starring a photo in a folder with only an old `Picasa.ini` edits that file and creates no `.picasa.ini` beside it; the folder's other stars stay.
- [ ] On Windows, `.picasa.ini` is still hidden after a star is toggled.
- [ ] On Windows, macOS and Linux: with a watched folder of many subfolders, star (or unstar)
  photos in 10 or more different folders at once from a selection: the stars show at once and
  the status bar shows no scan of the folder afterwards (an INI-only change is reread, not
  walked; a scan showing up here means the platform reports the folder itself as changed, and
  the fast path does not apply there).
- [ ] The tile of a starred photo shows a ★ badge, which appears and disappears with the toggle, and the sidebar's Starred count follows.
- [ ] Unstarring the photo on screen while Starred is showing keeps it on screen with no "n / m" in the caption; ArrowLeft goes to the previous starred photo, ArrowRight to the next, Escape returns to the grid.
- [ ] Select three photos in All, right-click, **Hide 3 photos**: they leave the grid, the photo after them is selected (ArrowRight carries on from there), and a **Hidden** row appears in the sidebar with a count of 3. Hidden shows exactly those three; **Unhide 3 photos** there brings them back, and the row disappears once nothing is hidden.
- [ ] In Duplicates, hide one of two byte-identical copies: both leave Duplicates and its count drops by two. The same with two look-alikes.
- [ ] In the viewer, right-click → **Hide photo**: the photo stays on screen without "n / m", ArrowRight goes on to the next photo, and the right-click menu now says **Unhide photo**, with **H** at its right edge. Escape: the grid no longer holds it.
- [ ] In Duplicates, select a photo and press **H** a few times: each press hides the selected photo and selects the next one, and the grid scrolls to keep it in view. In Hidden, **H** unhides. With Ctrl, Alt or Cmd held, **H** does nothing.
- [ ] In the viewer, **H** hides the photo on screen (it stays showing, the menu now says **Unhide photo**) and a second **H** unhides it. With the zoom slider focused, **H** still hides: a slider keeps only the keys that move it.
- [ ] Right-click a folder in the sidebar → **Hide folder**: it leaves the sidebar and its photos leave All; in Hidden the folder is listed and its right-click menu says **Unhide folder**. Copy a new photo into that folder: after the scan it is in Hidden, not All. A subfolder of it stays visible. **Unhide folder** brings every photo back.
- [ ] Right-click a folder → **Rename in photon…**: the field opens pre-filled and selected; type a name and press Enter. The sidebar and the grid header show it, the header's path still ends in the directory's name, and the directory on disk is unchanged. Sort by name: the folder sorts by its new name. Search for it: its photos are found. Rename it to an empty field: the directory name returns. Set it again, then **Use folder name** from the menu does the same. Escape in the field changes nothing.
- [ ] Open a photo from Hidden, right-click → **Locate in photon**: the grid lands on it in Hidden, not in All. In Hidden, clicking a folder in the sidebar stays in Hidden.
- [ ] Open the Copies view of a photo with one identical copy and hide the photo from its tile menu: the copy stays, with the line "… is hidden; these are its copies". In Hidden, that photo's menu offers no "Show 1 duplicate".
- [ ] Open a photo in the viewer from a selection, **Hide photo**, Escape: nothing is selected, and Ctrl+clicking another photo says "1 selected", not 2.
- [ ] Add a folder whose `.picasa.ini` has `hidden=yes` for one photo: that photo is in Hidden, not in All. Unhide it in photon and rescan: it stays visible.
- [ ] Hide a starred photo that has a keyword and is in an album: Starred's, the keyword's and the album's counts in the sidebar each drop by one, and a search for its file name does not find it.
- [ ] Clicking ★ while zoomed in toggles the star and does not start a pan.
- [ ] In the viewer, `R` turns the photo clockwise and `Shift+R` anticlockwise, as do the ↻ and ↺ buttons; a landscape photo turned on its side fits the window's height rather than being clipped, zoom and pan still work on the turned photo, and the next photo opens upright. No file's modification time changes.
- [ ] The ⓘ button (or `I`) opens the info panel with the camera, lens and exposure line for a photo from a camera, and "No camera data" for a screenshot. Esc still closes the viewer with the panel open.
- [ ] A photo with keywords written by Picasa, Lightroom or digiKam lists them under Keywords in the info panel, and each appears under Tags in the sidebar with a count; clicking a tag shows exactly those photos.
- [ ] A folder whose `.picasa.ini` names faces lists the names under People in the info panel, outlines each face over the photo while the panel is open (also after `R`), and lists the person in the sidebar's People group; clicking the person shows their photos. Naming a new face in Picasa appears within a rescan, without the photo changing.
- [ ] "New album…" in the sidebar takes a name on Enter and cancels on Escape or an empty name. A tile's right-click menu adds the photo to an album; in the album view it offers "Remove from". The info panel's checkboxes add and remove too, and the sidebar count follows. Rename and Delete… work from the album's right-click menu, and deleting the album on screen returns to All.
- [ ] On a real Picasa library, `grep -rl --include='*icasa.ini' '^\[\.album:' <library>` finds INIs, and their albums appear under Albums with the Picasa icon and Picasa's photo counts. **This confirms the INI album format, which was designed from documentation; if it fails, the parser changes before release.**
- [ ] Right-clicking a Picasa album opens no menu; the grid's "Add to album" does not list it; its view offers no "Remove from".
- [ ] The info panel lists the photo's Picasa albums below the album checkboxes, without checkboxes.
- [ ] Renaming an album in Picasa and rescanning renames it in photon.
- [ ] Rename an album in Picasa (which rewrites every member folder's INI) with photon
  running: the album's new name shows after a moment, with no full scan.
- [ ] A photo captioned in Picasa shows its caption under the photo, at the top of the info panel, and during a slideshow after the controls fade.
- [ ] Searching a word of that caption finds the photo.
- [ ] A photo whose camera wrote only an EXIF description (e.g. "OLYMPUS DIGITAL CAMERA") shows no caption.
- [ ] Typing a camera name, a lens, a keyword, `50mm`, `f/1.8`, `iso400` or a date like `2024-06` in the search box finds the matching photos.
- [ ] On a library built by v0.12 or earlier, the first scan after upgrading fills in camera data and keywords for existing photos without changing their thumbnails, and the second scan does not re-read them.
- [ ] Clicking Recent shows the newest photos first across folders, capped at 500, as one continuous run of tiles with no folder headers and no gaps where the folder changes.
- [ ] While Recent is shown, the sidebar lists each contributing folder once with the photos it contributes, and the viewer's caption counts through the 500 rather than restarting at "1 / 1" on every photo.
- [ ] From Recent, clicking a folder or a watched root returns to the full library at that folder.
- [ ] Scrolling to a folder partway down the library, quitting and reopening opens the grid at that folder — and closing from Starred or Recent instead still returns to the folder that was last browsed in the library view.
- [ ] Removing the watched folder the grid was last showing, then reopening, lands at the top of the library rather than failing.
- [ ] Maximising the window, quitting and reopening brings photon back maximised (the case this was built for, on Windows).
- [ ] Resizing and moving the window, then quitting and reopening, restores that size and position — including on a second monitor, while it is still attached.
- [ ] Unplugging the monitor a window was last on and reopening puts photon on a screen that exists, rather than off-screen.
- [ ] A library that cannot be opened still shows the error dialog, and the launch after it has a visible window — window state must never carry the hidden window forward.
- [ ] Settings → Appearance → Dark, then Light, then System: the whole window follows at
      once, and so does the title bar. With System, switching the desktop between light
      and dark switches photon without a restart.
- [ ] On a light desktop: Settings → Appearance → Dark, then System: photon returns to light
      without a restart.
- [ ] Pin Light on a dark desktop (or Dark on a light one), quit, relaunch: the first frame
      is already the pinned theme, with no flash of the other - and so is the title bar, from
      the moment the window appears, not a second later.
- [ ] Pin a theme, then change the desktop's scheme: photon does not move.
- [ ] Checkboxes, the crop ratio menu and the scrollbars match the theme.
- [ ] Tab through the top bar, sidebar and Settings: every control shows the same blue
      focus ring, and opening the viewer or Settings draws no ring around the window.
- [ ] In Light and in Dark: the top bar, sidebar and status bar are one tinted surface with
      hairline dividers; the active sidebar row is a blue-tinted pill and its count stays
      readable; hovering a row tints it.
- [ ] Sidebar icons (star, clock, copies, the chevrons and the three group icons) are crisp
      and follow the text colour; no emoji or box glyph appears anywhere in the shell.
- [ ] Tab through the sidebar: the focus ring shows whole on every row, not clipped at the
      panel's edge. Drag the splitter, and resize it with the arrow keys, as before.
- [ ] A long album or folder name ellipsises and its count stays right-aligned at every
      sidebar width.
- [ ] In Light and in Dark: a selected tile has a blue ring drawn inside its edge, whole on
      all four sides, that stays visible over a white, a black and a blue photo; selecting
      does not resize the photo; arrow-key selection shows the same ring, whole and
      unclipped, including after ArrowUp/Home and on Recent's first row.
- [ ] Scroll a long library top to bottom, then drag the timeline: folder headers never
      overlap the first tile row, and the year bubble follows the pointer.
- [ ] A starred tile's amber star is legible over a bright photo; a photo that cannot be
      shown has a warning icon, not an emoji.
- [ ] Right-click a tile in Light: the menu is distinct from the grid behind it. Provoke an
      error toast (open an offline folder's photo): it is readable in both themes.
- [ ] With photon in Light, open a photo: the viewer is black and its toolbar, info panel,
      zoom control, menu and checkboxes are all dark, with the dark theme's blue.
- [ ] The toolbar reads over a white photo and over a black one; on a machine where the
      blur is missing it is still legible. Star, rotate, crop, slideshow and info all still
      work, and a disabled tool looks disabled.
- [ ] Crop: the rectangle, its eight handles and the dimming outside it are where they were;
      dragging a handle, Apply, Cancel and Whole photo behave as before.
- [ ] Info panel open, star a photo, add and remove a keyword, tick an album: the photo on
      screen does not reload, and zoom and pan are kept.
- [ ] Slideshow: after a few seconds without the pointer the toolbar, zoom and close fade
      out, and come back when it moves.
- [ ] At the minimum window width (800px), open a photo with a long file name: the toolbar
      and the zoom control may meet; nothing becomes unreachable.
- [ ] On Windows, with photon in Light: open the crop tool and its ratio list — the list is
      readable (dark text on light, or light on dark, never light on light).
- [ ] Settings in Light and in Dark: the header and section list are tinted, the content is
      not; the active section is a blue-tinted row; every button changes shade slightly under
      the pointer, "Add folder…" is the one blue button, and "Remove…" is red text.
- [ ] Settings → Tags with hundreds of tags: the dialog stays centred and its corners stay
      rounded while the list scrolls.
- [ ] Ctrl+click (Cmd on macOS) three photos: each gets a ring, the status bar reads
      `3 selected`. Shift+click a fourth further down: the run between the last Ctrl+click and
      it is selected. A plain click anywhere collapses back to one.
- [ ] Click a photo deep in a large library and press Page Down three times, then Page Up:
      each press moves the ring about a screenful, in the same column, and the grid follows
      it. The keys keep working however far the clicked photo has scrolled away (on Windows
      the click used to leave the focus on the tile, and the keys died once it was gone).
- [ ] Deep in a large library, click a photo and press End: the last photo is ringed, and
      `H` hides it (and `.` stars it) without an arrow key first. The same with Home.
- [ ] Click a photo, press Shift+End, then Enter and Escape: the whole range is still
      selected. Star it with `.` and press Shift+Left: the range shrinks by one from its far
      end; it does not collapse to two photos.
- [ ] In a very large library press Shift+End and at once Escape (or click a photo): the
      selection stays cleared (or on that photo); the range does not appear a moment later.
- [ ] With nothing selected (click the grid's background), Page Down scrolls a page and
      selects nothing.
- [ ] Click a photo, then Shift+Right three times: four are selected. Shift+Down adds a row,
      Shift+Left takes one back off, Shift+Page Down adds a screenful, Shift+End reaches the
      last photo. A plain arrow collapses to one. Hold Shift+Right for a few seconds: the
      selection grows a photo at a time without stalling or jumping back.
- [ ] Click the button at the left end of the top bar (or press Ctrl+B; ⌘B on a Mac): the
      sidebar goes and the photos take its room, a column or two more, with the photo that
      was at the top still at the top. Again: the sidebar is back at the width and the scroll
      position it had, its groups open as they were, and the grid is where it was. Do it deep
      in a large library: the place is kept both ways. Scroll the grid through a few folders
      while the sidebar is hidden, then show it: the marked folder's row is wholly in view,
      not cut off at the bottom. Hold Ctrl+B down: the sidebar changes once, not on every
      repeat of the key.
- [ ] Hide the sidebar, quit and start photon: it starts hidden, with no flash of a sidebar.
- [ ] With the focus on a sidebar row (click Starred, then Tab), press Ctrl+B: the arrow keys
      move the selection in the grid at once. With a sidebar menu open, Ctrl+B closes it; with
      a rename field open, the name typed is stored, as when clicking away.
- [ ] Sidebar hidden: right-click a folder's header in the grid and choose "Rename in
      photon…". The sidebar comes back with that folder's field open and focused; Escape
      returns the keys to the grid.
- [ ] Ctrl+B in the search box hides the sidebar and leaves the caret in the box. Under the
      viewer, Settings or the shortcut sheet it does nothing.
- [ ] Right-click inside a selection: the menu reads `Star 4 photos`, and Reveal is absent.
      Right-click a photo outside it: the selection collapses to that one first.
- [ ] Star a selection spanning two folders, then check both `.picasa.ini` files: each holds a
      `star=yes` under every selected photo's header, and every other line it had is untouched.
- [ ] Select several, open one with Enter and close it again: the selection is still there.
      Arrow to another photo inside the viewer and close: only that photo is selected.
- [ ] In the library view, click a photo and press Ctrl+A (Cmd+A on macOS): its folder is
      selected and nothing above or below that folder's header is. In Starred, an album or a
      set of search results, Ctrl+A takes the whole view. Escape clears the selection — with
      the context menu open, the first Escape only closes the menu.
- [ ] Click the sidebar, the status bar or a folder name and press Ctrl+A: **nothing**
      highlights. No blue wash over the chrome, no selected folder names. Then click into the
      search box, type a word and press Ctrl+A: the query is selected, as in any text field.
- [ ] Scroll the grid past the middle of the library and make the tiles **smaller** in the top
      bar (Large → Small is the strongest case): the photo that was at the top of the screen is
      still at the top afterwards — not a different year, and not the end of the library. Then
      make them bigger again and check the same. Try both with a folder header the first thing
      visible: the same header is still at the top.
- [ ] **Tiles fill the row.** At Small, Medium and Large, and at a few window widths: the last
      tile of every full row ends a gutter's width from the timeline (or the window's edge in a
      view without one), with no empty strip beside it. Large in a narrow window (three columns
      or fewer) may keep a strip: its tiles stop growing at 288 px. Thumbnails look as sharp as
      before at Small and Medium; at Large on a 1x screen they may be very slightly softer.
- [ ] Scroll deep into a large library, then drag the sidebar's edge slowly out and back, and
      resize the window the same way: the photos resize smoothly under the pointer with no
      blank flash, the row at the top of the grid stays the same row at the same part of it
      (also when the column count changes), and letting go where you started leaves the grid
      exactly where it was. Do it far down a large library (tens of thousands of photos in):
      no frame shows blank tiles or grey placeholders, and the sidebar's marked folder does
      not flicker. Do the same in a library of 150,000 photos or more.
- [ ] A view about one screen tall with photos from two or more years (a small album, a
      search): resize the window's height slowly through the point where the grid just fits.
      The year strip appears or goes once and stays; the photos never flicker between two
      sizes. On Windows (scrollbars that take room): the scrollbar's track is there whether or
      not the grid scrolls, the last photo of a row never runs under it, and no horizontal
      scrollbar appears when the size is changed from Small to Large in a view of a dozen
      photos.
- [ ] **The header stays at the top.** Scroll into a folder of several screens: its header
      (name, count and month, path) stays over the top of the grid with a hairline under it,
      and the photos pass beneath. Scroll on: the next folder's header pushes it out, and the
      two never overlap. At the very top of a folder there is one header, not two. Group by
      month: the month's header stays the same way. Recent, No grouping and a sort by name
      have no header and pin none. Past the layout cap (a very large library) it still names
      the folder on screen.
- [ ] With a header pinned, select a photo a few rows down and hold ArrowUp: each newly
      selected row comes to rest just under the pinned header, never under it; at a folder's
      first row its own header is what shows. Home lands on the first header. Group by
      month and click a folder in the sidebar: the folder's first photo is just under the
      month's header, not behind it.
- [ ] **The sidebar marks where the grid is.** In All photos by folder, scroll the grid: the
      folder at the top has a small accent bar beside its name in the sidebar, while All
      photos keeps its filled highlight. With a long folder list, scroll the grid through
      folders the sidebar has scrolled past (the wheel over the grid, or the timeline): the
      list moves to keep the marked row in view. Rest the pointer over the sidebar and scroll
      the grid with the keyboard (End, Home): the list does not move under the pointer. Group
      by month, or open the People page: no folder is marked.
- [ ] Right-click a folder's header in the grid, the real one and the pinned one: the menu
      the folder's sidebar row has (Rescan, Reveal in file manager, Rename in photon…, Hide
      folder; Use folder name on a renamed one). Escape closes it and the arrow keys move the
      grid's selection. Rename in photon… puts the caret in that folder's row in the sidebar,
      scrolled into view, with the name selected. A month's header has no menu. A drag begun
      on the pinned header draws no rubber band.
- [ ] **The sidebar is as you left it.** Drag the sidebar's edge wider, fold Albums and unfold
      Tags, quit and relaunch: the sidebar opens at that width, with no jump from the default
      width as the window appears, and the groups are as you left them. Resize with the arrow
      keys on the edge instead: remembered too. Make the window narrow enough to squeeze the
      sidebar, quit, relaunch in a wide window: it is back at the width you dragged it to, not
      the squeezed one. Clicking the People row (which opens its list) is remembered as open.
- [ ] Right-click a folder, an album and a saved search in the sidebar, choose Rename, and
      press Escape: the row has the focus (Tab moves on from it, Enter opens it). Rename again
      and press Enter on a changed name: the same. Start "New album…" and press Escape: the
      "New album…" row has the focus. Give an album another album's name and press Enter: the
      error shows and the caret is back in the field. Click elsewhere instead of pressing a
      key: the focus stays where you clicked. Rename from a folder's header in the grid
      instead, and press Escape or Enter: the arrow keys move the grid's selection at once.
- [ ] Rename an album and hold Enter down for a second: the album is renamed and its row has
      the focus, but the grid does not switch to that album. Rename a folder from its header
      in the grid, press Enter, and at once choose Rename on another folder's header (easiest
      in a large library, where the first write takes a moment): the caret is in the second
      field, and a letter typed goes into it, not to the photos.
- [ ] **Larger faces.** Open the People page on a library with faces found: each face is drawn
      at about 72 px, sharp (not enlarged from a smaller crop, also on a HiDPI screen), twelve
      to a strip in one row at the default window size, and people can be told apart without
      opening the photo. Upgrading from the previous release shows the new crops at once, not
      the old ones enlarged. Selecting, confirming and "Show more" work as before.
- [ ] In the viewer's info panel on a photo with no face: with Find faces off it reads "No
      faces named in Picasa."; with it on, "No faces found."; and while the status bar shows
      a face pass running, "No faces found yet."
- [ ] Change the size in Recent (no headers) and in a Starred or search view too: your place is
      kept there as well. Try it scrolled to the very end of the library: it lands at the end,
      not past it.
- [ ] Change the size from Settings → Appearance instead of the top bar: the top bar's control
      moves to match, and changing it back in the top bar moves Settings' control too.
- [ ] Tab to the size control, in the top bar and in Settings → Appearance: each size button is
      its own Tab stop, pressing it shows a focus ring, and Enter or Space activates it.
- [ ] Open the viewer and press Escape; the arrow keys must still move the grid. Then open
      Settings and close it, and check the same. (The focus-ring rule was scoped in this work,
      so it is worth re-checking that Settings, the context menus and the viewer show no ring
      around their own outer surface, and that a selected tile still shows only its blue inset
      ring, never an outline-style focus ring, at every size.)
- [ ] At Small, drag a rubber band across two rows and check it selects what it covers,
      including edge autoscroll. Repeat at Large. Arrow-key and Home/End navigation keep the
      selection on screen at both sizes too.
- [ ] Quit with a non-default size chosen and relaunch: the grid opens at the remembered
      folder, at the size you left it, with no visible jump to the top first.
- [ ] In the viewer, Ctrl+C (⌘C on macOS) on a turned and cropped photo, then paste into a
      chat app or document: the pasted picture is turned and cropped, and says "Photo copied".
      Repeat from the grid (one photo selected, Ctrl+C and the menu's Copy photo); with two
      selected, the menu has no Copy photo. Triple-click a folder header, click a photo, press
      Ctrl+C: the photo is copied, not the header text. Hold Ctrl+C down: one "Photo copied".
- [ ] Select a caption's text in the info panel and press Ctrl+C: the text is copied, not the
      photo.
- [ ] Scroll the full library to some folder, open Starred, then click All photos: the grid is
      back at that folder, and All photos is highlighted. From a search, the search box empties.
- [ ] Every view in the sidebar's top block is highlighted while it is the one showing: All
      photos at launch, then Starred, Recent, On this day, Videos, Duplicates and Hidden in turn.
- [ ] A folder's header in the grid reads its name, then "23 photos · July 2026" - the count
      of its photos in this view and the month of its oldest - then its path. The month's
      year is the year the sidebar lists the folder under. In a search the count is the photos
      that matched. A long folder name ellipsises before the count is squeezed.
- [ ] Put an iPhone `.MOV`, an Android `.mp4` and a `.webm` in a watched folder: each gets a tile
      with a play badge and its length, sorted among the photos taken beside it (not hours away).
      The preview frame is not black.
- [ ] Open each: it plays at once with sound; the seek bar works, including a jump to the last
      tenth of a long 4K video; Space pauses and resumes; ←/→ go to the neighbours and the video
      stops; R and C do nothing; the zoom slider is gone. The info panel shows the length.
- [ ] A slideshow started in a folder of photos and videos shows only the photos; started on a
      video it begins at the next photo; in a folder of only videos it does not start and says
      why.
- [ ] Linux, without GStreamer's good plugins (remove them, or run on a fresh Arch): photon
      starts, video tiles show the play icon, opening one says the plugins are missing, and the
      window never goes blank.
- [ ] The AppImage, on a machine with GStreamer's good and libav plugins installed, plays a
      video; on one without them it shows the can't-play message and never goes blank.
- [ ] macOS and Windows: a video plays, with its sound, and no firewall prompt appears when
      photon starts. **Blocking for the release.**
- [ ] Windows without the HEVC extension: an iPhone video shows the play icon and a message, not
      a broken tile.
- [ ] A `.webm` on each OS: on Linux and on Windows (with the Web Media Extensions) it has a
      poster and plays; on a Mac it is listed with no preview, and opening it says it cannot
      be played - nothing hangs, nothing crashes.
- [ ] A video's poster frame actually appears, on each OS (each makes it with its own
      framework).
- [ ] photon's video controls sit above the viewer's bar and look the same on every OS. After
      clicking any of them (play, mute, the volume slider, loop), the arrows, Home/End and
      Escape still navigate the viewer and Space toggles playback once, not twice. Clicking the
      picture plays and pauses.
- [ ] Drag along the position bar: the picture follows the pointer, and letting go resumes
      playback if it was playing. Press Escape mid-drag: the video jumps back to where the drag
      began. Shift+←/→ moves 5 seconds.
- [ ] Loop (the button or L): the video starts over at its end instead of stopping. Open another
      video: loop, mute (M) and the volume are still as you left them; restart photon and they
      are back to loop off, sound on.
- [ ] The picture is never covered by the controls or the bar, on a landscape and a portrait
      video.
- [ ] The mouse wheel over a playing video still moves to the next and previous item.
- [ ] The sidebar has a **Videos** row with the right count once the library has a video, and
      none in a library of photos alone. It shows every video under its folder, sorted by each
      folder's oldest video; hiding a video takes it out of the row's count and the view.
- [ ] In the grid, right-clicking a video offers no "Copy photo", and Ctrl+C on a selected video
      does nothing.
- [ ] Pause a long video, open three more, then play one: playback starts at once.
- [ ] Quit photon while poster frames are still being drawn, and relaunch: the frames carry on
      being drawn, and no video shows "photon's window stopped while opening this video".
- [ ] Tile badge placement: the play badge is top-left, because the star and the copies mark own
      the bottom corners. Check that it stays legible on light and dark photos.
- [ ] Sort (the menu beside the photo sizes): Name, Size and Date modified each show one grid
      with no folder headers and no year strip, and the sidebar lists folders without year
      headings, by name, by total size or by newest change. Clicking a folder there scrolls to
      its first photo. The reverse button turns both over; Date taken reversed keeps the folder
      headers, oldest folder first. The menu, open and closed, looks the same on
      every OS and in both themes: photon draws it, like the right-click menu.
- [ ] photon's dropdowns (the sort menu, the crop tool's ratio menu, which opens upwards):
      click opens and chooses; a click elsewhere closes. From the keyboard: Tab to it, arrows
      or Enter open it, arrows move, typing a letter jumps, Enter or Space chooses, Escape
      closes without choosing. In the crop tool, Enter or Escape used on the open ratio list
      neither applies nor cancels the crop, and with the list closed they still do. A screen
      reader announces the option being moved to.
- [ ] In All sorted by Size, select a photo and press Ctrl+A: only that photo's folder is
      selected, wherever its photos sit in the list.
- [ ] Choose a sort, quit and relaunch: photon opens in the same sort. Back on Date taken, the
      grid opens at the folder last browsed, as before.
- [ ] Changing the sort with text in the search box keeps the search, now in the new order.
- [ ] Group by (the menu between the sort and the photo sizes), sorted by Date taken: **By month**
      shows one timeline across folders, newest photo first, with a header at each month
      ("October 2026", then its count, "312 photos") and no path; **By day** and **By year** show the same photos
      in the same order with headers at each day ("Sunday, 4 October 2026" in the system's
      format) and each year; **No grouping** shows them with no headers and no year strip;
      **By folder** is the grid as it was. The year strip works under day, month and year.
      The reverse button turns each over, oldest first.
- [ ] A photo taken late on the last evening of a month is under that month's header, and a
      search for that month (`2026-09`) finds those photos too (it may also find a file or
      folder with that text in its name).
- [ ] Sort by Name, Size or Date modified: the Group menu is dimmed, does not open, and says
      why on hover; the grid is flat as before. Back on Date taken, the grouping chosen before
      is there again. Change the sort and the grouping quickly one after the other: both land.
- [ ] Grouped by month, open Starred, an album, a search and Recent: each is laid out by month.
      Grouped by folder, Recent has no headers, as before.
- [ ] Grouped by month in All, select a photo and press Ctrl+A: that month is selected. With
      No grouping, Ctrl+A selects that photo's folder, wherever its photos sit.
- [ ] Grouped by month, click a folder in the sidebar: the grid scrolls to a photo of that
      folder. Open a photo: the caption counts within the month ("3 / 312").
- [ ] Choose a grouping, quit and relaunch: photon opens grouped the same way, at the top.
      Back on By folder, quit and relaunch: the grid opens at the folder last browsed.
- [ ] Changing the grouping scrolls the grid to the top and clears the selection.
- [ ] Drag a folder from the file manager over photon's window: a card says "Drop folders to add them to photon"; drag out again and it goes. Drop it: a toast says "Watching “name”", the folder appears in the sidebar and under Settings → Folders, and its scan starts. Drop two folders at once: "Watching 2 folders". Drop a single photo: one toast says it is a file, not a folder, and nothing is added. Drop a folder that is already watched, or one inside a watched folder: no duplicate appears (the second says it overlaps). Do this once with the viewer open and once with Settings open. Check on each OS: the drag is the system's, and each reports it its own way (on Wayland no drop arrives, and the window offers none).

## Face detection

- [ ] Settings → People: the switch is off on a library that never had it on.
- [ ] Switch it on: the status bar shows "Finding faces: N of M" at once, before the first photos are done, and N rises; the same line is under the switch in Settings.
- [ ] Quit mid-pass and relaunch: it carries on from where it was, not from zero. Do it once with the photos' drive unplugged: it still carries on.
- [ ] Open a group photo with the info panel shown: every face has an outline; Picasa's named faces keep their name plates and are not outlined twice. The People list ends with "N faces not named".
- [ ] Open a head shot or a selfie, where one face fills most of the frame: it is outlined, and the outline is around the whole face.
- [ ] Search `-has:tag`: only photos with no keyword. `has:caption` shows the captioned ones. `is:duplicate` shows what the Duplicates row shows. `is:portrait` shows upright photos only, including one you turned in photon. `size:>10mb`, `iso:>=1600`, `aperture:<2` and `mp:<2` each show photos whose info panel agrees; typing `size:>10` before the `mb` does not flash the whole library.
- [ ] `has:face` finds photos with people; `faces:2` and `faces:3+` find the right ones; `-has:face` finds landscapes.
- [ ] Turn or crop a photo with detected faces: after its thumbnail is remade, the outlines are on the faces again.
- [ ] A detection landing on the photo open in the viewer (open one the pass has not reached, zoom in, wait): the photo does not blank and the zoom stays.
- [ ] A photo stored sideways with no orientation tag (a scan, or a file whose EXIF was stripped): its faces are mostly not found. Turn it upright in photon: once its thumbnail is remade it is looked at again and the faces are outlined.
- [ ] Switch it off mid-pass: the progress line clears and stays cleared, the outlines of detected faces are gone, Picasa's remain.
- [ ] Toggle the switch on and off quickly several times, ending on off: no progress line comes back, and after a relaunch the switch is still off.
- [ ] A Picasa library with unnamed faces, detection off: those faces are outlined without a name.
- [ ] The app stays usable (scrolling, opening photos) while a pass runs on a large library.
- [ ] Unplug a drive whose photos already have thumbnails, with the pass unfinished: the pass carries on through them.
- [ ] Windows and macOS: the same switch-on, on a real library.

## People

On a real library, with "Find faces in my photos" on. The first block is the recognition pass
itself; the second is the People page.

- [ ] A library a 0.47.0 photon already detected, opened with the switch on: the status bar shows "Recognising people: N of M faces" at once, without "Finding faces" first going over every photo again, and N rises; the same line is under the switch in Settings. It clears when the pass ends.
- [ ] On a library detected from scratch: "Finding faces" runs first, then the line changes to "Recognising people", in faces rather than photos.
- [ ] Quit while recognising and relaunch: it carries on from where it was, not from zero.
- [ ] While it runs and after it: the sidebar's People list still shows Picasa's people with their counts, clicking one still shows their photos, and `person:` with a Picasa name still finds them.
- [ ] The viewer's info panel on a photo with Picasa faces: the name plates are still there, each face drawn once, and photon's own detections are still outlined without a name.
- [ ] The app stays usable (scrolling, opening photos, starring) while a large library is being recognised.
- [ ] Open the library with photon 0.47.0 afterwards: it refuses it as made by a newer photon.
- [ ] Switch on, wait for "Recognising people", then click People in the sidebar: the page opens over the grid, with Unnamed groups largest first, each face a crop of the face.
- [ ] The sidebar's People row says "N to name"; naming a group lowers N, and the count goes back to the number of people when none is left.
- [ ] Name a group: type a name, Enter. The group moves to People and the sidebar's list gains the person.
- [ ] Type a name that already exists in another case ("anna" for "Anna"): the hint by the field says "Add to Anna · Enter" (it is not a button), and Enter merges the group in.
- [ ] Select a face and choose "Not this person": it leaves the group and is placed again, never into that group.
- [ ] "Ignore" on a group moves it under Ignored; "Stop ignoring" brings it back to Unnamed.
- [ ] Suggestions: faces photon thinks are someone you named, dashed. "Confirm all" confirms the faces on screen and its label says how many when that is fewer than the person's suggestions.
- [ ] A large group: "Show more (N left)" loads up to 200 more at a time; after three clicks, select a face and act on it, and the strip stays open with every face it had.
- [ ] With "Recognising people" running for over a minute, type in a group's name box and act on faces: the field keeps focus and the rows do not move (new groups appear at the end of Unnamed).
- [ ] A library with more than 200 unnamed groups: Unnamed lists 200, its heading counts them all, and a line below says "Showing the 200 largest groups. Name or ignore some to see the rest."
- [ ] While the People page is up, Sort and Size are hidden and the search box and the gear stay where they were; they come back with the grid.
- [ ] On a library with no previews yet, open the People page with Find faces off, switch it on in Settings and close Settings: the page no longer says detection is off.
- [ ] Double-click a face: the viewer opens over the page; closing it returns to the page with its state; the arrows browse the grid's view (All photos when the view lacked the photo).
- [ ] Rename a person to a name another person has: the two merge. "Merge into…" and Delete (the group returns to Unnamed) ask first with the native dialog.
- [ ] Opening a person from the sidebar's list, and `person:` in search, show only confirmed faces.
- [ ] Leaving the page by any sidebar row, a folder, or typing in the search box returns to the grid at the place it was left.
- [ ] A face whose photo is hidden is nowhere on the page, and not in the count.
- [ ] Switch detection off with named people: the question names the count; Cancel keeps everything and the switch stays on; OK deletes the detections and people, and the People page says detection is off.
- [ ] Switch it off while recognising: the progress line clears and stays cleared; Picasa's people stay in the sidebar and the viewer.

## People from the grid and the viewer

On a real library with "Find faces in my photos" on, recognition finished, and at least one
named person (Anna below) and a Picasa contact linked to her by name.

- [ ] Grid, one photo with one unnamed face: right-click, "Add photo to a person…", choose Anna. The toast says "Added 1 photo to Anna."; the photo is in Anna's view.
- [ ] Grid, a selection mixing a photo with several unnamed faces, one that is already Anna's, and one with no face: the toast lists the several-face photos by file name ("open them to choose the face"), says one is already Anna's and one has no unnamed face, and adds only the one-face photos.
- [ ] Type a new name in the dialog: the hint says "New person “Ben”"; Enter makes Ben, and he appears in the sidebar's People list.
- [ ] In Anna's view, select photos and "Remove N photos from “Anna”": they leave the view and the toast says so. A photo where Picasa names Anna stays, and the toast says "Picasa names Anna on it".
- [ ] In a Picasa contact's own view (`c:`, no person linked), the tile menu has no Remove item.
- [ ] Viewer, right-click an unnamed face (info panel open or closed): "Name this face…" opens "Who is this?"; naming it puts the plate on the face without the photo blinking or the zoom resetting.
- [ ] Viewer, right-click Anna's plate: "Not Anna" takes her off; the toast says "Removed 1 photo from Anna." In Anna's view the viewer stays on the photo, and the arrows carry on from where it was.
- [ ] Viewer, "Not Anna" on a photo where Picasa also names Anna (a contact linked to her, another face): the toast says "1 stays with Anna: Picasa names Anna on it." and the photo stays in her view.
- [ ] Viewer, right-click away from any face on a photo with Anna and Ben: the menu offers "Not Anna" and "Not Ben" above Locate. A face only Picasa knows (no detection beneath) offers nothing, and a person only Picasa names on the photo is not offered.
- [ ] Viewer, zoomed in and panned: right-click a face: the menu is for that face, not one beside it.
- [ ] With the info panel open, click an unnamed outline: the dialog opens for that face. Zoomed in, clicking an outline does not start a pan. Tab reaches the outlines and their focus ring shows.
- [ ] With the dialog open over the viewer, type "h", "r", "s" and the arrows in the field: nothing happens behind it. Click the dialog's title (off the field) and press "h", then Escape: the photo is not hidden, and Escape closes only the dialog, not the viewer. Tab never reaches the viewer's controls.
- [ ] Closing the dialog over the viewer leaves the viewer's keys working at once (arrows, Escape).
- [ ] During a slideshow, right-click an unnamed face and "Name this face…": the show does not move on while the dialog is open, and after it closes the photo stays a whole interval before the next.
- [ ] Hide every photo of a named person (Ben), then open the dialog and type "ben": the list offers Ben and the hint says "Add to Ben", not "New person".
- [ ] Switch "Find faces in my photos" off in Settings: the grid's tile menu no longer offers "Add … to a person…"; switch it on again and it does, without restarting.
- [ ] Click Anna's name in the info panel's People list: the viewer closes and Anna's view opens, the grid focused (the arrow keys move the selection). A name on a photo twice (Picasa and photon) is listed once.

## Renaming and moving photos

- [ ] Put a photo in an album, turn it, add a keyword. With photon running, rename the file in the file manager: within a few seconds the grid shows the new name, and the photo is still in the album, still turned, still tagged. Its thumbnail does not flash to a placeholder.
- [ ] Quit photon, rename a folder that has a photon name, a hidden photo and a named face in it, start photon: the folder keeps its name, the photo is still hidden, the person's view still lists their photo.
- [ ] Move a photo from one watched folder to another: it keeps its album. If the two folders are on different drives, a move is a copy then a delete: a single photo is normally still followed, but a long move of a whole folder between drives while photon is running may be followed only in part, the rest arriving as new photos with no album. Moving within one drive is followed.
- [ ] Copy a photo (keep the original): the copy is a new photo with no album; the original keeps its own.
- [ ] Unplug a drive photon watches, copy some of its photos from a backup into another watched folder: the copies appear as new photos; plug the drive back in and its photos still have their albums.
- [ ] Move a photo out of every watched folder, let photon scan twice, then move it back: it is a new photo with no album (this is not followed).
- [ ] Hide a photo in Picasa (or add `hidden=yes` under its `[name]` in the folder's `.picasa.ini`) and let photon scan: it is in Hidden. Rename the file in the file manager: it is still in Hidden, under its new name, and not back in the grid. Unhide another photo Picasa hid in photon (its `hidden=yes` line stays), then rename its folder: that one is still visible.
- [ ] On Windows with a drive's root watched (or on a NAS share with its recycle bin switched on), put a photo in an album and delete it in Explorer: within a few seconds it leaves the grid and the album, and it does not turn up again in a folder named `$RECYCLE.BIN`, `#recycle` or `@Recycle`.
- [ ] Star a photo, then rename the file in the file manager: the star is gone (it is kept in `.picasa.ini` under the old name). Star another photo and rename its *folder* instead: the star stays.

## The window, sub-project by sub-project

What came with the egui window as it was built (spec `2026-10-09-photon-native-ui-design.md`
and the specs after it). Where an item says "from elsewhere", a second photon on the same
library, a file changed in the file manager, or Picasa will do.

- [ ] Start `photon`: the top bar, the sidebar with All photos marked, the grid and the status bar's photo count are there, in the theme photon is set to. The gear at the right of the top bar opens Settings.
- [ ] Click Starred, Recent, On this day and All photos: each row is marked at the click, the grid follows, and each view starts at its top. With no starred photo, Starred says "No starred photos. Star one in the viewer, or in Picasa." in the middle, in the dimmed colour, and the status bar says "0 photos".
- [ ] Scroll far down All photos, click Starred and at once All photos: the starred photos, if they show for a moment, show from their top and under Starred's row, never where All photos was scrolled to.
- [ ] Videos, Duplicates and Hidden are in the sidebar only while the library has some, each with its count; hide a photo from elsewhere while photon runs and the Hidden row appears with a 1.
- [ ] Drag the edge between the sidebar and the grid: the sidebar follows the pointer, stops at 160 points and at half the window, and is where the button was let go. The edge is lit while the pointer is on it and while it is held, and not afterwards. Press the left and right arrows after letting go: the edge moves by 16 points a press.
- [ ] Press Tab until the edge is lit: the arrows move it, and it stays lit while it has the focus.
- [ ] Ctrl+B (⌘B on a Mac) and the button at the left of the top bar hide the sidebar and bring it back; the grid takes its room. Held down, the key does not flap it. Ctrl+Shift+B does nothing.
- [ ] Quit and start again: the sidebar is as wide as it was left, and hidden if it was hidden.
- [ ] Rest the pointer on a sidebar row: its hint shows. Leave it there and watch the processor: photon goes quiet, it does not go on drawing.
- [ ] Make the window as small as the desktop allows: nothing overlaps, and nothing crashes.
- [ ] Turn the mouse wheel over the grid, one notch at a time: on Windows a notch moves about a hundred pixels, on Linux about forty. On a Mac, with a mouse and with a trackpad: say how it feels.
- [ ] The sidebar lists Albums and Searches unfolded, People and Tags folded, and under them the folders that hold photos, under the years of their oldest photos, newest year first. An album of Picasa's has its small mark after its name.
- [ ] Click a heading: Albums, Searches and Tags fold and unfold anywhere along the row, People at its chevron only (its label does nothing yet). Quit and start again: each is as it was left.
- [ ] Unfold People in a library with nobody named, and Tags in one with no keywords: each says why it is empty, in small dimmed words wrapped to the sidebar, and the rows under it start where the words end. Drag the sidebar narrower and wider: the words wrap again and nothing overlaps.
- [ ] Click an album, a saved search, a person and a tag: the row is filled at the click and the grid follows. An album with no photos says "“name” is empty. Right-click a photo to add it." (the right-click does nothing yet).
- [ ] In a library with more folders than fit, turn the wheel over the sidebar: the list moves and the grid does not; over the grid, the grid moves and the list does not. A thin thumb at the sidebar's right edge shows where the list is and can be dragged.
- [ ] Click a folder far down the list: its header is at the top of the grid and a bar marks its row. Scroll the grid through several folders with the pointer over the grid: the bar goes from row to row, and the list moves to keep it in sight. Do the same with the pointer resting over the sidebar: the bar moves, the list stays put.
- [ ] In Starred, click a folder: the grid shows All photos at that folder, not the top of All photos and not a place in Starred. In Hidden, click a folder: the view stays Hidden.
- [ ] Scroll All photos into the middle of a folder, click Starred, then All photos: the grid is back at that folder. Click All photos again while in it: nothing moves.
- [ ] Quit with All photos scrolled to some folder and start again: the grid opens at that folder, with its row marked and in sight in the list.
- [ ] Hide the sidebar, scroll the grid through several folders, show the sidebar: the list is where it was left, then follows the grid at the next folder.
- [ ] Type in the search box: the grid follows a moment after the typing stops, the status bar counts what was found, and a search that finds nothing says "No photos match “…”". The text is in the middle of the field, and the field has a ring while the keys are in it.
- [ ] Ctrl+F (⌘F on a Mac) and `/` put the caret in the box with its text selected. Hold `/` down: no slash is typed. With the caret in the box, `/` types a slash. Home, End and the arrows move the caret and not the grid.
- [ ] Enter leaves the box and the grid has the keys again. Escape in a box with text clears it and goes back to All photos, with the caret still in the box; Escape in an empty box in Starred leaves the box and stays in Starred.
- [ ] Type half a word and click Starred at once: Starred is shown, the box is empty, and no search arrives a moment later. The same with a folder.
- [ ] Click the `?` in the box: the panel opens under it in two columns, and does not jump about as it opens. Click a term: it is added to what is typed, the panel closes, the caret is after it. A term after an unclosed `"` closes the quote first. Escape and a click elsewhere close the panel; a click in the box does not.
- [ ] Make the window short: the panel scrolls instead of running off the window. Make it tall again: the panel is tall again.
- [ ] With the caret in the search box and a search shown, drag the grid's scrollbar: the grid follows. Click the magnifier at the field's left: the caret is in the box.
- [ ] On a keyboard where `/` is typed with Shift (German, Nordic, Spanish, Italian): press it to get to the box, then type `f/1.8`: the slash is typed. Leave the box with Enter and press `/` again: the caret is back in the box.
- [ ] Press Enter with the help panel open: the panel closes with the box.
- [ ] Press the bookmark twice quickly: the search is under Searches once.
- [ ] With a search typed, click the bookmark: it fills, the search is under Searches in the sidebar, and the bookmark takes no further press. Click that row from another view: the box holds its text.
- [ ] Type a name in Hebrew or Arabic mixed with Latin letters: the photos are found; the box shows the text in typing order, not reordered (known: egui's field has no bidirectional text).
- [ ] Type with an input method (Japanese, Chinese, a dead key for an accent): the composition is not searched for until it is committed, and Enter or Escape that ends a composition is not taken as the box's.
- [ ] At the right of the top bar, left of the gear: "Date taken" with a chevron, an arrows button, "By folder" with a chevron, and Small / Medium / Large with the size in force filled. At the window's narrowest they keep their width and the search box has what is left.
- [ ] Click "Date taken": the list opens under it with a check before the sort in force. Choose Name: the grid is shown from its top by file name, with no headers, and the sidebar's folders are in name order under no year. Quit and start again: the sort is as it was left.
- [ ] Click the arrows button: the order turns over and the button is filled; again, and it is as before. Click it three times as fast as you can: the order is the one three presses make, not the first press's.
- [ ] Choose By month, then By day, By year and No grouping: headers for each month, day, year, and none. Choose Name as the sort: the grouping is dimmed, still says what it held, takes no press, and resting the pointer on it says "Grouping applies when sorted by date taken". Back to Date taken: the grouping is the one it held.
- [ ] With a list open, press the arrows, Home, End, Page Up and Page Down: the list moves and the photos under it do not. Type the first letter of an option: the list goes to it. Enter takes the option, Escape closes without one, Tab takes it and the focus is on the next control.
- [ ] With a list open, press anywhere else: it closes at the press. Open it and drag the grid's scrollbar: the list closes as the drag begins, not when it ends. Open it and press Ctrl+F: it closes.
- [ ] Rest the pointer where the third row of a list will be, open the list with the keyboard and press the down arrow: the list moves on from the option held, not from the row under the pointer. Move the pointer: the row under it is the one lit.
- [ ] Click Small, Medium and Large deep in a library: the tiles change at the click and the grid stays on the photos it was on. Quit and start again: the size is as it was left.
- [ ] In a library of several years, by date, with more than a screen of photos: the year strip stands at the grid's right edge, right of the scrollbar, with a year printed where each begins and a line where the grid is. Scroll: the line moves. In a library of one year, or sorted by name, there is no strip and the tiles have its room.
- [ ] Press a year on the strip: the grid is at that year's first header. Drag down the strip and off it to the left: the grid follows the pointer, and the year under it is named beside the strip for as long as the button is down. The right button on the strip moves nothing.
- [ ] Resize the window slowly through the height at which the photos just fit: the strip does not flicker in and out, and the grid does not jump.
- [ ] Add a folder of an older year to a one-year library while photon is deep in the grid (or remove the only one): the strip comes (or goes) and the grid is still on the photos it was on. (A folder of a newer year sorts first and moves the grid down by its rows, as any folder added above does.)
- [ ] Hold the strip and drag off the right edge of the window and back, on each system: say whether the grid still follows when the pointer is back (it depends on whether the window is told the pointer left while a button is down).
- [ ] On Windows: one notch of the wheel moves the grid, the sidebar's list, the People page and Settings about a hundred pixels. In Settings → Bluetooth & devices → Mouse set "Lines to scroll at a time" to 10, click back into photon: a notch now moves about three times as far, in both again. Set "Roll the mouse wheel to scroll" to "One screen at a time": a notch turns a page of the grid, the last row read still in sight. Put the setting back.
- [ ] Choose a sort with the mouse, scroll with the wheel, press End: the grid goes to its end and no list opens. Tab to the sort, open it with Enter, choose with Enter, press End: the list opens, since the keyboard is still there.
- [ ] With a list open press the left and right arrows: nothing happens and the list stays open. Type a letter: the list goes to that option and nothing else in the window answers the letter.
- [ ] Start `photon` for the first time on a machine with photos in its Pictures folder: from the first thing the window says, it says "No photos yet" and "Looking for photos…" - never "Choose a folder…", never that it has found none - until the photos are there. Meanwhile the status bar's left says "Scanning Pictures… N files" - never "of ~M" - with a bar whose lit part steps one place to the right each time the count changes, round again from the left, and stands still between; and the sidebar never says "No folders yet."
- [ ] Add photos to a watched folder while photon runs, enough for the scan to take a moment: the line says "N of ~M files (P%)" with a bar that fills, and ", K new or changed" once there are some. The line goes when the scan ends.
- [ ] Start it on a library that watches nothing, with no Pictures folder: "No photos yet", "Choose a folder and photon shows the photos in it…", and one button, "Add folder…", which opens the system's folder picker. The sidebar says "No folders yet." under its lists, set off from them and not as the last group's note, over "Add a folder in Settings…", which opens Settings at its folders. The window then goes quiet: the processor is not kept busy.
- [ ] Start it with the only watched drive unplugged and nothing indexed from it: after "Looking for photos…" for a moment, "photon cannot reach <the folder> right now. Add the folder your photos are in…", with "Add folder…" (the system's picker) and "Watched folders…" (Settings at its folders).
- [ ] With photon showing a library, hide every photo in Picasa (or every folder from elsewhere) and let the folder be rescanned: the grid empties and says "Every photo is hidden" - not, for a moment first, that photon has found no photos.
- [ ] Start it with a watched drive that was unplugged last time plugged in again, and with one that was there last time unplugged, each in an otherwise empty library: after "Looking for photos…" it says what is true of the drive now, and not the opposite first.
- [ ] Start a long first scan with the window minimised, and restore it a few seconds in: the line says "N files", not "N of ~500 files".
- [ ] Hide every folder, quit, then start photon: "Every photo is hidden", and nothing else first. "Show hidden photos" goes to Hidden, where they are.
- [ ] In a library with photos, click Starred with none starred: the one line of an empty view, not the panel. All photos and Recent of a library with photos: neither.
- [ ] With "Find faces in my photos" on and a library not yet gone through, start photon: "Finding faces: N of M" with its bar, then "Recognising people: N of M faces", then nothing.
- [ ] Watch a folder the system will not let photon watch live (on Linux, more folders than inotify has watches): "Live updates limited — photon will re-check these folders periodically." at the status bar's left, for as long as the folder is watched.
- [ ] Make the window narrow while two folders are being scanned: the lines that do not fit are cut short or left out, each bar stays with its words, and nothing is drawn over the photo count.

- [ ] Click a photo: it has a ring, inside its tile, and no other photo has. Click another: the ring moves. Click the room between two photos, a folder's header, the header pinned at the top of the grid: nothing changes.
- [ ] Ctrl+click (Cmd on a Mac) a few photos, some of them twice: each is added or taken out, and the status bar says "N selected" before the photo count from two photos on, and nothing for one.
- [ ] Click a photo, Shift+click one a few rows down: every photo between is ringed. Shift+click one above the first: the range is measured from the photo clicked first, not grown.
- [ ] With a photo selected, the arrows move the ring one photo or one row, across a folder's header into the next folder in the same column; Home and End go to the first and the last photo; Page Up and Page Down a screenful. The grid follows the ring, and a row brought in at the top stands below the pinned header, not under it. Hold an arrow down: the ring runs and the grid keeps up.
- [ ] The same keys with Shift held select from the photo first clicked to where the key leads, and back again.
- [ ] With nothing selected (Escape), Page Down and Page Up scroll the grid a screenful and select nothing; an arrow selects from the top of the library.
- [ ] Ctrl+A in All photos selects the folder the ring is in (under "By month", its month; sorted by name, the folder's photos wherever they are); in Starred, an album or a search it selects every photo shown. Escape clears it.
- [ ] Select a photo, press Ctrl+F and then Escape in the empty search box: the box is left and the photo is still selected. Escape again clears the selection. With the list of what the box understands open (the `?`), the first Escape closes the list and nothing else.
- [ ] Select a few photos and click Starred, type a search, or change the sort: nothing is selected in the new grid.
- [ ] Select three photos, then hide the middle one from elsewhere (or delete its file and let the folder be scanned): the other two keep their rings and the status bar says "2 selected". Select one photo and take it away the same way: the photo after it is ringed. Do that again after scrolling the ring far out of sight: the grid stays where it is.
- [ ] Leave a selection standing and watch the processor: photon goes quiet.
- [ ] With a few photos selected: drag the sidebar's edge and press the left and right arrows - the edge moves and the selection does not; open the sort's list and press the left and right arrows, Ctrl+A, then Escape twice - the list closes at the first, and the selection is as it was after both; press Tab until a button is lit and then the arrows - the light moves and the selection does not. Click a photo: the arrows are the photos' again.
- [ ] Click a photo and Shift+click another, letting go of Shift and the mouse button together, a few times: it is a range every time.
- [ ] Press on the room between photos and drag across a few rows: a rectangle follows the pointer and every photo it touches is ringed, with the count in the status bar; drag it back smaller and photos come off. Let go: they stay selected, and the arrows go on from the first of them.
- [ ] Start the same drag with Ctrl (Cmd on a Mac) or Shift held, over a library with photos already selected: the band adds to them. Without a key held it replaces them, and a band over nothing but empty room clears the selection.
- [ ] Hold a band near the bottom edge of the grid, and near the top: the grid scrolls under it, faster the nearer the edge, and the band grows; take the pointer out of the window below it and it goes on at its fastest, no faster. In the middle of the grid it holds still, and the processor goes quiet. Turn the wheel during a drag: the band stays on the photos it began over.
- [ ] Press Escape during a drag: the rectangle goes and what was selected before it is back; moving on with the button still down selects nothing, and the next drag is a band again. Other keys during a drag (an arrow, Ctrl+A) do nothing.
- [ ] Start a drag, switch to another window with Alt+Tab while holding the button, let go there, and come back: there is no rectangle, nothing scrolls, and the selection is what it was before the drag.
- [ ] A press and drag begun on the header pinned at the top of the grid, on the scrollbar or on the year strip is no band. A press held still for two seconds on a photo and let go selects that photo; with Ctrl held on a selected photo it takes it out; on the room between photos it changes nothing.
- [ ] Draw a band with Ctrl held, over a library with photos selected, and press Escape with Ctrl still down: the band is abandoned and the selection is what it was. Press the other mouse button during a drag and let it go: the band goes on.
- [ ] Press on a photo, turn the wheel a few rows with the button still down and the pointer still, then drag: the band begins on the photo the button went down on, rows above.
- [ ] Hold a band in the top margin of a grid that is at its top: nothing moves and the processor goes quiet. On a touchscreen under Wayland, begin a band with a finger and let the system take the gesture (a swipe from the edge): the band is gone and nothing scrolls.
- [ ] During a drag press Ctrl+F, Ctrl+B and a few letters: none of them does anything.
- [ ] With the caret in the search box, drag a band over the photos and press Escape: the band is abandoned, and the box's text is as it was.
- [ ] Right-click a photo nothing has selected: it is ringed, alone, and a menu opens at the pointer as the button goes down - Reveal, Open, "Copy photo", "Star photo" with `.` beside it, "Hide photo" with `H`, the keyword and export items, and under "Add to album" the albums of your own (or a line saying there are none). Right-click inside a selection of several: all of it stays ringed and the items say "5 photos".
- [ ] Right-click near the window's bottom edge and near its right edge: the menu stands up from the pointer, or to its left, and none of it is off the window. With more albums than fit, the menu is as tall as the window and the wheel and the arrow keys scroll it.
- [ ] In an open menu: the arrows, Home and End go through the items that work and round the ends, Enter and Space pick, Escape closes it and the photo stays selected. Type `h`, press Ctrl+A, Ctrl+F, Ctrl+B and Tab: nothing behind the menu answers, and nothing is hidden. Click a photo beside the menu: the menu goes and that photo is selected. Right-click another photo: the menu is there instead.
- [ ] "Star photo", or `.` with photos selected: the star is on the tile, the Starred row counts it, and **the folder's `.picasa.ini` holds `star=yes` under the file's name, every other line of the file as it was** - open the folder in Picasa and it is starred there. `.` again takes it off, in photon and in the file. With several photos of which some are starred, the menu offers both and `.` goes by the photo the keys are on. Shift with the period's key (`>`) stars nothing; on a keyboard whose period is typed with Shift, that is the star's key.
- [ ] Star photos from two folders, one of them a folder photon may not write to (read-only): the photos of the other folder are starred and a message says how many could not be.
- [ ] `H` on a photo: it leaves the grid and the next one is ringed; `H` again goes on from there, and held down it hides one photo, not a row of them. In Hidden, `H` and "Unhide photo" bring a photo back. The photo's file is where it was.
- [ ] "Add to album" → an album: its count in the sidebar goes up and the photos stay selected. In the album, "Remove photo from “…”" takes it out and the next is ringed. In a named person's view, "Remove photo from “Anna”" takes the photo off her and a message says so (or says that Picasa names her on it, and it stays).
- [ ] Open the menu on a photo and let a scan take that photo away (delete its file): the menu closes. Take another photo away instead: the menu stays, on the same photo.
- [ ] With the caret in the search box, right-click a photo: the caret is gone from the box, and after Escape the arrow keys move the selection.
- [ ] Right-click a photo inside a selection of several and, without moving the mouse, click: the menu stays and the selection is what it was. Drag from that same place: no band is drawn under the menu.
- [ ] Give an album a very long name: the menu is no wider than the window and the name is cut short in it.
- [ ] Press `H` on a photo and close the window at once: start photon again, and the photo is in Hidden.
- [ ] On a Mac, hold Control and click a photo: its menu opens.
- [ ] Leave a menu open and watch the processor: photon goes quiet.
- [ ] Right-click an album of your own in the sidebar: "Rename…" and "Delete…". An album of Picasa's, a person, a keyword and a view have no menu. Right-click a saved search: the same two. Right-click a folder's row, its header in the grid, and that header while it is pinned over the photos: the same menu each time - Rescan, "Reveal in file manager", "Rename in photon…", "Hide folder" - and none on a month's header.
- [ ] "Rename…" on an album: the name is in a field in the row's own place, all of it selected. Type a new one, move the caret with the arrow keys, Enter: the row shows it. Again, and Escape: nothing changes. Again, and click a photo: the name is stored and the photo selected.
- [ ] "New album…" under the albums: type a name, Enter - the album is there with a count of 0, and the tile's menu offers it. Enter on an empty field makes nothing.
- [ ] "Rename in photon…" on a folder: the row and the header in the grid show the new name; the folder on disk is called what it was. "Use folder name" is now in its menu and brings the directory's name back; so does renaming it to nothing.
- [ ] Hide the sidebar (Ctrl+B), right-click a header in the grid, "Rename in photon…": the sidebar comes back with the field in that folder's row, in sight. Type `h` and `.` in it: they are typed, and no photo is hidden or starred.
- [ ] With a photo selected and a name half typed in a sidebar row, press Ctrl+F and type `h`: the name is stored, the `h` is in the search box, and the photo is still there. Again, clicking the sort control instead: its list opens and stays open.
- [ ] Open an album's menu with the mouse, go to "Rename…" with the arrow key and hold Enter down for a second: the field opens and stays open, with the name selected.
- [ ] Right-click inside the field while a name is half typed: no menu opens and the caret stays. Rename an album, then open a folder's field and press Ctrl+Z: its name does not change.
- [ ] Hide every photo of one folder one by one, go to Hidden, and choose "Hide folder" on that folder: its menu now offers "Unhide folder".
- [ ] With a name half typed, press Ctrl+B: the name is stored. With a name half typed, turn the wheel over the list until its row is out of sight: the name is stored.
- [ ] "Hide folder": its photos leave the grid and its row the list, and Hidden counts them. In Hidden, the folder's row offers "Unhide folder", which brings them back.
- [ ] "Rescan" on a folder: the status bar says it is scanning. While it scans, the folder's menu shows Rescan fainter.
- [ ] In the search box, type a few letters and press the left arrow, then type another: it goes in where the caret is. (An arrow key used to hand the keyboard to the button beside the box.)
- [ ] "Delete…" on an album: the window dims and a dialog asks "Delete the album “…”? The photos stay in your library.", with the keyboard on Cancel. Enter, Escape, Cancel and a click beside the dialog each close it and delete nothing. Tab then Enter, or a click on Delete, deletes the album; its photos are still in the library. Deleting the album that is on screen goes to All photos.
- [ ] "Delete…" on a saved search asks "Your photos are not affected", and deleting it leaves the photos on screen as they are.
- [ ] With photos selected, "Add keyword to 3 photos…": a dialog titled "Add a keyword to 3 photos" with the caret in its field and the library's keywords under it. Typing narrows the list, the exact name first. Enter writes what is typed; a click on a row writes that keyword. The dialog goes at once, a message says "Added “…” to 3 photos", and the keyword is in the sidebar's Tags with its count. "Remove keyword from…" takes it off again. The photo files are not touched.
- [ ] With a dialog open: type `h`, press Ctrl+F, Ctrl+B, the arrows and Tab - nothing behind the dialog answers, and Tab stays inside it. Right-click a photo behind it: the dialog closes and no menu opens.
- [ ] Open an album's menu, go to "Delete…" with the End key and hold Enter down for a second: the question opens and stays open. Add a keyword to a photo, open the picker again and press Ctrl+Z: the field stays empty.
- [ ] Native viewer: double-click a photo, and press Enter on a selected one: it opens over the whole window on black, sharp within a moment of opening. The arrows, the wheel and the two side buttons go from photo to photo; Home and End to the first and last; Escape, Backspace, the mouse's back button and the cross close it, and the grid shows the photo it was on, selected. Hold the right arrow through a folder of camera photos: it does not stall, and the photo stopped on turns sharp.
- [ ] Viewer, on a camera's photo with fine detail (a fence, fabric, bricks, small text): fitted to the window it is sharp and shows no shimmer or false pattern. Make the window larger and smaller: after a moment the photo is sharp at the new size.
- [ ] Native viewer: `.` stars the photo on screen (the bar's star fills) and `.` again takes it off; `H` hides it - it stays on screen, its caption loses its "(3 / 41)", the next arrow goes on from where it stood - and `H` again brings it back. Open a photo on an unplugged drive: it is shown from its preview, with nothing said. Open a video: its poster, and it plays.
- [ ] Viewer, a Mac's mouse wheel and a trackpad: one notch of the wheel is one photo (a Mac reports a wheel in accelerated fractions of a line, which nothing here has been run against - a quick flick may step several, a slow notch none); a two-finger swipe steps a photo at a time and does not fly through the folder.
- [ ] Viewer, zoom: `+` and `-` zoom about the middle and `0` fits; Ctrl with the wheel zooms where the pointer is, a notch at a time, about a fifth a notch; a pinch on a Mac's trackpad does the same (winit reports a pinch on macOS alone: on Windows and Linux it zooms only if the system makes a Ctrl with the wheel of it, which has not been seen either way; a pinch on a touchscreen is not read at all); a double click goes to the photo's own pixels - sharp, pixel for pixel - and a second one back; the slider follows a drag and says the percentage. Zoomed, the pointer is a hand and a drag moves the photo until its edge is at the window's; let go of the button outside the window and come back: the photo does not follow the pointer. Step to the next photo: it is fitted. Turn the wheel with Ctrl three notches in and three out: the slider says 100%, the pointer is an arrow, and a double click zooms in. Ctrl with `+` scales nothing.
- [ ] Viewer, `I` and the ⓘ in the bar: the info panel opens at the right and the photo moves over beside it, sharp at its new size a moment later; the round button for the next photo stands beside the panel. Zoom in and drag left as far as it goes: the photo stops at the panel's edge and does not run on under it. Double-click a detail beside the panel: it zooms with that detail still under the pointer. Close the panel: the photo is fitted to the window again. Step with the arrows: the panel stays, and the bar does not jump at each step. Close the viewer and open another photo: the panel is closed.
- [ ] Viewer, the info panel: the name and path (a long one says itself whole under the pointer), the caption, Camera / Lens / Exposure, the histogram, the dates (the file's in this machine's time, in the system's language), the position, the people, the keywords, the albums and the copies. "Open in OpenStreetMap" opens the place in the browser and leaves the viewer open; "Show N duplicates in the grid" closes it onto the photo's copies.
- [ ] Viewer, panel open: click "Add a keyword", type `hills` and Enter - the photo is not hidden by the `h`, the arrows moved the caret and no photo, and the keyword stands as a chip a moment later; type another straight on. The cross on a chip takes it off. Escape leaves the field, a second Escape closes the viewer. Tick an album: it is ticked a moment later, and the sidebar's count has it once the viewer is closed. A Picasa album is listed with no box.
- [ ] Viewer, panel open: click the camera - the viewer closes and the grid shows that camera's photos, with the search in the box. Open a photo with a person named: click the name - their photos. Open a photo that has a copy (in a search, too): click the copy's path - All photos, with the copy selected and in sight.
- [ ] Viewer, panel open in a low window: the wheel over the panel scrolls it as far a notch as it scrolls the grid (on Windows, by its lines a notch: at "0" it does not move, and its scrollbar - the grid's, which a drag takes hold of - takes it down); over the photo the wheel steps. With the caret in the keyword field, turn the wheel over the photo and type: the letters are the next photo's keyword, and nothing is hidden. Take off keywords until the panel is shorter than it was scrolled: it comes to rest at its end, not past it. Leave the panel open and watch the processor: photon goes quiet. With the caret in the keyword field, close the viewer with the mouse's back button and press an arrow at once: the selection moves.
- [ ] Viewer, colour: open a photo taken with a phone (Display P3 - an iPhone's JPEG says so) and one a camera saved as Adobe RGB, each beside the same photo in a browser: once the full picture has landed (a moment after the preview, which is a little duller) the colours are the same - reds and greens are not flatter in the native window. A photo with no profile, and one whose profile is sRGB, look as they always did. Turn the photo: the same colours.
- [ ] Viewer, colour: a Display P3 AVIF (one made from a phone's HEIC) is as vivid as in a browser; an HDR AVIF (PQ or HLG) is shown as it was before - flat, not wrong in a new way - and so is a photo whose profile says PQ in a `cicp` tag. A CMYK JPEG and a grey one look as they did.
- [ ] Viewer, colour, on a wide-gamut display (a Mac's): an sRGB photo is not over-saturated beside the same photo in Safari or Preview - if it is, the window's surface is not being taken for sRGB by the system, which no test here can see.
- [ ] Viewer, faces (with "Find faces in my photos" on, on a photo with a named person and a face nobody has named): open the info panel - each face has a thin white outline, the named one its name on a dark plate under its left corner; close the panel and they go. Zoom and drag: the outlines stay on their faces, and stop at the panel's edge with the photo. The pointer over the unnamed outline is a hand and the outline turns blue; a click on it asks "Who is this?"; over the named one nothing changes, and a double click there zooms.
- [ ] Viewer, naming: in "Who is this?" the caret is in the field, the people photon knows are listed a moment later, and the line under the field says "Type a name, or choose someone below."; type part of a name - the list narrows, the line says "Add to Anna" or "New person “An”"; `h` and the arrows are the field's and the photo behind neither hides nor steps, and the wheel steps nothing. Enter (or a click on a person) closes it, "This is Anna." is said by the name photon has for her, and the face has her plate a moment later - the photo does not blink. Escape, the cross and a press beside the dialog close it and name nobody; the next Escape closes the viewer.
- [ ] Viewer, the other button on the photo: a menu, dark in a light window too. On the unnamed face: "Name this face…" over "Locate in photon", "Reveal in file manager" and "Open in default app" and "Hide photo  H". On the named face: "Not Anna". Beside the faces: "Not …" once for each person photon has a face of on the photo - with the panel closed as well. "Not Anna" says "Removed 1 photo from Anna." and her plate goes (in her own view the photo stays on screen and leaves the grid behind it); on a photo Picasa names her on, it says she stays. Escape closes the menu and not the viewer; the wheel steps nothing while it is open. On the bar, the panel and the round buttons the other button does nothing.
- [ ] Viewer, faces at the edges: with an unnamed face low on the photo, click the bar's caption and its glass over the outline - nothing is asked; on the last photo, with an unnamed face at the right edge, click the dimmed "next" button - nothing is asked. Hold the right arrow through photos with faces while clicking an outline, and while pressing the other button: no "Who is this?" and no menu appears over a photo it was not asked on. Type a name while the list of people arrives and narrows: the field does not move. Double-click a person in the list, and double-click "Hide photo" in the menu, each over another face's outline: no second dialog.
- [ ] Viewer, the menu's "Hide photo" hides the photo on screen, and the menu then says "Unhide photo"; "Locate in photon" closes the viewer and selects the photo in All photos - from a search or Starred too - and a hidden one in Hidden.
- [ ] Native grid: select several photos, the other button, "Add N photos to a person…" (there only while photon finds faces): "Add N photos to…" with the people listed; a name typed in any case joins the person who has it. The message says how many were added and why the rest were not - "has more than one unnamed face: IMG_1.jpg — open it to choose the face.", "is already Anna's.", "has no unnamed face." - and the sidebar's count for her follows.
- [ ] Viewer, turns: `R` turns the photo on screen to the right and Shift+R to the left - the picture comes back turned a moment later, sharp; the bar's two arrows do the same, and "Original" appears after the crop's button. "Original" puts the photo back as it was taken. The file in the folder is unchanged (its size and date). Hold `R`: one turn, not a spin. On a video the bar has no turn or crop buttons; on a photo of an unplugged drive the three are fainter and nothing happens.
- [ ] Viewer, crop: `C` (or the crop button) opens the tool over the whole window, the panel shut: the photo dimmed outside a white rectangle with eight handles, a dark bar at the foot with "Free", "Whole photo", "Cancel" and a blue "Apply". Drag a corner, an edge and the middle: the pointer says which; past the photo's edge the rectangle stops. Choose "1:1" from the list - it opens upwards, dark in a light window too - and the rectangle is square. Enter applies: the tool closes and the photo is cropped. `C` again opens on that crop, over the whole photo (the part outside the crop appears a moment later); "Whole photo" and Enter take the crop off. Escape, "Cancel" and the mouse's back button do what they say; under the tool the arrows, `.`, `H` and the wheel do nothing.
- [ ] Viewer, crop with a second photon open on the same library: turn the photo there while the crop tool is open on it - the tool closes. Crop a photo in one and look at it in the other: the same crop.
- [ ] Viewer, slideshow: `S` (or the bar's play button) - the window goes fullscreen with no title bar, and photo follows photo every few seconds (the interval set in Settings), each fading over the last, skipping videos and coming round from the last to the first. Leave the mouse still: the bar, the slider, the side buttons, the cross and the pointer go after a couple of seconds; move it and they come back. Space pauses (the button shows play) and plays again; the arrows go through the show's order. Escape stops the show and the window is back as it was, the viewer still open; Escape again closes it. A photo on a slow drive is shown for its whole interval once it has appeared. With "Shuffle" on in Settings the photos come in a mixed order.
- [ ] Native window, fullscreen: F11 in the grid makes the window fullscreen and F11 again takes it back; the same in the viewer, with a menu open, and under a dialog. Make the window fullscreen with F11, start a show and stop it: it stays fullscreen. Start a show and close the viewer with Backspace: the window comes out of fullscreen. Each on Linux (X11 and Wayland), Windows and macOS.
- [ ] Compare: select two photos and press `C` - side by side over the whole window, dark in a light window too, the first with a blue ring. Three or four make a 2x2. Under each, its number, its name and, where the photos differ, their size and time. Turn the wheel over one: every photo zooms about the same point; drag: every photo moves. Tab and the number keys move the ring; `S` stars the ringed photo (the star appears a moment later, and the grid shows it after compare closes); Enter opens it in the viewer; Escape, or the cross, goes back to the grid with the photos still selected. The tile's menu offers "Compare 3 photos" for three selected.
- [ ] Native viewer: step right and straight back with two quick taps: the photo turns sharp again within a moment. Hold the mouse button down on a photo and press Enter: nothing opens. With a message on screen (star a photo on an unplugged drive), press Tab, then the arrows: they still step, and after Escape the grid's arrows move the selection. Type a search and open a photo before the grid changes: if the results lack the photo the viewer closes onto them.
- [ ] On X11, Windows or macOS (not on a Wayland session, where no drop arrives): drag a folder from the file manager over the window - a card says "Drop folders to add them to photon" over a dimmed window, and goes when the drag leaves. Drop it: a message says "Watching “…”", the folder is scanned and its photos arrive. Drop a photo file: one message says it is a file, not a folder. Drop forty files at once: one message, "… (and 39 more)".
- [ ] On X11, Windows and macOS each: hold a folder still over the window for a few seconds - the card stays up the whole time (it is taken down by a pointer that moves in the window, on the assumption that a window hears nothing of the pointer during another program's drag). Then carry a folder quickly across the window and on to another window, several times: the card never stays up once the drag has left, and if it ever does, moving the pointer over the window takes it down.
- [ ] On a Wayland session: the empty library's panel has no "Or drop a folder onto this window." line; elsewhere it has.
- [ ] Select a few photos, "Export 3 photos…": a dialog titled "Export 3 photos" with the caret in a path field, "Choose…" beside it, "Apply edits to the copies" ticked, five sizes with "Original size" marked, and a note about re-encoded copies. "Export" is fainter until a path passes.
- [ ] Type the path of a folder that exists outside the library (`~/Desktop` works): "Export" lights. Type a path inside a watched folder: a red line under the field says photon would index the copies, and "Export" is fainter again. Type a path that is not there, and a relative one: each is said under the field.
- [ ] Enter (or "Export"): the dialog closes at once, the status bar counts "Exporting N / M…" for a large export, and a message says "Exported 3 photos to …". The copies are in the folder; the originals are untouched. While an export runs, "Export…" in the menu is fainter.
- [ ] Untick "Apply edits", Cancel, open the dialog again: it is unticked. Choose "1920 px", Cancel, open again: "Original size" is marked.
- [ ] With the export's dialog open (not on Wayland), drag a folder over the window: the card says "Drop a folder to export into it". Drop it: its path is in the field, and the folder is not watched. Type a path letter by letter: the dialog does not move as "There is no folder at this path" comes and goes.
- [ ] Leave a dialog open and watch the processor: photon goes quiet (but for the caret's blink in the keyword field).

### Settings and the pages (sub-project 6)

- [ ] The gear opens Settings over the window: Folders, Appearance, Tags, Slideshow, Duplicates, People, Statistics, Shortcuts, About. Escape, the cross and a press beside it close it. Choose Dark in Appearance: the window and the title bar the system draws turn dark at once; System follows the desktop again when it changes.
- [ ] Settings → Slideshow: type an interval and press Enter, or leave the field: closed and opened again, Settings shows the same number. Shuffle and the look-alike setting are kept across a restart.
- [ ] Settings → People: switch "Find faces in my photos" off with people named - the row asks first, with the keyboard on Cancel; with nobody named it switches off without asking.
- [ ] Settings → Folders: each watched folder with its count of photos; Rescan, Remove… (asked in its row; the photos leave photon, the files stay where they are); "Add folder…" opens the system's picker and watches the folder chosen - no field on the way. Settings → Tags: rename a keyword in its row (onto a keyword that exists, it asks first), remove one; the viewer's info panel of a photo with it shows the same.
- [ ] Settings → Statistics: the counts are there a moment after the section opens, and a row (a camera, a year) closes Settings and is a search. Settings → About: photon's version, its memory going up and down every two seconds while it is shown.
- [ ] `?` in the grid, in the viewer and in compare: the list of keys in two columns over the window; `?` or Escape closes it. In the search box `?` is typed.
- [ ] A photo with copies: the info panel's "Show N duplicates in the grid", and the tile menu's "Show N duplicates" - a view of its copies, named in the sidebar under Duplicates by the photo's file name, the photo selected in it.
- [ ] On Windows, beside the grid: the wheel over the People page, a section of Settings and the `?` sheet moves them as far a notch as it moves the grid, with Windows' lines a notch at 3 and at 9; their scrollbars look like the grid's and can be dragged, or pressed on the track to jump.
- [ ] On the People page with someone named Anna: type "an" in an unnamed group's box - "Anna" is offered under it (above it near the window's foot); Down takes her and the line says "Add to Anna · Enter"; Enter puts the group with her. A click on her row does the same. A letter typed after Down lets go of her. Renaming a person offers nobody.
- [ ] Click "People" (the word, not the chevron) in the sidebar: the People page in the grid's place - the people named with their faces, then the groups to name, then single faces. Type a name under a group and press Enter: the group goes, and a moment later the person has its faces. Double-click a face: its photo opens in the viewer over the page; Escape comes back to the page. Pick faces with clicks: a bar of what can be done to them ("Confirm", "Not Anna", "Ignore"...); "Show more" under a long strip loads more; "Merge into…" and Delete on a person ask first.

### The platform (sub-project 7)

- [ ] Move and resize the window, quit, start again: it opens where it was, at that size. Maximize it and quit: it opens maximized, and un-maximizing gives the size it had before. On Windows, minimize it and close it from the taskbar: it opens at its place, not off the screen. Unplug the monitor it was on (Windows): it opens on the one there is. The window has photon's icon in the taskbar or dock.
- [ ] "Add folder…" in Settings → Folders and in the empty library: the system's folder picker at once (on Linux, the desktop portal's - GNOME, KDE, Hyprland's own); the folder chosen is watched, "Watching “…”" is said and its scan starts. Cancel: nothing opens and nothing is said. "Choose…" in the export's dialog: the folder chosen is in the field, asked about as a typed one. On a Linux desktop with no portal: zenity's picker if it is installed, else "photon could not open a folder picker on this desktop: type the folder's path instead.", and Settings opens at its folders with the field a path is typed in."
- [ ] Select one photo and press Ctrl+C (Cmd+C on a Mac), or "Copy photo" in its menu: "Photo copied", and pasting into an image editor or a chat gives the photo as photon shows it - turned and cropped as edited. The same in the viewer. A video, or two photos selected: nothing is copied. On X11 with no clipboard manager, the copy is gone once photon quits (as with any X11 program).
- [ ] Click the viewer's caption: the file name is copied, and the caption says "Copied" for about a second without the bar changing width.
- [ ] "Reveal in file manager" on a photo (its menu, Ctrl/Cmd+Shift+R, the viewer's menu): the file manager opens at its folder with the photo selected - Explorer, Finder, and on Linux Nautilus or Dolphin (a file manager that does not answer the freedesktop call opens the folder, nothing selected). On a folder (its sidebar menu, its header, Settings → Folders) and on the library (Settings → About): the folder. A photo on an unplugged drive: "It isn't there any more, or its drive is not connected". "Open in default app" opens the photo in the system's viewer, a video in its player - the viewer's menu is the way out for a video photon cannot play. "Open in OpenStreetMap" in the info panel opens the browser at the photo's place.
- [ ] On a machine with no working GPU driver (a virtual machine; on Linux `LIBGL_ALWAYS_SOFTWARE=1 WGPU_BACKEND=gl`): the window opens, slower, and says once "Drawn without a graphics card: photon will be slow." On a machine with a GPU it says nothing. Where nothing at all can draw, a message box says so and photon quits.
- [ ] With a screen reader (Orca, NVDA, VoiceOver): the sidebar's rows, the buttons, the search box and a dialog's title are read by their names, and a row can be pressed from the reader. The photos themselves are not read (known). Under an open dialog, pressing a sidebar row from the reader does nothing.
- [ ] The installers of the draft release: the `.deb` installs on Ubuntu 22.04 or later and on Debian, puts "photon" with its icon in the menu, and starts; the AppImage starts on another distribution, and plays a video where GStreamer's plugins are installed; each `.dmg` holds `photon.app`, which starts after right-click → Open (unsigned) on its Mac (Apple silicon and Intel); the MSI installs on a Windows where the Tauri photon is not installed - over one of the same or a lower version it removes it, keeping the library, and over a higher one it is refused - offers the desktop shortcut unticked, puts photon in the Start menu, and uninstalls cleanly. On a Windows "N" edition without the Media Feature Pack, photon starts and says videos cannot be played.

### The switch-over's parity (sub-project 8)

- [ ] Select several photos, open the one the keys are on with Enter, close the viewer: they are all still selected. Step to another photo and close: that one alone.
- [ ] On a bright photo the tile's star, copies mark and a video's play glyph and length stand out over a dark halo.
- [ ] Unplug a drive photon watches: its photos stay in the grid, dimmed, until it is back.
- [ ] Import new photos with photon open: each thumbnail fades in as it arrives; scrolling through a library whose thumbnails are made already, nothing fades.
- [ ] An upright video: the picture stops above the play strip and the bar, and none of it is under them.
- [ ] Type in the search box: a cross at its right empties it and shows all photos again, with the caret still in it.
- [ ] Open the search help with `?`, then Tab out of the box past its buttons: the help closes.
- [ ] With a keyword's photos on screen, rename the keyword in Settings → Tags: the photos stay, the sidebar marks the keyword under its new name.
- [ ] Info panel in a narrow window, a long path: the whole path under the pointer.
- [ ] Tab through the sidebar: a ring shows the row the keyboard is on, the list scrolls to keep it in sight, and Tab goes on below the edge. The empty library's buttons and the top bar's size buttons show the ring too.
- [ ] Rename an album in the sidebar and press Enter or Escape: the keyboard is back on its row (Tab goes on from it). Rename a folder from its header in the grid: the arrows move the photos after.
- [ ] With the system set to German (or any language not English), start photon: month and day headers ("Oktober 2026", "Sonntag, 4. Oktober 2026"), a folder's month, the viewer's caption and the info panel's dates, the "On this day" hint and every count ("1.234 photos") are in German order and words. Set it back to English: as before.

### Animations

- [ ] The feel: the sidebar's slide (Ctrl+B) and the info panel's (`I`) ease out and take about 200 ms - quick, not abrupt, and nothing stops short or overshoots.
- [ ] Drag the sidebar's splitter fast across several column counts: the photos glide to their new places each time, none jump, none flicker, and the grid keeps the photo it was at.
- [ ] Press Ctrl+B twice quickly: the sidebar turns round from where it was and ends in the state of the last press; nothing under it is pressable while it closes.
- [ ] Open the viewer on a zoomed photo and press `I`: the panel slides in, the photo is refitted beside it, the panel never crosses the close button.
- [ ] `H` in a long folder (and unstar in Starred): the photos close the gap by gliding, the one that left fades where it stood.
- [ ] Settings → animations off: the sidebar and panel change at once, the grid does not glide, and a thumbnail arriving late does not fade. Back on: all of it moves again.
- [ ] Right-click near each corner of the window: the menu grows out of the pointer. Escape fades it in a blink; a click on a photo where it stood selects that photo. Open the sort dropdown: its list grows down from its middle; choosing an option fades it. In the viewer the menu does the same in the dark palette.
- [ ] Open a photo from the grid, step twice, close: it grows out of its tile and shrinks into the one it is on; try it zoomed in, and with a portrait photo.
- [ ] Close a photo and press an arrow, or turn the wheel, while it shrinks: the grid answers at once, and the photo lands where its tile has gone. Press Enter while it shrinks: it turns round where it is. Open a photo whose tile is half under the pinned folder header: nothing is drawn over the header or the top bar.
- [ ] Close the viewer in a slideshow, and over the People page: it fades out where it stands.
- [ ] Zoom into a photo opened over the People page, press Escape and at once Enter: the photo comes back from where it was fading. Note whether it jumps to its fitted place when the viewer's own picture returns (known: it may).
- [ ] Open Settings and press Escape: it grows from its middle with the backdrop darkening, and fades with it in a blink; a click on a photo where it stood selects that photo. Open the keyword picker: it grows from the middle of its first frame and does not move as it is typed in.

### The photo kept clear of the bar

- [ ] Settings → Appearance → "Keep photos clear of the viewer's bar" on. Open a portrait photo (or any photo in a wide, low window): its foot is in full sight above the bar and the zoom slider, which stand in black. Open a photo with a caption of its own: the photo stops above the caption, too. Off again: the photo is fitted to the whole window, under the bar, as before.
- [ ] With it on, hold an arrow key through a folder that mixes captioned and uncaptioned photos: between two alike the photo does not move; from one to the other it resizes once, a moment after the step, and never shrinks and grows back.
- [ ] With it on, open the crop tool on a portrait photo: its bottom edge and handles are above the tool's bar, and can be dragged. Start a slideshow: the photo takes the whole window; move the mouse and the bar comes back over it.

### Relocated folders and autocomplete

- [ ] Copy a watched folder to another drive, add a photo to the copy, and Settings → Folders → Relocate… to it: the photos stay in their albums, their thumbnails do not load anew, and the added photo appears by itself. Unplug the drive, plug it in and relocate the folder to the path it has: it is scanned and says it is watched.
- [ ] Relocate a folder to one that holds none of its photos: refused, in words that say why, and nothing in the grid changes.
- [ ] Copy a watched folder to another drive, delete a few photos from the copy, and relocate to it: the row says how many of the photos were found there. Cancel changes nothing; "Relocate anyway" relocates. Try a large folder on a network share: the window stays responsive while the photos are counted.
- [ ] Type `ta` in the search box with the pointer resting under it and press Enter: the popup is gone. Type it again and press Shift+Tab: the keyboard goes back and the text stays. Click a suggestion: it is put in the box, and the next letters follow it.
