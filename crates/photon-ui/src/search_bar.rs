//! The search box in the top bar, drawn: the field, the button that opens what it
//! understands, the bookmark that saves a search, and that panel. `SearchBar.svelte` and
//! `SearchHelp.svelte`.
//!
//! A view: the text is the caller's (`search_box.rs` holds it and what typing makes due),
//! and what the user did is answered. The field is egui's own, which does not reorder text
//! that mixes writing directions and whose input-method support cannot be tried without a
//! window: both are on the smoke checklist, and neither is mended here.

use crate::{
    icons::Icon,
    search_complete::{CompleteSources, Completions, suggest},
    search_help::{HelpGroup, SEARCH_HELP, insert_term},
    text::paint_line,
    theme::{
        apply::{color, palette},
        fonts,
        tokens::{Palette, R, S, SHADOW_MENU, T},
    },
};
use eframe::egui::{
    self, Event, EventFilter, Id, Key, Modifiers, Order, Rect, Sense, Stroke, StrokeKind,
    UiBuilder, WidgetInfo, WidgetType, epaint::Shadow, pos2, text::CCursor, text::CCursorRange,
    vec2,
};

/// The field: at most this wide, and this tall in the middle of the bar.
pub const FIELD_WIDTH: f32 = 320.0;
const FIELD_HEIGHT: f32 = 30.0;
/// Where the text starts, clear of the icon at the field's left.
const TEXT_LEFT: f32 = 30.0;
/// A button at the field's right: the help's always, the bookmark's inside it.
const BUTTON: f32 = 22.0;
const ICON: f32 = 14.0;
/// The panel: at most this wide, its term column this wide, two columns of groups.
const PANEL_WIDTH: f32 = 760.0;
const TERM_COLUMN: f32 = 120.0;
/// How many groups stand in the panel's left column: the three shorter ones, against the
/// three longer in the right, which is how a browser balances them.
const LEFT_GROUPS: usize = 3;

const PLACEHOLDER: &str = "Search names, camera, keywords, dates…";
const FIELD_LABEL: &str = "Search photos by file or folder name, camera, lens, keyword or date";
const HELP_LABEL: &str = "What you can search for";
/// The cross that empties the box: the name WebView2 and WebKit give their own.
pub const CLEAR_LABEL: &str = "Clear search";
const LEAD: &str = "Everything typed must match. Click a term to add it to the search.";

pub struct SearchBarData<'a> {
    /// The name the box's search is saved under, when it is.
    pub saved_as: Option<&'a str>,
    /// Whether the bookmark can save what the box holds.
    pub can_save: bool,
    /// Whether the user is in a search, or on their way to one.
    pub in_search: bool,
    /// Library data used to offer autocomplete suggestions while typing.
    pub complete: CompleteSources<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchAction {
    /// The text was changed by the user: it is to be searched for once they stop.
    Typed,
    /// The box was emptied, by Escape or by its cross: the empty search is to be made now.
    Clear,
    /// The bookmark: the search is to be saved.
    Save,
}

#[derive(Default)]
pub struct SearchBar {
    /// Whether the panel that lists the grammar is open.
    help: bool,
    /// Whether the `/` that put the focus in the box is still down. Until it is let go
    /// the slashes it repeats are not typed: the key was pressed to get to the box.
    slash_held: bool,
    /// Where the panel was last drawn, for a press outside it.
    panel: Option<Rect>,
    /// Whether the keyboard was the box's, or one of its buttons', in the last frame; and
    /// the panel's term that had it when the panel was last drawn.
    had_keys: bool,
    term_keys: Option<Id>,
    /// Whether the autocomplete popup was shown in the previous frame (keeps `EventFilter::tab`
    /// claiming Tab and lets clicks on a suggestion land before focus leaves the box).
    complete_open: bool,
    /// Where the autocomplete popup was last drawn, for click-inside / click-outside checks.
    complete_panel: Option<Rect>,
    /// Highlighted suggestion row chosen with Up/Down arrows (`None` until the user steps into
    /// the list, so plain Enter still moves focus to the grid).
    complete_idx: Option<usize>,
    /// Exact query text for which the user dismissed autocomplete with Escape or outside click;
    /// cleared as soon as the text changes.
    dismissed_for: Option<String>,
}

/// The field's own name to egui: where the keyboard is, and the caret.
fn field_id() -> Id {
    Id::new("search-box")
}

impl SearchBar {
    /// Whether the panel is open.
    pub fn help_open(&self) -> bool {
        self.help
    }

