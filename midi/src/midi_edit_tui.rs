use crate::*;
has_size!(<TuiOut>|self: MidiEditor|&self.size);
render!(TuiOut: (self: MidiEditor) => {
    self.autoscroll();
    //self.autozoom();
    self.size.of(&self.mode)
});
impl MidiEditor {
    pub fn clip_status (&self) -> impl Content<TuiOut> + '_ {
        let (color, name, length, looped) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.name.clone(), clip.length, clip.looped)
        } else {
            (ItemPalette::from(TuiTheme::g(64)), String::new().into(), 0, false)
        };
        row!(
            FieldV(color, "Edit", format!("{name} ({length})")),
            FieldV(color, "Loop", looped.to_string())
        )
    }

    pub fn edit_status (&self) -> impl Content<TuiOut> + '_ {
        let (color, length) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.length)
        } else {
            (ItemPalette::from(TuiTheme::g(64)), 0)
        };
        let time_point = self.time_point();
        let time_zoom  = self.time_zoom().get();
        let time_lock  = if self.time_lock().get() { "[lock]" } else { "      " };
        let note_point = format!("{:>3}", self.note_point());
        let note_name  = format!("{:4}",  Note::pitch_to_name(self.note_point()));
        let note_len   = format!("{:>4}", self.note_len());
        Bsp::e(
            FieldV(color, "Time", format!("{length}/{time_zoom}+{time_point} {time_lock}")),
            FieldV(color, "Note", format!("{note_name} {note_point} {note_len}")),
        )
    }
}
