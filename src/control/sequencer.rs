use crate::{core::*, model::App};

/// Key bindings for phrase editor.
pub const KEYMAP_SEQUENCER: &'static [KeyBinding<App>] = keymap!(App {
    [Up,    NONE, "seq_cursor_up",    "move cursor up", |app: &mut App| {
        app.sequencer.note_cursor = app.sequencer.note_cursor.saturating_sub(1);
        Ok(true)
    }],
    [Down,  NONE, "seq_cursor_down",  "move cursor up", |app: &mut App| {
        app.sequencer.note_cursor = app.sequencer.note_cursor + 1;
        Ok(true)
    }],
    [Left,  NONE, "seq_cursor_left",  "move cursor up", |app: &mut App| {
        if app.sequencer.entered {
            app.sequencer.time_cursor = app.sequencer.time_cursor.saturating_sub(1);
        } else {
            app.sequencer.time_start = app.sequencer.time_start.saturating_sub(1);
        }
        Ok(true)
    }],
    [Right, NONE, "seq_cursor_right", "move cursor up", |app: &mut App| {
        if app.sequencer.entered {
            app.sequencer.time_cursor = app.sequencer.time_cursor + 1;
        } else {
            app.sequencer.time_start = app.sequencer.time_start + 1;
        }
        Ok(true)
    }],
    [Char('`'), NONE, "seq_mode_switch", "switch the display mode", |app: &mut App| {
        app.sequencer.mode   = !app.sequencer.mode;
        Ok(true)
    }],
//    [Char('a'), NONE,  "note_add",        "Add note",                 note_add],
//    [Char('z'), NONE,  "note_del",        "Delete note",              note_del],
//    [CapsLock,  NONE,  "advance",         "Toggle auto advance",      nop],
//    [Char('w'), NONE,  "rest",            "Advance by note duration", nop],
});