    /// Draws the box at the left of `rect` and, when it is open, the panel under it.
    /// Answers what the user did.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        text: &mut String,
        data: &SearchBarData<'_>,
    ) -> Vec<SearchAction> {
        let palette = palette(ui.ctx());
        let mut actions = Vec::new();
        let id = field_id();
        let field = Rect::from_min_size(
            pos2(rect.left(), rect.center().y - FIELD_HEIGHT / 2.0),
            vec2(FIELD_WIDTH.min(rect.width()).max(0.0), FIELD_HEIGHT),
        );
        let had_focus = ui.memory(|memory| memory.has_focus(id));
        // The panel closes when the keyboard leaves the box and its buttons for something
        // else - Tab walking on to the gear, the photos - as the Svelte box's `focusout`
        // has it: left open it lay over the grid with nothing to close it but the mouse.
        // The panel's terms are the box's too: Tab walks from its button into them. Asked
        // of the panel as it was last drawn (`term_keys`), not of egui's `read_response`,
        // which takes the keyboard off a focused field whose click is elsewhere - the
        // People page's name box lost it at the click on a person offered under it.
        let ours = [id, ui.id().with("search-help"), ui.id().with("search-save")];
        let focused = ui.memory(|memory| memory.focused());
        let is_ours = |now: Id| ours.contains(&now) || self.term_keys == Some(now);
        if self.help && self.had_keys && focused.is_some_and(|now| !is_ours(now)) {
            self.help = false;
        }
        self.had_keys = focused.is_some_and(is_ours);
        let select = self.take_keys(ui);

        // The buttons stand inside the field's right end, and the text stops short of them.
        let holding = !text.trim().is_empty();
        let button_at = |from_right: f32| {
            Rect::from_center_size(
                pos2(field.right() - from_right - BUTTON / 2.0, field.center().y),
                vec2(BUTTON, BUTTON),
            )
        };
        let help_button = button_at(4.0);
        let save_button = button_at(4.0 + BUTTON + 2.0);
        // The cross that empties the box, while it holds anything: the Svelte box is a
        // `type="search"` input, whose cross is the web view's own - which is why no
        // Svelte line names it, and why the first native box had none (the first person
        // to run it found it gone).
        let clear_button = button_at(4.0 + 2.0 * (BUTTON + 2.0));
        let text_right = if !text.is_empty() {
            clear_button.left()
        } else {
            help_button.left()
        } - 2.0;

        let painter = ui.painter_at(rect);
        painter.rect_filled(field, R[2], color(palette.field));
        let icon = Rect::from_center_size(
            pos2(field.left() + 9.0 + ICON / 2.0, field.center().y),
            vec2(ICON, ICON),
        );
        Icon::Search.paint(ui, icon, ICON, false, color(palette.text_dim));

        // The field's line, in the middle of the field: egui's text field stands at the
        // top of whatever room it is given.
        let font = fonts::regular(T[2]);
        let line = ui.ctx().fonts_mut(|fonts| fonts.row_height(&font));
        let text_left = field.left() + TEXT_LEFT;
        let edit_rect = Rect::from_min_max(
            pos2(text_left, field.center().y - line / 2.0),
            pos2(text_right.max(text_left), field.center().y + line / 2.0),
        );
        // The magnifier and the room around the line are the field too: a press there
        // puts the keys in it. Under the line itself, which is drawn after and so takes
        // its own presses, to place the caret. It takes the press and not the keyboard:
        // Tab stops at the line, once.
        let around = ui.interact(field, ui.id().with("search-field"), Sense::CLICK);
        let escape = ui.input(|input| input.key_pressed(Key::Escape));

        // Check keyboard navigation for the autocomplete popup before `TextEdit` consumes keys.
        let prev_cursor = egui::TextEdit::load_state(ui.ctx(), id)
            .and_then(|s| s.cursor.char_range())
            .map_or_else(|| text.chars().count(), |r| r.primary.index.into());
        let pre_completions =
            if had_focus && !self.help && self.dismissed_for.as_deref() != Some(text.as_str()) {
                suggest(text, prev_cursor, data.complete)
            } else {
                Completions::default()
            };
        if pre_completions.is_empty() {
            self.complete_idx = None;
        } else if let Some(idx) = self.complete_idx
            && idx >= pre_completions.items.len()
        {
            self.complete_idx = Some(pre_completions.items.len() - 1);
        }
        let mut accepted_by_key: Option<(String, usize)> = None;
        let mut dismissed_complete = false;
        if had_focus && !pre_completions.is_empty() {
            let len = pre_completions.items.len();
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                self.complete_idx = Some(match self.complete_idx {
                    None => 0,
                    Some(i) => (i + 1) % len,
                });
            } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                self.complete_idx = Some(match self.complete_idx {
                    None | Some(0) => len - 1,
                    Some(i) => i - 1,
                });
            } else if ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab)) {
                // Asked before the bare Tab, which `consume_key` finds in this one too. The
                // field claims both while the popup is open, so the way back is walked here.
                ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::Previous));
                ui.ctx().request_repaint();
            } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                let pick = self.complete_idx.unwrap_or(0);
                accepted_by_key = pre_completions.apply(text, pick);
            } else if let Some(pick) = self.complete_idx
                && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
            {
                accepted_by_key = pre_completions.apply(text, pick);
            } else if escape {
                ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                self.dismissed_for = Some(text.clone());
                self.complete_idx = None;
                dismissed_complete = true;
            }
        }
        let claim_tab = self.complete_open && !pre_completions.is_empty();
        let output = ui
            .scope_builder(UiBuilder::new().max_rect(edit_rect), |ui| {
                // Cut at the buttons, and not at the line's own height: a letter's tail
                // hangs under it.
                let room = Rect::from_x_y_ranges(edit_rect.x_range(), field.y_range());
                ui.set_clip_rect(room.intersect(ui.clip_rect()));
                egui::TextEdit::singleline(text)
                    .id(id)
                    // Escape is the field's own key while the keys are in it. Left to
                    // egui it takes the focus away at the start of the frame, before
                    // anything is drawn, and the box could not tell that it had had it.
                    // The arrows are the field's too: they move the caret. A filter
                    // built from the default leaves them to egui, which walks the
                    // keyboard to the button beside the box with them, and what is
                    // typed next is typed nowhere.
                    .event_filter(EventFilter {
                        escape: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        tab: claim_tab,
                    })
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO)
                    .font(font)
                    .text_color(color(palette.text))
                    .hint_text(egui::RichText::new(PLACEHOLDER).color(color(palette.text_dim)))
                    .desired_width(edit_rect.width())
                    .show(ui)
            })
            .inner;
        output
            .response
            .widget_info(|| WidgetInfo::text_edit(true, "", text.as_str(), FIELD_LABEL));
        if output.response.changed() {
            self.dismissed_for = None;
            self.complete_idx = None;
            actions.push(SearchAction::Typed);
        }
        if let Some((completed, cursor)) = accepted_by_key {
            *text = completed;
            self.dismissed_for = None;
            self.complete_idx = None;
            actions.push(SearchAction::Typed);
            ui.memory_mut(|memory| memory.request_focus(id));
            let mut state = output.state.clone();
            state
                .cursor
                .set_char_range(Some(CCursorRange::one(CCursor::new(cursor))));
            state.store(ui.ctx(), id);
        }
        if select {
            // Ctrl+F and `/`: the caret in the box with what it holds selected, so that
            // typing replaces the last search and an arrow key keeps it to refine.
            output.response.request_focus();
            let mut state = output.state.clone();
            let end = CCursor::new(text.chars().count());
            state
                .cursor
                .set_char_range(Some(CCursorRange::two(CCursor::new(0), end)));
            state.store(ui.ctx(), id);
        }

        // Escape closes the nearest thing: the panel first, and the search stays. Then it
        // clears the box - when there is something to clear. An empty box outside a
        // search has nothing: clearing sends the empty query, which is All photos, and
        // would throw the user out of Starred with a key that cleared nothing. There the
        // key only leaves the box, which egui's field does by itself.
        if !dismissed_complete {
            if escape && (self.help || had_focus) {
                // The key is the box's, and nothing drawn after it hears it: the grid would
                // take it for its own, and clear the selection with the key that left the box.
                ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
            }
            if escape && self.help {
                self.help = false;
            } else if escape && had_focus && (!text.is_empty() || data.in_search) {
                text.clear();
                self.dismissed_for = None;
                self.complete_idx = None;
                actions.push(SearchAction::Clear);
            } else if escape && had_focus {
                // Nothing to clear: the second Escape of two, or a box opened by mistake.
                // The way out of it without the mouse.
                ui.memory_mut(|memory| memory.surrender_focus(id));
            }
        }
        // Enter moves on to the results, where the arrow keys are, and the panel goes
        // with the box: left open it lay over the photos.
        if had_focus
            && output.response.lost_focus()
            && ui.input(|input| input.key_pressed(Key::Enter))
        {
            self.help = false;
        }
        if around.clicked() {
            output.response.request_focus();
        }

        if ui.memory(|memory| memory.has_focus(id)) {
            painter.rect_stroke(
                field,
                R[2],
                Stroke::new(2.0, color(palette.accent)),
                StrokeKind::Inside,
            );
        }

        // The cross: the box emptied and the empty search made at once, as Escape does,
        // with the keys left in the box. No stop of the Tab key, as a web view's is not:
        // Escape is the keyboard's way to the same.
        if !text.is_empty() {
            let response = (ui.interact(clear_button, ui.id().with("search-clear"), Sense::CLICK))
                .on_hover_text(CLEAR_LABEL);
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, CLEAR_LABEL));
            if response.hovered() {
                ui.painter()
                    .rect_filled(clear_button, R[1], color(palette.hover));
            }
            let tint = if response.hovered() {
                palette.text
            } else {
                palette.text_dim
            };
            Icon::X.paint(ui, clear_button, ICON, false, color(tint));
            if response.clicked() {
                text.clear();
                actions.push(SearchAction::Clear);
                ui.memory_mut(|memory| memory.request_focus(id));
            }
        }

        // What the box understands.
        if small_button(
            ui,
            help_button,
            "search-help",
            HELP_LABEL,
            Icon::CircleHelp,
            Look::of(self.help),
            palette,
        ) {
            self.help = !self.help;
        }
        // The bookmark, while there is something to save. Filled and taking no press once
        // saved: a saved search is removed from the sidebar, which asks first, so there is
        // no one-click undo of a thing the sidebar guards.
        if holding {
            let label = match data.saved_as {
                Some(name) => format!("Saved as “{name}”"),
                None => "Save this search".to_owned(),
            };
            let look = Look {
                filled: data.saved_as.is_some(),
                enabled: data.can_save,
                lit: false,
            };
            if small_button(
                ui,
                save_button,
                "search-save",
                &label,
                Icon::Bookmark,
                look,
                palette,
            ) {
                actions.push(SearchAction::Save);
            }
        }

        if self.help {
            // A press anywhere but the box and its panel closes the panel, as leaving a
            // menu does.
            let pressed = ui.input(|input| {
                (input.pointer.any_pressed())
                    .then(|| input.pointer.interact_pos())
                    .flatten()
            });
            let inside =
                |at| field.contains(at) || self.panel.is_some_and(|panel| panel.contains(at));
            if pressed.is_some_and(|at| !inside(at)) {
                self.help = false;
            }
        }
        if self.help {
            self.complete_open = false;
            self.complete_panel = None;
            if let Some(term) = self.panel(ui, field, palette) {
                // A term clicked goes into the box as though it had been typed there.
                // Then the caret, after it: a prefix like `camera:` is half a term, and
                // the rest is the user's to type.
                *text = insert_term(text, term);
                self.help = false;
                self.dismissed_for = None;
                self.complete_idx = None;
                actions.push(SearchAction::Typed);
                ui.memory_mut(|memory| memory.request_focus(id));
                let mut state = output.state;
                let end = CCursor::new(text.chars().count());
                state.cursor.set_char_range(Some(CCursorRange::one(end)));
                state.store(ui.ctx(), id);
            }
        } else {
            self.panel = None;
            self.term_keys = None;

            // Without the keyboard the popup stays only for a click on one of its rows, which
            // takes the focus off the box before the row hears it. Not for a pointer that
            // rests there: Enter leaves the box, and the popup lay over the photos.
            let in_complete = self.complete_panel.is_some_and(|panel| {
                ui.input(|i| {
                    (i.pointer.any_down() || i.pointer.any_released())
                        && i.pointer.interact_pos().is_some_and(|p| panel.contains(p))
                })
            });
            let has_focus = ui.memory(|m| m.has_focus(id));
            let active = (has_focus || (self.complete_open && in_complete))
                && self.dismissed_for.as_deref() != Some(text.as_str());
            let cursor = output
                .state
                .cursor
                .char_range()
                .map_or_else(|| text.chars().count(), |r| r.primary.index.into());
            let completions = if active {
                suggest(text, cursor, data.complete)
            } else {
                Completions::default()
            };
            if !completions.is_empty() {
                let pressed_outside = ui.input(|i| {
                    (i.pointer.any_pressed())
                        .then(|| i.pointer.interact_pos())
                        .flatten()
                        .is_some_and(|at| {
                            !field.contains(at)
                                && !self.complete_panel.is_some_and(|p| p.contains(at))
                        })
                });
                if pressed_outside {
                    self.dismissed_for = Some(text.clone());
                    self.complete_open = false;
                    self.complete_panel = None;
                    self.complete_idx = None;
                } else {
                    self.complete_open = true;
                    if let Some(pick) = self.complete_panel(ui, field, &completions, palette)
                        && let Some((completed, new_cursor)) = completions.apply(text, pick)
                    {
                        *text = completed;
                        self.dismissed_for = None;
                        self.complete_idx = None;
                        actions.push(SearchAction::Typed);
                        ui.memory_mut(|memory| memory.request_focus(id));
                        let mut state = output.state;
                        state
                            .cursor
                            .set_char_range(Some(CCursorRange::one(CCursor::new(new_cursor))));
                        state.store(ui.ctx(), id);
                    }
                }
            } else {
                self.complete_open = false;
                self.complete_panel = None;
                self.complete_idx = None;
            }
        }
        actions
    }

    /// Reads the keys that are the box's wherever the keyboard is, and keeps the slash
    /// that opened the box from being typed into it. Answers whether the box is to take
    /// the keyboard with its text selected.
    fn take_keys(&mut self, ui: &egui::Ui) -> bool {
        let typing = ui.ctx().text_edit_focused();
        let (mut find, mut slash, mut let_go) = (false, false, false);
        ui.input(|input| {
            for event in &input.events {
                match event {
                    Event::Key {
                        key: Key::F,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } if modifiers.command && !modifiers.shift && !modifiers.alt => {
                        find = true;
                    }
                    // Not with Ctrl or Alt, which make it another key. Shift is how some
                    // keyboards reach it at all. A repeat counts: egui calls a press a
                    // repeat when it believes the key is down already, which it does
                    // for as long as it has seen no release under the same name - and
                    // while the box has the keys a slash is a character anyway.
                    Event::Key {
                        key: Key::Slash,
                        pressed: true,
                        modifiers,
                        ..
                    } if !modifiers.command && !modifiers.ctrl && !modifiers.alt => {
                        slash = true;
                    }
                    // The slash is let go of by whatever key comes up. Where it is
                    // reached with Shift, the key that comes up after Shift is the one
                    // under it - `7`, on a German keyboard - and a slash waited for by
                    // name was held for good. And by the window being left: the release
                    // then goes to another window.
                    Event::Key { pressed: false, .. } | Event::WindowFocused(false) => {
                        let_go = true;
                    }
                    _ => {}
                }
            }
        });
        // In a text field a slash is a slash.
        let slash = slash && !typing;
        if let_go {
            self.slash_held = false;
        }
        if slash {
            self.slash_held = true;
        }
        if self.slash_held {
            ui.input_mut(|input| {
                (input.events).retain(|event| !matches!(event, Event::Text(typed) if typed == "/"));
            });
        }
        find || slash
    }

    /// The panel under the box. Answers the term that was clicked.
    fn panel(&mut self, ui: &egui::Ui, field: Rect, palette: &Palette) -> Option<&'static str> {
        let window = ui.ctx().content_rect();
        let width = PANEL_WIDTH.min(window.width() - 2.0 * S[1]).max(0.0);
        // Never taller than the window under the top bar: it scrolls instead.
        let tallest = (window.height() - 64.0).max(0.0);
        let mut picked = None;
        let mut keyed = None;
        let shown = egui::Area::new(Id::new("search-help-panel"))
            .order(Order::Foreground)
            .fixed_pos(pos2(field.left(), field.bottom() + S[1]))
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(color(palette.raised))
                    .stroke(Stroke::new(1.0, color(palette.line)))
                    .corner_radius(R[3])
                    .shadow(Shadow {
                        offset: [SHADOW_MENU.x as i8, SHADOW_MENU.y as i8],
                        blur: SHADOW_MENU.blur as u8,
                        spread: 0,
                        color: color(SHADOW_MENU.ink),
                    })
                    .inner_margin(egui::Margin::symmetric(S[3] as i8, S[2] as i8))
                    .show(ui, |ui| {
                        // How tall it may be, said every frame. An area starts at egui's
                        // own default size, four hundred points tall, and keeps what it
                        // was first given: what scrolls inside it never asks for more, so
                        // the panel was cut there, and one opened in a short window
                        // stayed that short in a tall one.
                        ui.set_max_height((tallest - 2.0 * S[2]).max(0.0));
                        ui.set_width(width - 2.0 * S[3]);
                        egui::ScrollArea::vertical()
                            .max_height((tallest - 2.0 * S[2]).max(0.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(LEAD)
                                        .size(T[2])
                                        .color(color(palette.text_dim)),
                                );
                                ui.add_space(S[2]);
                                ui.columns(2, |columns| {
                                    let (left, right) =
                                        SEARCH_HELP.split_at(LEFT_GROUPS.min(SEARCH_HELP.len()));
                                    for (column, groups) in columns.iter_mut().zip([left, right]) {
                                        for group in groups {
                                            if let Some(term) =
                                                self::group(column, group, palette, &mut keyed)
                                            {
                                                picked = Some(term);
                                            }
                                        }
                                    }
                                });
                            });
                    });
            });
        self.panel = Some(shown.response.rect);
        self.term_keys = keyed;
        picked
    }

    /// The autocomplete popup directly under the search box. Answers the row index clicked.
    fn complete_panel(
        &mut self,
        ui: &mut egui::Ui,
        field: Rect,
        completions: &Completions,
        palette: &Palette,
    ) -> Option<usize> {
        let width = field.width().max(260.0);
        let row_h = 28.0;
        let mut picked = None;
        let shown = egui::Area::new(Id::new("search-complete-panel"))
            .order(Order::Foreground)
            .fade_in(false)
            .fixed_pos(pos2(field.left(), field.bottom() + 4.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(color(palette.raised))
                    .stroke(Stroke::new(1.0, color(palette.line)))
                    .corner_radius(R[2])
                    .shadow(Shadow {
                        offset: [SHADOW_MENU.x as i8, SHADOW_MENU.y as i8],
                        blur: SHADOW_MENU.blur as u8,
                        spread: 0,
                        color: color(SHADOW_MENU.ink),
                    })
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        let inner_w = width - 8.0;
                        let total_h = row_h * completions.items.len() as f32;
                        let (area, _) =
                            ui.allocate_exact_size(vec2(inner_w, total_h), Sense::hover());
                        let painter = ui.painter().clone();
                        let label_font = fonts::regular(T[2]);
                        let detail_font = fonts::regular(T[1]);
                        for (index, item) in completions.items.iter().enumerate() {
                            let row = Rect::from_min_size(
                                pos2(area.left(), area.top() + row_h * index as f32),
                                vec2(inner_w, row_h),
                            );
                            let response = ui.interact(
                                row,
                                Id::new(("search-complete-row", index, &item.replacement)),
                                Sense::click(),
                            );
                            response.widget_info(|| {
                                WidgetInfo::labeled(WidgetType::Button, true, &item.label)
                            });
                            let selected = self.complete_idx == Some(index);
                            if selected {
                                painter.rect_filled(row, R[1], color(palette.accent_soft));
                            } else if response.hovered() {
                                painter.rect_filled(row, R[1], color(palette.hover));
                            }
                            let detail_w = if let Some(detail) = &item.detail {
                                let galley = painter.layout_no_wrap(
                                    detail.clone(),
                                    detail_font.clone(),
                                    color(palette.text_dim),
                                );
                                let max_detail = (inner_w * 0.45).max(40.0);
                                let w = galley.size().x.min(max_detail);
                                let left = row.right() - S[1] - w;
                                paint_line(
                                    ui,
                                    &painter,
                                    (left, row.center().y),
                                    w,
                                    detail,
                                    detail_font.clone(),
                                    color(palette.text_dim),
                                );
                                w + S[1]
                            } else {
                                0.0
                            };
                            let label_left = row.left() + S[1];
                            let label_room = (row.right() - S[1] - detail_w - label_left).max(20.0);
                            paint_line(
                                ui,
                                &painter,
                                (label_left, row.center().y),
                                label_room,
                                &item.label,
                                label_font.clone(),
                                color(palette.text),
                            );
                            if response.clicked() {
                                picked = Some(index);
                            }
                        }
                    });
            });
        self.complete_panel = Some(shown.response.rect);
        picked
    }
}

