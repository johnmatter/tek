use crate::*;
impl Tek {
    pub fn view_outputs (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.w_tracks_area();
        let fg = Tui::g(224);
        let nexts = self.per_track_top(|t, track|Either(
            track.player.next_clip.is_some(),
            Thunk::new(||Tui::bg(Reset, format!("{:?}",
                track.player.next_clip.as_ref()
                    .map(|(moment, clip)|clip.as_ref()
                        .map(|clip|clip.read().unwrap().name.clone()))
                    .flatten().as_ref()))),
            Thunk::new(||Tui::bg(Reset, " ------ "))));
        let nexts = self.row_top(w, 2, Align::ne("Next:"), nexts, ());
        let froms = self.per_track_top(|_, _|Tui::bg(Reset, Align::c(Bsp::s(" ------ ", OctaveVertical::default(),))));
        let froms = self.row_top(w, 2, Align::ne("From:"), froms, ());
        let ports = self.row_top(w, 1,
            self.button3("o", "midi outs", format!("{}", self.midi_outs.len())),
            self.per_track_top(move|t, track|{
                let mute = false;
                let solo = false;
                let mute = if mute { White } else { track.color.darkest.rgb };
                let solo = if solo { White } else { track.color.darkest.rgb };
                let bg   = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
                let bg2  = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
                Self::wrap(bg, fg, Tui::bold(true, Fill::x(Bsp::e(
                    Tui::fg_bg(mute, bg, "Play "),
                    Tui::fg_bg(solo, bg, "Solo ")))))}),
            self.button2("O", "add midi out"));
        let routes = self.row_top(w, self.h_outputs() - 1,
            self.io_ports(fg, Tui::g(32), ||self.outputs_sizes()),
            self.per_track_top(move|t, track|self.io_connections(
                track.color.dark.rgb, track.color.darker.rgb, ||self.outputs_sizes())), ());

        Align::n(Bsp::s(Bsp::s(nexts, froms), Bsp::s(ports, routes)))
    }
    pub(crate) fn h_outputs (&self) -> u16 {
        1 + self.outputs_sizes().last().map(|(_, _, _, _, y)|y as u16).unwrap_or(0)
    }
    pub(crate) fn outputs_sizes (&self) -> impl PortsSizes<'_> {
        let mut y = 0;
        self.midi_outs.iter().enumerate().map(move|(i, output)|{
            let height = 1 + output.conn().len();
            let data   = (i, output.name(), output.conn(), y, y + height);
            y += height;
            data
        })
    }
}

