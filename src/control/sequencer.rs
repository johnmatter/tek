use crate::{core::*, model::App};

/// Key bindings for phrase editor.
pub const KEYMAP_SEQUENCER: &'static [KeyBinding<App>] = keymap!(App {
    [Up,    NONE, "seq_cursor_up",    "move cursor up", |app: &mut App| {
        app.note_cursor = app.note_cursor.saturating_sub(1);
        Ok(true)
    }],
    [Down,  NONE, "seq_cursor_down",  "move cursor up", |app: &mut App| {
        app.note_cursor = app.note_cursor + 1;
        Ok(true)
    }],
    [Left,  NONE, "seq_cursor_left",  "move cursor up", |app: &mut App| {
        if app.entered {
            app.time_cursor = app.time_cursor.saturating_sub(1);
        } else {
            app.seq_buf.time_start = app.seq_buf.time_start.saturating_sub(1);
        }
        Ok(true)
    }],
    [Right, NONE, "seq_cursor_right", "move cursor up", |app: &mut App| {
        if app.entered {
            app.time_cursor = app.time_cursor + 1;
        } else {
            app.seq_buf.time_start = app.seq_buf.time_start + 1;
        }
        Ok(true)
    }],
    [Char('`'), NONE, "seq_mode_switch", "switch the display mode", |app: &mut App| {
        app.seq_mode   = !app.seq_mode;
        Ok(true)
    }],
//    [Char('a'), NONE,  "note_add",        "Add note",                 note_add],
//    [Char('z'), NONE,  "note_del",        "Delete note",              note_del],
//    [CapsLock,  NONE,  "advance",         "Toggle auto advance",      nop],
//    [Char('w'), NONE,  "rest",            "Advance by note duration", nop],
});

