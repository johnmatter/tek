use crate::{core::*, model::App};

/// Key bindings for phrase editor.
pub const KEYMAP_SEQUENCER: &'static [KeyBinding<App>] = keymap!(App {
    [Up,    NONE, "seq_cursor_up",    "move cursor up", |app: &mut App| {
        match app.sequencer.entered {
            true  => { app.sequencer.note_axis.point_dec(); },
            false => { app.sequencer.note_axis.start_dec(); },
        }
        Ok(true)
    }],
    [Down,  NONE, "seq_cursor_down",  "move cursor down", |app: &mut App| {
        match app.sequencer.entered {
            true  => { app.sequencer.note_axis.point_inc(); },
            false => { app.sequencer.note_axis.start_inc(); },
        }
        Ok(true)
    }],
    [Left,  NONE, "seq_cursor_left",  "move cursor up", |app: &mut App| {
        match app.sequencer.entered {
            true  => { app.sequencer.time_axis.point_dec(); },
            false => { app.sequencer.time_axis.start_dec(); },
        }
        Ok(true)
    }],
    [Right, NONE, "seq_cursor_right", "move cursor up", |app: &mut App| {
        match app.sequencer.entered {
            true  => { app.sequencer.time_axis.point_inc(); },
            false => { app.sequencer.time_axis.start_inc(); },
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