/// One group of the panel: its title, and a row to each entry - what is typed, set apart
/// as a key cap is, and what it finds. Answers the term that was clicked.
/// `keyed` is told the term that has the keyboard.
fn group(
    ui: &mut egui::Ui,
    group: &HelpGroup,
    palette: &Palette,
    keyed: &mut Option<Id>,
) -> Option<&'static str> {
    let mut picked = None;
    ui.label(
        egui::RichText::new(group.title)
            .font(fonts::semibold(ui.ctx(), T[2]))
            .color(color(palette.text)),
    );
    let does_width = (ui.available_width() - TERM_COLUMN - S[1]).max(0.0);
    egui::Grid::new(("search-help", group.title))
        .num_columns(2)
        .min_col_width(TERM_COLUMN)
        .max_col_width(does_width)
        .spacing(vec2(S[1], S[0]))
        .show(ui, |ui| {
            for entry in group.entries {
                let cap = egui::RichText::new(entry.text)
                    .size(T[1])
                    .color(color(palette.text));
                if entry.insert {
                    // A term is a button, and says so under the pointer.
                    let button = egui::Button::new(cap)
                        .fill(color(palette.field))
                        .stroke(Stroke::new(1.0, color(palette.line)))
                        .corner_radius(R[1]);
                    let response = ui.add(button);
                    if response.has_focus() {
                        *keyed = Some(response.id);
                    }
                    if response.clicked() {
                        picked = Some(entry.text);
                    }
                } else {
                    // A sample is the same words without the invitation: the user's own
                    // word, phrase or date is what belongs in the box.
                    ui.label(cap);
                }
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(entry.does)
                            .size(T[1])
                            .color(color(palette.text_dim)),
                    )
                    .wrap(),
                );
                ui.end_row();
            }
        });
    ui.add_space(S[2]);
    picked
}

