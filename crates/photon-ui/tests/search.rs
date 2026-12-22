//! The search box, through the whole application: typed into, with the engine searching
//! as it is typed, on the clock a window would keep.

use crate::common::{Driver, Harness, click, library, opened};
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use photon_core::{grid::GridView, library::Library, now_ms};
use photon_ui::nav::Place;

/// Ctrl+F, and the frame it is in.
fn find(driver: &mut Driver, harness: &mut Harness<'_>) {
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    driver.act(harness);
}

/// Types `text` into whatever has the keys, and draws the frame it is in.
fn typed(driver: &mut Driver, harness: &mut Harness<'_>, text: &str) {
    harness.event(egui::Event::Text(text.to_owned()));
    driver.act(harness);
}

fn escape(driver: &mut Driver, harness: &mut Harness<'_>) {
    harness.key_press_modifiers(Modifiers::NONE, Key::Escape);
    driver.act(harness);
}

/// Draws frames until the grid shows `place`.
fn shown(driver: &mut Driver, harness: &mut Harness<'_>, place: &Place) {
    driver.until(harness, "the place shown", |app| app.settled() == place);
}

// Ten file names begin so: IMG_000000 to IMG_000009.
const TEN: &str = "IMG_00000";

#[test]
fn a_search_is_made_as_it_is_typed_once_the_typing_stops() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 0, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "IMG_0");
    typed(&mut driver, &mut harness, "0000");
    assert_eq!(harness.state().search_text(), TEN);
    // Not yet: the typing may go on.
    driver.frames_in(&mut harness, 0.1);
    assert_eq!(harness.state().place(), Place::of(GridView::All));

    shown(&mut driver, &mut harness, &Place::search(TEN));
    assert_eq!(harness.state().photos(), 10);
    assert_eq!(harness.state().photo_count().as_deref(), Some("10 photos"));
    // Refined, it is another search, from its top.
    typed(&mut driver, &mut harness, "5");
    shown(&mut driver, &mut harness, &Place::search("IMG_000005"));
    assert_eq!(harness.state().photos(), 1);
    // And one that finds nothing says so, with the words that were typed.
    typed(&mut driver, &mut harness, " nothing");
    driver.until(&mut harness, "the empty search shown", |app| {
        app.photos() == 0
    });
    assert_eq!(
        harness.state().notice().as_deref(),
        Some("No photos match “IMG_000005 nothing”")
    );
}

// A search typed and not yet sent, and a click on Starred: sent after the click it would
// re-enter Search and replace the grid the user had just asked for.
#[test]
fn a_click_on_a_view_is_not_followed_by_the_search_that_was_half_typed() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 5, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, TEN);
    click(&mut driver, &mut harness, "Starred");
    shown(&mut driver, &mut harness, &Place::of(GridView::Starred));
    driver.settle(&mut harness);
    driver.frames_in(&mut harness, 1.0);
    let app = harness.state();
    assert_eq!(app.settled(), &Place::of(GridView::Starred));
    assert_eq!(app.place(), Place::of(GridView::Starred));
    // And the box is empty, as the engine's query is.
    assert_eq!(app.search_text(), "");
}

// The same of a folder: the grid goes to it in All photos, and stays there.
#[test]
fn a_click_on_a_folder_is_not_followed_by_the_search_that_was_half_typed() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 0, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    driver.until(&mut harness, "the folders read", |app| {
        !app.folders().is_empty()
    });
    driver.settle(&mut harness);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, TEN);
    click(&mut driver, &mut harness, "folder-0000");
    driver.settle(&mut harness);
    // Past the moment the search was due, and then for as long as a search would take.
    driver.frames_in(&mut harness, 1.0);
    assert_eq!(harness.state().place(), Place::of(GridView::All));
    driver.settle(&mut harness);
    driver.frames_in(&mut harness, 1.0);
    let app = harness.state();
    assert_eq!(app.settled(), &Place::of(GridView::All));
    assert!(app.last_frame().unwrap().position > 1000.0);
}

#[test]
fn the_box_holds_the_search_that_is_shown_and_is_empty_outside_one() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 5, 0);
    Library::open(&library.dirs().db_path)
        .unwrap()
        .create_saved_search("Lakes", TEN, now_ms())
        .unwrap();
    let (mut harness, mut driver) = opened(&library, 900);
    driver.until(&mut harness, "the saved search read", |app| {
        app.collections().searches.len() == 1
    });
    driver.settle(&mut harness);

    // A saved search's row runs it as though it had been typed.
    click(&mut driver, &mut harness, "Lakes");
    assert_eq!(harness.state().search_text(), TEN);
    shown(&mut driver, &mut harness, &Place::search(TEN));
    // A switch away clears the engine's query, and the box with it.
    click(&mut driver, &mut harness, "Starred");
    assert_eq!(harness.state().search_text(), "");
    shown(&mut driver, &mut harness, &Place::of(GridView::Starred));
    assert_eq!(harness.state().search_text(), "");
}

