use crate::*;

impl<'a> ArrangerView<'a> {
    /// Render input matrix.
    pub(crate) fn inputs (&'a self) -> impl Content<TuiOut> + 'a {
        Bsp::s(Bsp::s(self.input_routes(), self.input_ports()), self.input_intos())
    }

    fn input_routes (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(self.inputs_height)
            .left(self.width_side,
                io_ports(Tui::g(224), Tui::g(32), ||self.app.inputs_with_sizes()))
            .middle(self.width_mid,
                per_track_top(
                    self.width_mid,
                    ||self.app.tracks_with_sizes(),
                    move|_, &Track { color, .. }|{
                        io_conns(color.dark.rgb, color.darker.rgb, ||self.app.inputs_with_sizes())
                    }
                ))
    }

    fn input_ports (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(self.inputs_count as u16)
            .left(self.width_side,
                button_3("i", "midi ins", format!("{}", self.inputs_count), self.is_editing))
            .right(self.width_side,
                button_2("I", "add midi in", self.is_editing))
            .middle(self.width_mid,
                per_track_top(
                    self.width_mid,
                    ||self.app.tracks_with_sizes(),
                    move|t, track|{
                        let rec = track.player.recording;
                        let mon = track.player.monitoring;
                        let rec = if rec { White } else { track.color.darkest.rgb };
                        let mon = if mon { White } else { track.color.darkest.rgb };
                        let bg  = if self.track_selected == Some(t) {
                            track.color.light.rgb
                        } else {
                            track.color.base.rgb
                        };
                        //let bg2 = if t > 0 { track.color.base.rgb } else { Reset };
                        wrap(bg, Tui::g(224), Tui::bold(true, Fill::x(Bsp::e(
                            Tui::fg_bg(rec, bg, "Rec  "),
                            Tui::fg_bg(mon, bg, "Mon  "),
                        ))))
                    }))
    }

    fn input_intos (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(2)
            .left(self.width_side,
                Bsp::s(Align::e("Input:"), Align::e("Into:")))
            .middle(self.width_mid,
                per_track_top(
                    self.width_mid,
                    ||self.app.tracks_with_sizes(),
                    |_, _|{
                        Tui::bg(Reset, Align::c(Bsp::s(OctaveVertical::default(), " ------ ")))
                    }))
    }

    /// Render output matrix.
    pub(crate) fn outputs (&'a self) -> impl Content<TuiOut> + 'a {
        Fixed::y(3, Align::n(Bsp::s(
            Bsp::s(
                self.output_nexts(),
                self.output_froms(),
            ),
            Bsp::s(
                self.output_ports(),
                self.output_conns(),
            )
        )))
    }

    fn output_nexts (&'a self) -> impl Content<TuiOut> + 'a {
        Fixed::y(1, Tryptich::top(2)
            .left(self.width_side, Align::ne("From:"))
            .middle(self.width_mid, per_track_top(
                self.width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |_, _|{
                    Tui::bg(Reset, Align::c(Bsp::s(" ------ ", OctaveVertical::default())))
                })))
    }
    fn output_froms (&'a self) -> impl Content<TuiOut> + 'a {
        Fixed::y(1, Tryptich::top(2)
            .left(self.width_side, Align::ne("Next:"))
            .middle(self.width_mid, per_track_top(
                self.width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |t, track|Either(
                    track.player.next_clip.is_some(),
                    Thunk::new(||Tui::bg(Reset, format!("{:?}",
                        track.player.next_clip.as_ref()
                            .map(|(moment, clip)|clip.as_ref()
                                .map(|clip|clip.read().unwrap().name.clone()))
                            .flatten().as_ref()))),
                    Thunk::new(||Tui::bg(Reset, " ------ "))
                ))))
    }
    fn output_ports (&'a self) -> impl Content<TuiOut> + 'a {
        Fixed::y(3, Tryptich::top(1)
            .left(self.width_side,
                button_3("o", "midi outs", format!("{}", self.outputs_count), self.is_editing))
            .right(self.width_side,
                button_2("O", "add midi out", self.is_editing))
            .middle(self.width_mid,
                per_track_top(
                    self.width_mid,
                    ||self.tracks_with_sizes_scrolled(),
                    move|i, t|{
                        let mute = false;
                        let solo = false;
                        let mute = if mute { White } else { t.color.darkest.rgb };
                        let solo = if solo { White } else { t.color.darkest.rgb };
                        let bg_1 = if self.track_selected == Some(i) { t.color.light.rgb } else { t.color.base.rgb };
                        let bg_2 = if i > 0 { t.color.base.rgb } else { Reset };
                        let mute = Tui::fg_bg(mute, bg_1, "Play ");
                        let solo = Tui::fg_bg(solo, bg_1, "Solo ");
                        wrap(bg_1, Tui::g(224), Tui::bold(true, Fill::x(Bsp::e(mute, solo))))
                    })))
    }
    fn output_conns (&'a self) -> impl Content<TuiOut> + 'a {
        Fixed::y(3, Tryptich::top(self.outputs_height)
            .left(self.width_side,
                io_ports(Tui::g(224), Tui::g(32), ||self.app.outputs_with_sizes()))
            .middle(self.width_mid, per_track_top(
                self.width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |_, t|io_conns(
                    t.color.dark.rgb,
                    t.color.darker.rgb,
                    ||self.app.outputs_with_sizes()
                ))))
    }
}
