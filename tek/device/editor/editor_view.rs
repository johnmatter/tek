use crate::*;

tui_layout!(|self: MidiEditor, to|self.content().layout(to));
tui_draw!(|self: MidiEditor, to|self.content().draw(to));
content!(TuiOut: |self: MidiEditor| {
    self.autoscroll();
    //self.autozoom();
    self.size.of(&self.mode)
});

impl MidiEditor {

    pub fn clip_status (&self) -> impl Draw<TuiOut> + Layout<TuiOut> + '_ {
        let (_color, name, length, looped) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.name.clone(), clip.length, clip.looped)
        } else { (ItemTheme::G[64], String::new().into(), 0, false) };
        Fixed::x(20, col!(
            Fill::x(Align::w(Bsp::e(
                button_2("f2", "name ", false),
                Fill::x(Align::e(Tui::fg(Rgb(255, 255, 255), format!("{name} "))))))),
            Fill::x(Align::w(Bsp::e(
                button_2("l", "ength ", false),
                Fill::x(Align::e(Tui::fg(Rgb(255, 255, 255), format!("{length} "))))))),
            Fill::x(Align::w(Bsp::e(
                button_2("r", "epeat ", false),
                Fill::x(Align::e(Tui::fg(Rgb(255, 255, 255), format!("{looped} "))))))),
        ))
    }

    pub fn edit_status (&self) -> impl Draw<TuiOut> + Layout<TuiOut> + '_ {
        let (_color, length) = if let Some(clip) = self.clip().as_ref().map(|p|p.read().unwrap()) {
            (clip.color, clip.length)
        } else { (ItemTheme::G[64], 0) };
        let time_pos  = self.get_time_pos();
        let time_zoom = self.get_time_zoom();
        let time_lock = if self.get_time_lock() { "[lock]" } else { "      " };
        let note_pos  = self.get_note_pos();
        let note_name = format!("{:4}",  Note::pitch_to_name(note_pos));
        let note_pos  = format!("{:>3}", note_pos);
        let note_len  = format!("{:>4}", self.get_note_len());
        Fixed::x(20, col!(
            Fill::x(Align::w(Bsp::e(
                button_2("t", "ime  ", false),
                Fill::x(Align::e(Tui::fg(Rgb(255, 255, 255),
                    format!("{length} /{time_zoom} +{time_pos} "))))))),
            Fill::x(Align::w(Bsp::e(
                button_2("z", "lock ", false),
                Fill::x(Align::e(Tui::fg(Rgb(255, 255, 255),
                    format!("{time_lock}"))))))),
            Fill::x(Align::w(Bsp::e(
                button_2("x", "note ", false),
                Fill::x(Align::e(Tui::fg(Rgb(255, 255, 255),
                    format!("{note_name} {note_pos} {note_len}"))))))),
        ))
    }

}
