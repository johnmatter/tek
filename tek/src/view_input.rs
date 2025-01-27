use crate::*;
impl Tek {
    pub fn view_inputs (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        let fg = Tui::g(224);
        let routes = self.row_top(w, self.h_inputs() - 1,
            self.io_ports(fg, Tui::g(32), ||self.inputs_sizes()),
            self.per_track_top(move|t, track|self.io_connections(
                track.color.dark.rgb,
                track.color.darker.rgb,
                ||self.inputs_sizes()
            )), ());
        let ports = self.row_top(w, 1,
            self.button3("i", "midi ins", format!("{}", self.midi_ins.len())),
            self.per_track_top(move|t, track|{
                let rec = track.player.recording;
                let mon = track.player.monitoring;
                let rec = if rec { White } else { track.color.darkest.rgb };
                let mon = if mon { White } else { track.color.darkest.rgb };
                let bg  = if self.selected().track() == Some(t+1) {
                    track.color.light.rgb
                } else {
                    track.color.base.rgb
                };
                let bg2 = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
                Self::wrap(bg, fg, Tui::bold(true, Fill::x(Bsp::e(
                    Tui::fg_bg(rec, bg, "Rec  "),
                    Tui::fg_bg(mon, bg, "Mon  ")))))
            }),
            self.button2("I", "add midi in"));
        Bsp::s(
            Bsp::s(routes, ports),
            self.row_top(w, 2,
                Bsp::s(Align::e("Input:"), Align::e("Into:")),
                self.per_track_top(|_, _|Tui::bg(Reset, Align::c(Bsp::s(
                    OctaveVertical::default(),
                    " ------ ")))), ())
        )
    }
    pub(crate) fn h_inputs (&self) -> u16 {
        1 + self.inputs_sizes().last().map(|(_, _, _, _, y)|y as u16).unwrap_or(0)
    }
    pub(crate) fn inputs_sizes (&self) -> impl PortsSizes<'_> {
        let mut y = 0;
        self.midi_ins.iter().enumerate().map(move|(i, input)|{
            let height = 1 + input.conn().len();
            let data   = (i, input.name(), input.conn(), y, y + height);
            y += height;
            data
        })
    }
}
