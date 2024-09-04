use crate::*;

impl Handle<Tui, bool> for TransportToolbar {
    fn handle (&mut self, from: &Tui) -> Perhaps<bool> {
        Ok(
            from.key(KeyCode::Right).does(||self.focus_next())?
            ||
            from.key(KeyCode::Left).does(||self.focus_prev())?
            ||
            from.key(KeyCode::Char(' ')).does(||self.toggle_play())?
        )
    }
}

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