#[test]
fn escape_leaves_a_search_and_leaves_any_other_view_alone() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 5, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, TEN);
    shown(&mut driver, &mut harness, &Place::search(TEN));

    escape(&mut driver, &mut harness);
    assert_eq!(harness.state().search_text(), "");
    shown(&mut driver, &mut harness, &Place::of(GridView::All));
    assert_eq!(harness.state().photos(), 900);

    // In Starred with an empty box there is nothing to clear: clearing is the empty
    // search, which is All photos, and the key would throw the user out of the view.
    click(&mut driver, &mut harness, "Starred");
    shown(&mut driver, &mut harness, &Place::of(GridView::Starred));
    driver.settle(&mut harness);
    let version = harness.state().version();
    find(&mut driver, &mut harness);
    driver.act(&mut harness);
    escape(&mut driver, &mut harness);
    driver.settle(&mut harness);
    driver.frames_in(&mut harness, 1.0);
    assert_eq!(harness.state().place(), Place::of(GridView::Starred));
    assert_eq!(harness.state().version(), version);
}

#[test]
fn the_bookmark_saves_the_search_and_the_sidebar_lists_it() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 300, 0, 0);
    let (mut harness, mut driver) = opened(&library, 300);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, TEN);
    shown(&mut driver, &mut harness, &Place::search(TEN));
    driver.settle(&mut harness);
    assert!(harness.state().collections().searches.is_empty());

    click(&mut driver, &mut harness, "Save this search");
    driver.until(&mut harness, "the search saved and read back", |app| {
        app.collections().searches.len() == 1
    });
    driver.settle(&mut harness);
    let saved = &harness.state().collections().searches[0];
    assert_eq!((saved.name.as_str(), saved.query.as_str()), (TEN, TEN));
    // Its row is in the sidebar, and the bookmark says it is saved.
    assert!(harness.query_by_label("Searches").is_some());
    assert!(harness.query_by_label("Save this search").is_none());
    assert!(harness.query_by_label("Saved as “IMG_00000”").is_some());
}

#[test]
fn a_term_picked_from_the_help_is_searched_for() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 5, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    click(&mut driver, &mut harness, "What you can search for");
    driver.settle(&mut harness);
    assert!(harness.state().search_help_open());
    click(&mut driver, &mut harness, "is:starred");
    assert_eq!(harness.state().search_text(), "is:starred");
    shown(&mut driver, &mut harness, &Place::search("is:starred"));
    assert_eq!(harness.state().photos(), 5);
    assert!(!harness.state().search_help_open());
}

// A search shown is as still as any other view, and the frame its send was due in is the
// last one asked for. With the keys back in the grid: while the caret is in the box it
// blinks, in a real window, and this harness switches the blink off - so what a caret
// costs is not what this test holds, with or without its Enter.
#[test]
fn a_window_with_a_search_shown_draws_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 0, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, TEN);
    shown(&mut driver, &mut harness, &Place::search(TEN));
    harness.key_press_modifiers(Modifiers::NONE, Key::Enter);
    driver.act(&mut harness);
    driver.settle(&mut harness);
    driver.frames_in(&mut harness, 1.0);
    assert_eq!(driver.frames_in(&mut harness, 5.0), 0);
}

// The lists come back a moment after the write, and until they do the search does not
// look saved: a second press in that moment saved it twice, which nothing native can
// yet undo.
#[test]
fn two_quick_presses_on_the_bookmark_save_the_search_once() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 300, 0, 0);
    let (mut harness, mut driver) = opened(&library, 300);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, TEN);
    shown(&mut driver, &mut harness, &Place::search(TEN));
    driver.settle(&mut harness);

    // Both presses before a frame is drawn: the frames they are in follow each other
    // with no time between, less than any write takes.
    harness.get_by_label("Save this search").click();
    harness.get_by_label("Save this search").click();
    driver.act(&mut harness);
    driver.until(&mut harness, "the search saved and read back", |app| {
        !app.collections().searches.is_empty()
    });
    driver.settle(&mut harness);
    driver.frames_in(&mut harness, 1.0);
    driver.settle(&mut harness);
    let saved = Library::open(&library.dirs().db_path)
        .unwrap()
        .saved_searches()
        .unwrap();
    assert_eq!(saved.len(), 1, "{saved:?}");
    assert!(harness.state().toasts().is_empty());
}

