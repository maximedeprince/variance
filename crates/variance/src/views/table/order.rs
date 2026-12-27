//! Order of the keystrokes in data tables. An editor knows that Enter was pressed during the
//! frame, not what was typed before or after it: when a long frame (a heavy recalculation, a
//! slow computer) or a device that types fast (a balance, a barcode reader) brings several
//! keystrokes at once, the next value would stay in the cell that Enter leaves. The events that
//! a frame cannot handle in their order wait for the next one; at normal speed, none does.

use super::closing_step;
use crate::app::App;
use eframe::egui::{self, Event, Key, Modifiers};
use std::mem::{Discriminant, discriminant};
use variance_engine::core::SheetKind;

/// What has the keyboard in the data table on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owner {
    /// The grid, which enters values and moves in the order of the keystrokes.
    Grid,
    /// An editor that opens and cannot take keystrokes yet.
    Opening,
    /// The editor of a cell; `typed` as in [`super::TableUi::edit_typed`].
    Cell { typed: bool },
    /// The editor of a column title.
    Title,
}

/// What an event does. A frame only takes events that do the same thing.
#[derive(Debug, PartialEq)]
enum Action {
    /// Types a character or, in the grid, enters a value or moves to the next cell.
    Type,
    /// Closes the editor: the next event is for the grid.
    Close,
    /// Anything else that a key does; a key held down repeats within the frame.
    Key(Key, Modifiers),
    /// Clipboard or mouse button.
    Other(Discriminant<Event>),
}

/// Takes out of `raw`, for the next frame, the events that this one cannot handle in order.
pub fn keep_order(app: &mut App, ctx: &egui::Context, raw: &mut egui::RawInput) {
    let owner = owner(app, ctx);
    app.ui.table.opening = app.ui.table.opening.saturating_sub(1);
    let mut events = std::mem::take(&mut app.ui.late_events);
    events.extend(raw.events.drain(..).map(|e| (e, raw.modifiers)));
    if let Some(late) = owner.and_then(|o| first_late(events.iter().map(|(e, _)| e), o)) {
        app.ui.late_events = events.split_off(late);
        ctx.request_repaint();
    }
    // Shift and the others are those held with the events of the frame, which may have waited.
    if let Some((_, held)) = events.last() {
        raw.modifiers = *held;
    }
    raw.events = events.into_iter().map(|(e, _)| e).collect();
    // Tab belongs to the grid: egui would give the focus to the first button, which an Enter or
    // a space of the same frame would then click.
    let tab = |e: &Event| matches!(e, Event::Key { key: Key::Tab, pressed: true, .. });
    if owner == Some(Owner::Grid) && raw.events.iter().any(tab) {
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("table_grid")));
    }
}

/// What has the keyboard; `None` when the table does not (dialog, gallery, search field…).
fn owner(app: &App, ctx: &egui::Context) -> Option<Owner> {
    let (id, kind) = app.current()?;
    if kind != SheetKind::Data || app.ui.gallery.is_some() || !app.ui.dialog.is_none() {
        return None;
    }
    let st = &app.ui.table;
    let editing = st.editing.is_some() || st.edit_header.is_some();
    if st.table != Some(id) || !editing {
        return (!crate::app::typing(ctx)).then_some(Owner::Grid);
    }
    Some(if st.opening > 0 {
        Owner::Opening
    } else if st.editing.is_some() {
        Owner::Cell { typed: st.edit_typed }
    } else {
        Owner::Title
    })
}

/// The first event that must wait for another frame, if any, to be handled after the others.
fn first_late<'a>(events: impl Iterator<Item = &'a Event>, owner: Owner) -> Option<usize> {
    let mut actions = events.enumerate().filter_map(|(k, e)| Some((k, action(e, owner)?)));
    let (start, first) = actions.next()?;
    if owner == Owner::Opening {
        return Some(start);
    }
    actions.find(|(_, next)| *next != first || first == Action::Close).map(|(k, _)| k)
}

