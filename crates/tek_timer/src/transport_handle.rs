use crate::*;

handle!{
    TransportToolbar |self, e| {
        handle_keymap(self, e, KEYMAP_TRANSPORT)
    }
}

/// Key bindings for transport toolbar.
pub const KEYMAP_TRANSPORT: &'static [KeyBinding<TransportToolbar>] = keymap!(TransportToolbar {
    [Left,  NONE, "transport_prev", "select previous control",  |transport: &mut TransportToolbar| Ok({
        transport.selected.prev();
        true
    })],
    [Right, NONE, "transport_next", "select next control",      |transport: &mut TransportToolbar| Ok({
        transport.selected.next();
        true
    })],
    [Char('.'), NONE, "transport_increment", "increment value at cursor", |transport: &mut TransportToolbar| {
        match transport.selected {
            TransportFocus::BPM   => {
                transport.timebase.bpm.fetch_add(1.0, Ordering::Relaxed);
            },
            TransportFocus::Quant => {
                transport.quant = next_note_length(transport.quant)
            },
            TransportFocus::Sync  => {
                transport.sync = next_note_length(transport.sync)
            },
        };
        Ok(true)
    }],
    [Char(','), NONE, "transport_decrement", "decrement value at cursor", |transport: &mut TransportToolbar| {
        match transport.selected {
            TransportFocus::BPM   => {
                transport.timebase.bpm.fetch_sub(1.0, Ordering::Relaxed);
            },
            TransportFocus::Quant => {
                transport.quant = prev_note_length(transport.quant);
            },
            TransportFocus::Sync  => {
                transport.sync = prev_note_length(transport.sync);
            },
        };
        Ok(true)
    }],
    [Char(' '), NONE, "transport_play_toggle", "play or pause", |transport: &mut TransportToolbar| {
        transport.toggle_play()?;
        Ok(true)
    }],
});
