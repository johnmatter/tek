use crate::*;

handle!(TransportToolbar |self, e| {
    match e {
        AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::Right, .. })) => {
            self.focus_next();
            Ok(true)
        },
        AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::Left, .. })) => {
            self.focus_prev();
            Ok(true)
        },
        AppEvent::Input(Event::Key(KeyEvent { code: KeyCode::Char(' '), .. })) => {
            self.toggle_play();
            Ok(true)
        },
        _ => self.focused_mut().handle(e)
    }
});

handle!(TransportPlayPauseButton |self, _e| Ok(false));

handle!(TransportBPM |self, _e| {
            //TransportFocus::BPM   => {
                //transport.timebase.bpm.fetch_add(1.0, Ordering::Relaxed);
            //},
            //TransportFocus::BPM   => {
                //transport.timebase.bpm.fetch_sub(1.0, Ordering::Relaxed);
            //},
    Ok(false)
});

handle!(TransportQuantize |self, _e| {
            //TransportFocus::Quant => {
                //transport.quant.value = next_note_length(transport.quant)
            //},
            //TransportFocus::Quant => {
                //transport.quant.value = prev_note_length(transport.quant);
            //},
    Ok(false)
});

handle!(TransportSync |self, _e| {
            //TransportFocus::Sync  => {
                //transport.sync.value = next_note_length(transport.sync)
            //},
            //TransportFocus::Sync  => {
                //transport.sync.value = prev_note_length(transport.sync);
            //},
    Ok(false)
});

handle!(TransportClock |self, _e| {
    Ok(false)
});