/// What an event does; `None` when its place among the others does not matter (pointer move,
/// key released…).
fn action(event: &Event, owner: Owner) -> Option<Action> {
    match event {
        Event::Text(_) | Event::Ime(_) => Some(Action::Type),
        Event::Copy | Event::Cut | Event::Paste(_) | Event::PointerButton { .. } => {
            Some(Action::Other(discriminant(event)))
        }
        // In the browser, these keys come with the clipboard event, which must not wait: the
        // clipboard may only be written to at once.
        Event::Key { key: Key::C | Key::X | Key::V, modifiers: m, .. } if m.command => None,
        Event::Key { key, pressed: true, modifiers: m, .. } => {
            let closes = match owner {
                Owner::Grid | Owner::Opening => false,
                Owner::Cell { typed } => {
                    *key == Key::Escape || closing_step(*key, false, typed).is_some()
                }
                Owner::Title => matches!(key, Key::Enter | Key::Tab | Key::Escape),
            };
            Some(if closes {
                Action::Close
            } else if m.ctrl || m.command || m.alt || acts(*key) {
                Action::Key(*key, *m)
            } else {
                Action::Type
            })
        }
        _ => None,
    }
}

/// Whether a key does more than type a character, enter a value or move by one cell.
fn acts(key: Key) -> bool {
    matches!(
        key,
        Key::Backspace
            | Key::Delete
            | Key::End
            | Key::Escape
            | Key::Home
            | Key::Insert
            | Key::PageDown
            | Key::PageUp
    ) || (Key::F1..=Key::F35).contains(&key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
    }

    fn text(s: &str) -> Event {
        Event::Text(s.into())
    }

    /// Number of events that one frame takes.
    fn one_frame(events: &[Event], owner: Owner) -> usize {
        first_late(events.iter(), owner).unwrap_or(events.len())
    }

    #[test]
    fn a_frame_takes_the_keystrokes_it_can_handle_in_order() {
        let none = Modifiers::NONE;
        let run = [text("1"), key(Key::Enter, none), text("2"), key(Key::Tab, none), text("3")];
        assert_eq!(one_frame(&run, Owner::Grid), 5, "the grid enters several values");
        let cell = Owner::Cell { typed: true };
        assert_eq!(one_frame(&run, cell), 1, "the editor gets the text, then the key");
        assert_eq!(one_frame(&run[1..], cell), 1, "nothing after the key that closes it");
        assert_eq!(one_frame(&run[1..], Owner::Title), 1);
        assert_eq!(one_frame(&run, Owner::Opening), 0, "an editor that opens takes nothing");
        // The arrows move inside a text that was not just typed.
        let arrow = [text("1"), key(Key::ArrowLeft, none), text("2")];
        assert_eq!(one_frame(&arrow, Owner::Cell { typed: false }), 3);
        assert_eq!(one_frame(&arrow, cell), 1);
        assert_eq!(one_frame(&[Event::PointerGone], Owner::Opening), 1, "it changes nothing");
    }

    #[test]
    fn a_key_with_an_effect_of_its_own_gets_its_own_frame() {
        let none = Modifiers::NONE;
        let delete = [key(Key::Delete, none), key(Key::Delete, none), key(Key::ArrowDown, none)];
        assert_eq!(one_frame(&delete, Owner::Grid), 2, "held down, it repeats");
        let undo = [text("1"), key(Key::Enter, none), key(Key::Z, Modifiers::COMMAND)];
        assert_eq!(one_frame(&undo, Owner::Grid), 2);
        // Browsers send Ctrl+C as a key and as a clipboard event.
        let copy = [key(Key::C, Modifiers::COMMAND), Event::Copy];
        assert_eq!(one_frame(&copy, Owner::Grid), 2);
        assert_eq!(one_frame(&[Event::Copy, Event::Paste("1".into())], Owner::Grid), 1);
    }
}
