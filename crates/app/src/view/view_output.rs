use crate::*;

/// Outputs.
impl App {
    pub(crate) fn outputs_with_sizes (&self) -> impl PortsSizes<'_> {
        let mut y = 0;
        self.midi_outs.iter().enumerate().map(move|(i, output)|{
            let height = 1 + output.conn().len();
            let data   = (i, output.name(), output.conn(), y, y + height);
            y += height;
            data
        })
    }
}
impl<'a> ArrangerView<'a> {
    fn output_nexts (&self) -> impl Content<TuiOut> + '_ {
        Tryptich::top(2)
            .left(self.width_side, Align::ne("From clip:"))
            .middle(self.width_mid, per_track_top(
                self.width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |_, _|Tui::bg(Reset, Align::c(Bsp::s(" ------ ", OctaveVertical::default())))))
    }
    /// Render output matrix.
    pub(crate) fn outputs (&'a self) -> impl Content<TuiOut> + 'a {
        Tui::bg(Reset, Align::n(Bsp::s(
            Bsp::s(self.output_ports(), self.output_conns()),
            Bsp::s(self.output_nexts(), self.output_froms()),
        )))
    }
    fn output_froms (&'a self) -> impl Content<TuiOut> + 'a {
        let label = Align::ne("Next clip:");
        Tryptich::top(2).left(self.width_side, label).middle(self.width_mid, per_track_top(
            self.width_mid, ||self.tracks_with_sizes_scrolled(), |t, track|{
                let queued       = track.sequencer.next_clip.is_some();
                let queued_blank = Thunk::new(||Tui::bg(Reset, " ------ "));
                let queued_clip  = Thunk::new(||{
                    Tui::bg(Reset, if let Some((_, clip)) = track.sequencer.next_clip.as_ref() {
                        if let Some(clip) = clip {
                            clip.read().unwrap().name.clone()
                        } else {
                            "Stop".into()
                        }
                    } else {
                        "".into()
                    })
                });
                Either(queued, queued_clip, queued_blank)
            }))
    }
    fn output_ports (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(1)
            .left(self.width_side,  self.output_count())
            .right(self.width_side, self.output_add())
            .middle(self.width_mid, self.output_map())
    }
    fn output_count (&'a self) -> impl Content<TuiOut> + 'a {
        button_3("o", "midi outs", format!("{}", self.outputs_count), self.is_editing)
    }
    fn output_add (&'a self) -> impl Content<TuiOut> + 'a {
        button_2("O", "add midi out", self.is_editing)
    }
    fn output_map (&'a self) -> impl Content<TuiOut> + 'a {
        per_track_top(self.width_mid, ||self.tracks_with_sizes_scrolled(), move|i, t|{
            let mute = false;
            let solo = false;
            let mute = if mute { White } else { t.color.darkest.rgb };
            let solo = if solo { White } else { t.color.darkest.rgb };
            let bg_1 = if self.track_selected == Some(i) {
                t.color.light.rgb
            } else {
                t.color.base.rgb
            };
            let bg_2 = if i > 0 { t.color.base.rgb } else { Reset };
            let mute = Tui::fg_bg(mute, bg_1, "Play ");
            let solo = Tui::fg_bg(solo, bg_1, "Solo ");
            wrap(bg_1, Tui::g(224), Tui::bold(true, Fill::x(Bsp::e(mute, solo))))
        })
    }
    fn output_conns (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(self.outputs_height)
            .left(self.width_side,  io_ports(Tui::g(224), Tui::g(32), ||self.app.outputs_with_sizes()))
            .middle(self.width_mid, per_track_top(
                self.width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |_, t|io_conns(
                    t.color.dark.rgb,
                    t.color.darker.rgb,
                    ||self.app.outputs_with_sizes()
                )))
    }
}