// The user is in Starred, types half a word and clicks Starred again, or All photos from
// All photos: the search is dropped, and with it the text - left in the box it would be
// searched for by nothing, and cleared by an Escape that then went to All photos.
#[test]
fn a_click_on_the_view_that_is_shown_drops_the_search_half_typed_and_its_text() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 5, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    for row in ["All photos", "Starred"] {
        click(&mut driver, &mut harness, row);
        driver.until(&mut harness, "the view shown", |app| {
            *app.settled() == app.place()
        });
        driver.settle(&mut harness);
        let here = harness.state().place();
        let version = harness.state().version();

        find(&mut driver, &mut harness);
        typed(&mut driver, &mut harness, "IMG_0");
        click(&mut driver, &mut harness, row);
        assert_eq!(harness.state().search_text(), "", "{row}");
        driver.settle(&mut harness);
        driver.frames_in(&mut harness, 1.0);
        assert_eq!(harness.state().place(), here, "{row}");
        driver.settle(&mut harness);
        assert_eq!(
            harness.state().version(),
            version,
            "{row}: no grid was built"
        );
    }
}

// The arrows are the box's while the caret is in it: they move the caret. Left to egui
// they walk the keyboard to the button beside the box, and what is typed next is typed
// nowhere.
#[test]
fn the_arrow_keys_move_the_caret_in_the_box_and_the_keyboard_stays() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 900, 0, 0);
    let (mut harness, mut driver) = opened(&library, 900);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "abc");
    for key in [Key::ArrowLeft, Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft] {
        harness.key_press_modifiers(Modifiers::NONE, key);
        driver.act(&mut harness);
        driver.act(&mut harness);
    }
    // Up and Down in a field of one line are the line's ends.
    typed(&mut driver, &mut harness, "x");
    assert!(harness.ctx.memory(|memory| memory.focused()).is_some());
    assert_eq!(harness.state().search_text(), "abxc");
    harness.key_press_modifiers(Modifiers::NONE, Key::ArrowRight);
    driver.act(&mut harness);
    typed(&mut driver, &mut harness, "y");
    assert_eq!(harness.state().search_text(), "abxcy");
}

#[test]
fn search_autocomplete_completes_prefixes_and_library_values() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 50, 5, 0);
    {
        let lib = Library::open(&library.dirs().db_path).unwrap();
        let ids: Vec<i64> = lib
            .entries_for(GridView::All, "")
            .unwrap()
            .into_iter()
            .take(3)
            .map(|e| e.id)
            .collect();
        for id in ids {
            lib.add_item_tag(id, "summer hike").unwrap();
        }
    }
    let (mut harness, mut driver) = opened(&library, 50);
    driver.until(&mut harness, "the tag read", |app| {
        app.collections().tags.len() == 1
    });
    driver.settle(&mut harness);

    // Partial prefix `ta` offers `tag:`, and Tab completes it without leaving the box.
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "ta");
    assert!(harness.query_by_label("tag:").is_some());
    harness.key_press_modifiers(Modifiers::NONE, Key::Tab);
    driver.act(&mut harness);
    assert_eq!(harness.state().search_text(), "tag:");
    // Immediately offers the library's tag value; ArrowDown + Enter accepts & quotes it.
    assert!(harness.query_by_label("summer hike").is_some());
    harness.key_press_modifiers(Modifiers::NONE, Key::ArrowDown);
    driver.act(&mut harness);
    harness.key_press_modifiers(Modifiers::NONE, Key::Enter);
    driver.act(&mut harness);
    assert_eq!(harness.state().search_text(), "tag:\"summer hike\" ");
    shown(
        &mut driver,
        &mut harness,
        &Place::search("tag:\"summer hike\" "),
    );
    assert_eq!(harness.state().photos(), 3);

    // Escape dismisses autocomplete without clearing the search; a second Escape clears it.
    typed(&mut driver, &mut harness, "is:st");
    assert!(harness.query_by_label("is:starred").is_some());
    escape(&mut driver, &mut harness);
    assert!(harness.query_by_label("is:starred").is_none());
    assert_eq!(harness.state().search_text(), "tag:\"summer hike\" is:st");
    escape(&mut driver, &mut harness);
    assert_eq!(harness.state().search_text(), "");
}

