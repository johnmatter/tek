use crate::*;
impl Tek {
    pub fn view_outputs (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        let fg = Tui::g(224);
        Align::n(Bsp::s(
            Bsp::s(
                self.view_clips_next(),
                self.view_clips_from(),
            ),
            Bsp::s(
                self.row_top(w, 1,
                    Fill::x(Align::w(Bsp::e(
                        self.button3(" o", "midi outs", format!("{}", self.midi_outs.len())),
                        self.button2(" O", "add midi out"),
                    ))),
                    self.per_track_top(move|t, track|{
                        let mute = false;
                        let solo = false;
                        let mute = if mute { White } else { track.color.darkest.rgb };
                        let solo = if solo { White } else { track.color.darkest.rgb };
                        let bg   = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
                        let bg2  = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
                        Self::wrap(bg, fg, Tui::bold(true, Fill::x(Bsp::e(
                            Tui::fg_bg(mute, bg, "Play "),
                            Tui::fg_bg(solo, bg, "Solo ")))))})),
                self.row_top(self.w(), self.h_outputs() - 1,
                    self.io_ports(fg, Tui::g(32), ||self.outputs_sizes()),
                    self.per_track_top(move|t, track|self.io_connections(
                        track.color.dark.rgb, track.color.darker.rgb, ||self.outputs_sizes()))),
            )
        ))
    }
    fn view_clips_from (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        self.row_top(w, 2, Align::e("From:"),
            self.per_track_top(|_, _|Tui::bg(Reset,
                Align::c(Bsp::s(" ------ ", OctaveVertical::default(),))))) }
    fn view_clips_next (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        self.row_top(w, 1, Align::e("Next:"),
            self.per_track_top(|_, _|Tui::bg(Reset, " ------ "))) }
}
