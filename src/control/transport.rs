use crate::{core::*, model::{App, TransportFocus}};

/// Key bindings for transport toolbar.
pub const KEYMAP_TRANSPORT: &'static [KeyBinding<App>] = keymap!(App {
    [Left,  NONE, "transport_prev", "select previous control",  |app: &mut App| Ok({
        app.transport.selected.prev();
        true
    })],
    [Right, NONE, "transport_next", "select next control",      |app: &mut App| Ok({
        app.transport.selected.next();
        true
    })],
    [Char('.'), NONE, "transport_increment", "increment value at cursor", |app: &mut App| {
        match app.transport.selected {
            TransportFocus::BPM   => {
                app.transport.timebase.bpm.fetch_add(1.0, Ordering::Relaxed);
            },
            TransportFocus::Quant => {
                app.transport.quant = next_note_length(app.transport.quant)
            },
            TransportFocus::Sync  => {
                app.transport.sync = next_note_length(app.transport.sync)
            },
        };
        Ok(true)
    }],
    [Char(','), NONE, "transport_decrement", "decrement value at cursor", |app: &mut App| {
        match app.transport.selected {
            TransportFocus::BPM   => {
                app.transport.timebase.bpm.fetch_sub(1.0, Ordering::Relaxed);
            },
            TransportFocus::Quant => {
                app.transport.quant = prev_note_length(app.transport.quant);
            },
            TransportFocus::Sync  => {
                app.transport.sync = prev_note_length(app.transport.sync);
            },
        };
        Ok(true)
    }],
});