// The popup is the box's: Enter leaves the box for the photos, and the popup goes with it,
// also with the pointer resting where it was. It lay over the first photos until the mouse
// was moved.
#[test]
fn autocomplete_closes_when_enter_leaves_the_box_under_a_resting_pointer() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 50, 5, 0);
    let (mut harness, mut driver) = opened(&library, 50);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "ta");
    let row = harness.get_by_label("tag:").rect().center();
    harness.event(egui::Event::PointerMoved(row));
    driver.act(&mut harness);
    assert!(harness.query_by_label("tag:").is_some());

    harness.key_press_modifiers(Modifiers::NONE, Key::Enter);
    driver.act(&mut harness);
    driver.act(&mut harness);
    assert!(harness.query_by_label("tag:").is_none());
}

// A press on a row takes the keyboard off the box before the row hears its click.
#[test]
fn a_click_on_a_suggestion_completes_it_and_keeps_the_keys_in_the_box() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 50, 5, 0);
    let (mut harness, mut driver) = opened(&library, 50);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "ta");
    click(&mut driver, &mut harness, "tag:");
    assert_eq!(harness.state().search_text(), "tag:");
    typed(&mut driver, &mut harness, "x");
    assert_eq!(harness.state().search_text(), "tag:x");
}

// Shift+Tab goes back, as it does from any field; only a bare Tab takes the suggestion.
#[test]
fn shift_tab_leaves_the_box_without_taking_a_suggestion() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 50, 5, 0);
    let (mut harness, mut driver) = opened(&library, 50);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "ta");
    driver.act(&mut harness);
    let in_box = harness.ctx.memory(|memory| memory.focused());
    assert!(in_box.is_some());

    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    driver.act(&mut harness);
    driver.act(&mut harness);
    assert_eq!(harness.state().search_text(), "ta");
    let now = harness.ctx.memory(|memory| memory.focused());
    assert!(now.is_some() && now != in_box, "the keyboard went back");
    assert!(harness.query_by_label("tag:").is_none());
}

/// A library of two folders, 300 photos and 2, with the smaller one's photos hidden one by
/// one - `Folder::hidden` stays off - and tagged; one photo in sight has a tag of its own.
/// The hidden photos' folder, by name.
fn one_folder_hidden_photo_by_photo(library: &photon_ui::fixture::Fixture) -> String {
    let lib = Library::open(&library.dirs().db_path).unwrap();
    let entries = lib.entries_for(GridView::All, "").unwrap();
    let folder_of = |id| lib.item(id).unwrap().unwrap().folder_id;
    let folders = lib.folders().unwrap();
    let (hidden, seen): (Vec<i64>, Vec<i64>) =
        (entries.iter().map(|entry| entry.id)).partition(|id| {
            (folders.iter()).any(|f| f.id == folder_of(*id) && f.name == "folder-0001")
        });
    assert_eq!((hidden.len(), seen.len()), (2, 300));
    for id in &hidden {
        lib.add_item_tag(*id, "surprise party").unwrap();
    }
    lib.add_item_tag(seen[0], "summer").unwrap();
    lib.set_hidden(&hidden, true).unwrap();
    "folder-0001".to_owned()
}

// What only hidden photos carry is not offered: the sidebar does not name it either.
#[test]
fn autocomplete_names_no_keyword_of_hidden_photos_alone() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 302, 0, 0);
    one_folder_hidden_photo_by_photo(&library);
    let (mut harness, mut driver) = opened(&library, 300);
    driver.until(&mut harness, "the tags read", |app| {
        app.collections().tags.len() == 2
    });
    driver.settle(&mut harness);
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "tag:su");
    assert!(harness.query_all_by_label("summer").count() > 0);
    assert_eq!(harness.query_all_by_label("surprise party").count(), 0);
}

#[test]
fn autocomplete_names_no_folder_of_hidden_photos_alone() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(dir.path(), 302, 0, 0);
    let hidden = one_folder_hidden_photo_by_photo(&library);
    let (mut harness, mut driver) = opened(&library, 300);
    driver.until(&mut harness, "the tags read", |app| {
        app.collections().tags.len() == 2
    });
    driver.settle(&mut harness);
    let in_sidebar = harness.query_all_by_label("folder-0000").count();
    find(&mut driver, &mut harness);
    typed(&mut driver, &mut harness, "folder:folder-000");
    assert_eq!(
        harness.query_all_by_label("folder-0000").count(),
        in_sidebar + 1,
        "the folder in sight is offered"
    );
    assert_eq!(harness.query_all_by_label(&hidden).count(), 0);
}