/// How a small button of the field is drawn.
#[derive(Clone, Copy)]
struct Look {
    /// Its icon filled, in the accent colour: the search is saved.
    filled: bool,
    enabled: bool,
    /// Drawn as under the pointer whether it is or not: its panel is open.
    lit: bool,
}

impl Look {
    fn of(open: bool) -> Self {
        Self {
            filled: false,
            enabled: true,
            lit: open,
        }
    }
}

/// A button inside the field. Answers whether it was pressed, which one that is not
/// enabled never is.
fn small_button(
    ui: &egui::Ui,
    rect: Rect,
    name: &str,
    label: &str,
    icon: Icon,
    look: Look,
    palette: &Palette,
) -> bool {
    let sense = if look.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui
        .interact(rect, ui.id().with(name), sense)
        .on_hover_text(label);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, look.enabled, label));
    let lit = look.lit || (look.enabled && response.hovered());
    if lit {
        ui.painter().rect_filled(rect, R[1], color(palette.hover));
    }
    let tint = if look.filled {
        palette.accent
    } else if lit {
        palette.text
    } else {
        palette.text_dim
    };
    icon.paint(ui, rect, ICON, look.filled, color(tint));
    look.enabled && response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Modifiers, PointerButton, Pos2, RawInput};

    /// The bar's room, as the shell gives it: right of the toggle, in a bar 46 points tall.
    const ROOM: Rect = Rect {
        min: pos2(46.0, 0.0),
        max: pos2(1234.0, 45.0),
    };
    const HELP: Pos2 = pos2(46.0 + FIELD_WIDTH - 4.0 - BUTTON / 2.0, 22.5);
    const SAVE: Pos2 = pos2(46.0 + FIELD_WIDTH - 4.0 - BUTTON - 2.0 - BUTTON / 2.0, 22.5);
    const CLEAR: Pos2 = pos2(
        46.0 + FIELD_WIDTH - 4.0 - 2.0 * (BUTTON + 2.0) - BUTTON / 2.0,
        22.5,
    );

    fn each_shape(shape: &egui::Shape, visit: &mut impl FnMut(&egui::Shape)) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| each_shape(shape, visit)),
            egui::Shape::Noop => {}
            other => visit(other),
        }
    }

    /// The search bar in a window of its own, a frame at a time.
    struct Fixture {
        ctx: egui::Context,
        bar: SearchBar,
        text: String,
        saved_as: Option<String>,
        can_save: bool,
        in_search: bool,
        /// Another text field, under the bar, with the keyboard: a name being typed.
        other: Option<String>,
        /// A button after the bar, for the Tab key to walk to.
        after: bool,
        size: egui::Vec2,
        time: f64,
        /// Every text the last frame drew, with where.
        texts: Vec<(String, Rect)>,
    }

    impl Fixture {
        fn new(text: &str) -> Self {
            Self {
                ctx: egui::Context::default(),
                bar: SearchBar::default(),
                text: text.to_owned(),
                saved_as: None,
                can_save: true,
                in_search: false,
                other: None,
                after: false,
                size: vec2(1280.0, 800.0),
                time: 0.0,
                texts: Vec::new(),
            }
        }

        fn frame(&mut self, events: Vec<Event>) -> Vec<SearchAction> {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            self.time += 1.0 / 60.0;
            let data = SearchBarData {
                saved_as: self.saved_as.as_deref(),
                can_save: self.can_save,
                in_search: self.in_search,
                complete: CompleteSources::default(),
            };
            let (bar, text, other) = (&mut self.bar, &mut self.text, &mut self.other);
            let after = self.after;
            let mut actions = Vec::new();
            let mut full = self.ctx.run_ui(input, |ui| {
                crate::icons::install(ui.ctx());
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        actions = bar.show(ui, ROOM, text, &data);
                        if after {
                            let at = Rect::from_min_size(pos2(600.0, 300.0), vec2(80.0, 24.0));
                            ui.put(at, egui::Button::new("After"));
                        }
                        if let Some(typed) = other {
                            let at = Rect::from_min_size(pos2(400.0, 300.0), vec2(200.0, 24.0));
                            ui.put(at, egui::TextEdit::singleline(typed))
                                .request_focus();
                        }
                    });
            });
            full.textures_delta.clear();
            self.texts.clear();
            for clipped in &full.shapes {
                each_shape(&clipped.shape, &mut |shape| {
                    if let egui::Shape::Text(text) = shape {
                        self.texts
                            .push((text.galley.text().to_owned(), text.visual_bounding_rect()));
                    }
                });
            }
            actions
        }

        fn key_with(
            &mut self,
            key: Key,
            modifiers: Modifiers,
            typed: Option<&str>,
        ) -> Vec<SearchAction> {
            let mut events = vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }];
            events.extend(typed.map(|typed| Event::Text(typed.to_owned())));
            self.frame(events)
        }

        fn key(&mut self, key: Key) -> Vec<SearchAction> {
            let actions = self.key_with(key, Modifiers::NONE, None);
            self.key_up(key);
            actions
        }

        fn key_up(&mut self, key: Key) {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }

        fn typed(&mut self, text: &str) -> Vec<SearchAction> {
            self.frame(vec![Event::Text(text.to_owned())])
        }

        fn click(&mut self, at: Pos2) -> Vec<SearchAction> {
            let button = |pressed| Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let mut actions = self.frame(vec![Event::PointerMoved(at)]);
            actions.extend(self.frame(vec![button(true)]));
            actions.extend(self.frame(vec![button(false)]));
            actions
        }

        /// Ctrl+F, and the frame after it.
        fn find(&mut self) {
            self.key_with(Key::F, Modifiers::COMMAND, None);
            self.key_up(Key::F);
        }

        fn focused(&self) -> bool {
            self.ctx.memory(|memory| memory.has_focus(field_id()))
        }

        /// The characters selected in the field, as `(from, to)`.
        fn selection(&self) -> Option<(usize, usize)> {
            let state = egui::TextEdit::load_state(&self.ctx, field_id())?;
            let range = state.cursor.char_range()?;
            let [from, to] = range.sorted_cursors();
            Some((from.index.0, to.index.0))
        }

        fn drew(&self, text: &str) -> Option<Rect> {
            (self.texts.iter())
                .find(|(drawn, _)| drawn == text)
                .map(|(_, place)| *place)
        }

        /// Opens the panel and draws it until it stands still: a new area is laid out a
        /// frame before it shows, and its grids find their columns in the frames after.
        fn open_help(&mut self) {
            self.click(HELP);
            for _ in 0..4 {
                self.frame(Vec::new());
            }
            assert!(self.bar.help_open());
        }
    }

    #[test]
    fn the_empty_box_says_what_it_is_for_and_a_box_with_text_does_not() {
        let mut f = Fixture::new("");
        f.frame(Vec::new());
        let hint = f.drew(PLACEHOLDER).expect("the placeholder is drawn");
        assert!(hint.left() >= 46.0 + TEXT_LEFT - 2.0 && hint.right() < 46.0 + FIELD_WIDTH);
        // In the middle of the field, not at its top.
        assert!((hint.center().y - 22.5).abs() < 2.5, "{hint:?}");
        f.text = "lake".to_owned();
        f.frame(Vec::new());
        assert!(f.drew(PLACEHOLDER).is_none());
        let typed = f.drew("lake").expect("the text is drawn");
        assert!((typed.center().y - 22.5).abs() < 2.5, "{typed:?}");
    }

    #[test]
    fn typing_in_the_box_changes_its_text_and_asks_for_the_search() {
        let mut f = Fixture::new("");
        f.find();
        assert!(f.focused());
        assert_eq!(f.typed("la"), [SearchAction::Typed]);
        assert_eq!(f.typed("ke"), [SearchAction::Typed]);
        assert_eq!(f.text, "lake");
        // A frame in which nothing is typed asks for nothing.
        assert_eq!(f.frame(Vec::new()), []);
    }

    // The search is already on its way - it runs as it is typed - so Enter only moves on
    // to its results, where the arrow keys are.
    #[test]
    fn enter_leaves_the_box_and_asks_for_nothing() {
        let mut f = Fixture::new("");
        f.find();
        f.typed("lake");
        assert_eq!(f.key(Key::Enter), []);
        assert!(!f.focused());
        assert_eq!(f.text, "lake");
    }

    #[test]
    fn escape_clears_a_box_that_holds_something_and_stays_in_it() {
        let mut f = Fixture::new("lake");
        f.find();
        assert_eq!(f.key(Key::Escape), [SearchAction::Clear]);
        assert_eq!(f.text, "");
        assert!(f.focused(), "the box is still where the keys go");
        // And typing goes on from there.
        f.typed("pond");
        assert_eq!(f.text, "pond");
    }

    // The box was emptied by a view switch and the user came back to a search by its row:
    // the box may be empty while the grid is a search. Escape still leaves the search.
    #[test]
    fn escape_in_an_empty_box_inside_a_search_clears_the_search() {
        let mut f = Fixture::new("");
        f.in_search = true;
        f.find();
        assert_eq!(f.key(Key::Escape), [SearchAction::Clear]);
    }

    // Clearing sends the empty query, which is All photos: from Starred, a key that
    // cleared nothing would throw the user out of the view. It only leaves the box.
    #[test]
    fn escape_in_an_empty_box_outside_a_search_clears_nothing_and_leaves_the_box() {
        let mut f = Fixture::new("");
        f.find();
        assert!(f.focused());
        assert_eq!(f.key(Key::Escape), []);
        assert!(!f.focused());
    }

    #[test]
    fn ctrl_f_puts_the_keys_in_the_box_with_what_it_holds_selected() {
        let mut f = Fixture::new("lake");
        f.frame(Vec::new());
        assert!(!f.focused());
        f.find();
        assert!(f.focused());
        assert_eq!(f.selection(), Some((0, 4)));
        // So typing replaces the last search.
        f.typed("pond");
        assert_eq!(f.text, "pond");
        // With Shift beside it, it is another chord.
        let mut f = Fixture::new("lake");
        f.key_with(Key::F, Modifiers::COMMAND | Modifiers::SHIFT, None);
        f.frame(Vec::new());
        assert!(!f.focused());
    }

    // The key was pressed to get to the box, not to search for a slash - and held, it
    // repeats.
    #[test]
    fn a_slash_puts_the_keys_in_the_box_and_is_not_typed_however_long_it_is_held() {
        let mut f = Fixture::new("lake");
        f.frame(Vec::new());
        assert_eq!(f.key_with(Key::Slash, Modifiers::NONE, Some("/")), []);
        assert!(f.focused());
        assert_eq!(f.selection(), Some((0, 4)));
        for _ in 0..5 {
            // egui works out for itself that a key going down again is a repeat.
            assert_eq!(f.key_with(Key::Slash, Modifiers::NONE, Some("/")), []);
        }
        assert_eq!(f.text, "lake");
        // Let go, a slash is a character again: a date, a path.
        f.key_up(Key::Slash);
        f.key(Key::End);
        assert_eq!(
            f.key_with(Key::Slash, Modifiers::NONE, Some("/")),
            [SearchAction::Typed]
        );
        assert_eq!(f.text, "lake/");
    }

    #[test]
    fn a_slash_typed_into_another_field_is_that_fields() {
        let mut f = Fixture::new("");
        f.other = Some("2024".to_owned());
        f.frame(Vec::new());
        f.frame(Vec::new());
        f.key_with(Key::Slash, Modifiers::NONE, Some("/"));
        f.key_up(Key::Slash);
        assert!(!f.focused());
        assert_eq!(f.other.as_deref(), Some("2024/"));
        assert_eq!(f.text, "");
        // And with Ctrl it is another key altogether.
        let mut f = Fixture::new("");
        f.frame(Vec::new());
        f.key_with(Key::Slash, Modifiers::CTRL, None);
        f.frame(Vec::new());
        assert!(!f.focused());
    }

    #[test]
    fn the_help_lists_the_grammar_under_the_box() {
        let mut f = Fixture::new("");
        f.frame(Vec::new());
        assert!(f.drew(LEAD).is_none());
        f.open_help();
        let lead = f.drew(LEAD).expect("the panel is drawn");
        assert!(lead.top() > 22.5 + FIELD_HEIGHT / 2.0, "under the box");
        for group in SEARCH_HELP {
            assert!(f.drew(group.title).is_some(), "{}", group.title);
            for entry in group.entries {
                assert!(f.drew(entry.text).is_some(), "{}", entry.text);
            }
        }
        // Two columns: the fourth group stands beside the first, not under the third.
        let (first, fourth) = (f.drew("Words").unwrap(), f.drew("What it is").unwrap());
        assert!(fourth.left() > first.left() + 200.0);
        assert!((fourth.top() - first.top()).abs() < 2.0);
        // The button closes it again.
        f.click(HELP);
        f.frame(Vec::new());
        assert!(!f.bar.help_open());
        assert!(f.drew(LEAD).is_none());
    }

    #[test]
    fn a_term_clicked_goes_into_the_box_as_though_typed_and_closes_the_panel() {
        let mut f = Fixture::new("lisbon");
        // The caret is somewhere of the user's choosing: here, the whole word selected.
        f.find();
        assert_eq!(f.selection(), Some((0, 6)));
        f.open_help();
        let term = f.drew("is:starred").unwrap().center();
        assert_eq!(f.click(term), [SearchAction::Typed]);
        assert_eq!(f.text, "lisbon is:starred");
        assert!(!f.bar.help_open());
        // The caret after it, in the box: a prefix is half a term, and the rest is typed.
        f.frame(Vec::new());
        assert!(f.focused());
        assert_eq!(f.selection(), Some((17, 17)));

        // A phrase left open is closed first, or the term would be read as part of it.
        let mut f = Fixture::new("\"summer hike");
        f.frame(Vec::new());
        f.open_help();
        let term = f.drew("camera:").unwrap().center();
        f.click(term);
        assert_eq!(f.text, "\"summer hike\" camera:");
    }

    // A word, a phrase, a date: the user's own is what belongs in the box.
    #[test]
    fn an_example_is_not_a_button() {
        let mut f = Fixture::new("");
        f.frame(Vec::new());
        f.open_help();
        let sample = f.drew("lisbon tram").unwrap().center();
        assert_eq!(f.click(sample), []);
        assert_eq!(f.text, "");
        assert!(f.bar.help_open(), "a press inside the panel leaves it open");
    }

    #[test]
    fn a_press_outside_the_box_and_its_panel_closes_the_panel() {
        let mut f = Fixture::new("");
        f.frame(Vec::new());
        f.open_help();
        // In the box itself it stays: the user is typing beside it.
        f.click(pos2(120.0, 22.5));
        assert!(f.bar.help_open());
        f.click(pos2(1200.0, 780.0));
        assert!(!f.bar.help_open());
    }

    // The keyboard taken out of the box and its buttons by Tab closes the panel, as a
    // press elsewhere does; to the panel's own button it stays.
    #[test]
    fn the_keyboard_walking_out_of_the_box_closes_the_panel() {
        let mut f = Fixture::new("");
        f.after = true;
        f.find();
        f.open_help();
        f.find();
        assert!(f.bar.help_open());
        // Through the panel's own button and its terms it stays; at the button after
        // the box it closes.
        let mut walked = 0;
        while f.bar.help_open() {
            f.key(Key::Tab);
            f.frame(Vec::new());
            walked += 1;
            assert!(walked < 200, "the Tab key never left the panel");
        }
        assert!(walked > 3, "closed after {walked}, among its own terms");
        let focused = f
            .ctx
            .memory(|memory| memory.focused())
            .expect("the keyboard is somewhere");
        let at = f.ctx.read_response(focused).expect("drawn").rect;
        assert_eq!(at.min, pos2(600.0, 300.0), "on the button after the box");
    }

    // Escape closes the nearest thing: the panel, and the search stays.
    #[test]
    fn escape_with_the_panel_open_closes_the_panel_and_nothing_else() {
        let mut f = Fixture::new("lake");
        f.find();
        f.open_help();
        f.find();
        assert_eq!(f.key(Key::Escape), []);
        assert!(!f.bar.help_open());
        assert_eq!(f.text, "lake");
        assert!(f.focused(), "the keys are still the box's");
        // The second Escape is the box's.
        f.find();
        assert_eq!(f.key(Key::Escape), [SearchAction::Clear]);
    }

    // A box that holds something has a cross that empties it and makes the empty search
    // at once, as Escape does, the keys left in the box: the web view's own, which the
    // Svelte box had by being a `type="search"` input, and the first native box had not.
    #[test]
    fn the_cross_empties_the_box_and_makes_the_empty_search() {
        let mut f = Fixture::new("");
        f.frame(Vec::new());
        assert_eq!(f.click(CLEAR), [], "no cross over an empty box");
        f.text = "lake 2024".to_owned();
        assert_eq!(f.click(CLEAR), [SearchAction::Clear]);
        assert_eq!(f.text, "");
        assert!(f.focused(), "the keys are the box's");
        f.typed("pond");
        assert_eq!(f.text, "pond");
    }

    #[test]
    fn the_bookmark_is_there_with_a_search_and_saves_it_once() {
        let mut f = Fixture::new("");
        f.frame(Vec::new());
        assert_eq!(f.click(SAVE), [], "nothing to save in an empty box");
        f.text = "  ".to_owned();
        assert_eq!(f.click(SAVE), [], "nor in one of spaces");
        f.text = "lake 2024".to_owned();
        assert_eq!(f.click(SAVE), [SearchAction::Save]);
        // Saved: filled, and it takes no press - a saved search is removed in the sidebar.
        f.saved_as = Some("lake 2024".to_owned());
        f.can_save = false;
        assert_eq!(f.click(SAVE), []);
    }

    /// `/` on a keyboard that reaches it with Shift: German, Nordic, Spanish, Italian.
    fn slash_with_shift(f: &mut Fixture) -> Vec<SearchAction> {
        f.key_with(Key::Slash, Modifiers::SHIFT, Some("/"))
    }

    // On such a keyboard `/` is Shift+7. Pressed, the key is `/`; let go after Shift has
    // come up, the key that comes up is `7` - and a slash waited for by name was held for
    // good: every `/` typed in the box was swallowed, `f/1.8` among them, and egui, which
    // still had the slash down, called every later press of it a repeat.
    #[test]
    fn a_slash_reached_with_shift_is_let_go_of_by_whatever_key_comes_up() {
        let mut f = Fixture::new("lake");
        f.frame(Vec::new());
        assert_eq!(slash_with_shift(&mut f), []);
        assert!(f.focused());
        f.key_up(Key::Num7);
        f.key(Key::End);
        f.typed(" f");
        assert_eq!(slash_with_shift(&mut f), [SearchAction::Typed]);
        f.key_up(Key::Num7);
        f.typed("1.8");
        assert_eq!(f.text, "lake f/1.8");
        // And the same key asks for the box again once it has been left.
        f.key(Key::Enter);
        assert!(!f.focused());
        slash_with_shift(&mut f);
        f.key_up(Key::Num7);
        assert!(f.focused());
        assert_eq!(f.text, "lake f/1.8", "and types nothing as it does");
    }

    // The window loses the focus while the slash is down: its release never arrives.
    #[test]
    fn a_slash_is_let_go_of_when_the_window_is_left() {
        let mut f = Fixture::new("lake");
        f.frame(Vec::new());
        f.key_with(Key::Slash, Modifiers::NONE, Some("/"));
        assert!(f.focused());
        f.frame(vec![Event::WindowFocused(false)]);
        f.frame(vec![Event::WindowFocused(true)]);
        // Back in the window, with no key let go since: the slash typed now is a
        // character, in place of the text that Ctrl+F or `/` left selected.
        assert!(f.focused());
        f.key_with(Key::Slash, Modifiers::NONE, Some("/"));
        assert_eq!(f.text, "/");
    }

    // The magnifier and the room around the line are the field too: in the Svelte UI
    // the whole of it is the input.
    #[test]
    fn a_press_anywhere_in_the_field_puts_the_keys_in_it() {
        for at in [pos2(55.0, 22.5), pos2(150.0, 9.5), pos2(150.0, 36.0)] {
            let mut f = Fixture::new("lake");
            f.frame(Vec::new());
            f.click(at);
            f.frame(Vec::new());
            assert!(f.focused(), "{at:?}");
        }
        // Beside the field it is not.
        let mut f = Fixture::new("lake");
        f.frame(Vec::new());
        f.click(pos2(46.0 + FIELD_WIDTH + 40.0, 22.5));
        f.frame(Vec::new());
        assert!(!f.focused());
    }

    // Enter moves on to the results, and the panel would lie over them with nothing but
    // the mouse or another key to close it.
    #[test]
    fn enter_closes_the_panel_with_the_box() {
        let mut f = Fixture::new("lake");
        f.frame(Vec::new());
        f.open_help();
        f.find();
        assert!(f.focused() && f.bar.help_open());
        assert_eq!(f.key(Key::Enter), []);
        assert!(!f.focused());
        assert!(!f.bar.help_open());
    }

    // An area keeps the size it was first given. Opened in a short window the panel
    // stayed that short for good, scrolling what a taller window had room for.
    #[test]
    fn the_panel_is_as_tall_as_the_window_it_is_in_lets_it_be() {
        let mut f = Fixture::new("");
        f.size = vec2(1280.0, 400.0);
        f.frame(Vec::new());
        f.open_help();
        let short = f.bar.panel.expect("the panel is drawn").height();
        assert!(short <= 400.0 - 64.0 + 4.0, "{short}");
        f.size = vec2(1280.0, 900.0);
        for _ in 0..4 {
            f.frame(Vec::new());
        }
        let tall = f.bar.panel.unwrap().height();
        assert!(tall > short + 200.0, "{short} then {tall}");
        // Its last entry is in sight without scrolling.
        let last = f.drew("focal:").expect("the last term is drawn");
        assert!(last.bottom() < f.bar.panel.unwrap().bottom());
        // And shorter again when the window is.
        f.size = vec2(1280.0, 400.0);
        for _ in 0..4 {
            f.frame(Vec::new());
        }
        assert!(f.bar.panel.unwrap().height() <= 400.0 - 64.0 + 4.0);
    }
}
