use crate::{core::*, model::App};

/// Key bindings for chain section.
pub const KEYMAP_CHAIN: &'static [KeyBinding<App>] = keymap!(App {
    [Up,    NONE, "chain_cursor_up",   "move cursor up", |_: &mut App| {
        Ok(true)
    }],
    [Down,  NONE, "chain_cursor_down", "move cursor down", |_: &mut App| {
        Ok(true)
    }],
    [Left,  NONE, "chain_cursor_left", "move cursor left", |app: &mut App| {
        if let Some((_, track)) = app.track_mut() {
            track.device = track.device.saturating_sub(1);
            Ok(true)
        } else {
            Ok(false)
        }
    }],
    [Right, NONE, "chain_cursor_right", "move cursor right", |app: &mut App| {
        if let Some((_, track)) = app.track_mut() {
            track.device = (track.device + 1).min(track.devices.len().saturating_sub(1));
            Ok(true)
        } else {
            Ok(false)
        }
    }],
    [Char('`'), NONE, "chain_mode_switch", "switch the display mode", |app: &mut App| {
        app.chain_mode = !app.seq_mode;
        Ok(true)
    }],
});

