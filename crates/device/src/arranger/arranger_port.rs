use crate::*;

impl<'a> ArrangerView<'a> {

    pub(crate) fn input_routes (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(self.arrangement.h_inputs())
            .left(self.width_side,
                io_ports(Tui::g(224), Tui::g(32), ||self.arrangement.midi_ins_with_sizes()))
            .middle(self.width_mid,
                per_track_top(self.width_mid, ||self.tracks_with_sizes_scrolled(),
                    move|_, &Track { color, .. }|io_conns(
                        color.dark.rgb,
                        color.darker.rgb,
                        ||self.arrangement.midi_ins_with_sizes()
                    )))
    }

    pub(crate) fn input_ports (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(1)
            .left(self.width_side,
                button_3("i", "midi ins", format!("{}", self.arrangement.midi_ins().len()), self.is_editing))
            .right(self.width_side,
                button_2("I", "add midi in", self.is_editing))
            .middle(self.width_mid,
                per_track_top(
                    self.width_mid,
                    ||self.tracks_with_sizes_scrolled(),
                    move|t, track|{
                        let rec = track.sequencer.recording;
                        let mon = track.sequencer.monitoring;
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

    pub(crate) fn input_intos (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(2)
            .left(self.width_side,
                Bsp::s(Align::e("Input:"), Align::e("Into clip:")))
            .middle(self.width_mid,
                per_track_top(
                    self.width_mid,
                    ||self.tracks_with_sizes_scrolled(),
                    |_, _|Tui::bg(Reset, Align::c(Bsp::s(OctaveVertical::default(), " ------ ")))))
    }

}

impl<'a> ArrangerView<'a> {

    pub(crate) fn output_nexts (&self) -> impl Content<TuiOut> + '_ {
        Tryptich::top(2)
            .left(self.width_side, Align::ne("From clip:"))
            .middle(self.width_mid, per_track_top(
                self.width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |_, _|Tui::bg(Reset, Align::c(Bsp::s(" ------ ", OctaveVertical::default())))))
    }

    pub(crate) fn output_froms (&'a self) -> impl Content<TuiOut> + 'a {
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

    pub(crate) fn output_ports (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(1)
            .left(self.width_side,  self.output_count())
            .right(self.width_side, self.output_add())
            .middle(self.width_mid, self.output_map())
    }

    pub(crate) fn output_count (&'a self) -> impl Content<TuiOut> + 'a {
        button_3(
            "o",
            "midi outs",
            format!("{}", self.arrangement.midi_outs().len()),
            self.is_editing
        )
    }

    pub(crate) fn output_add (&'a self) -> impl Content<TuiOut> + 'a {
        button_2("O", "add midi out", self.is_editing)
    }

    pub(crate) fn output_map (&'a self) -> impl Content<TuiOut> + 'a {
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

    pub(crate) fn output_conns (&'a self) -> impl Content<TuiOut> + 'a {
        Tryptich::top(self.arrangement.h_outputs())
            .left(self.width_side, io_ports(
                Tui::g(224), Tui::g(32), ||self.arrangement.midi_outs_with_sizes()))
            .middle(self.width_mid, per_track_top(
                self.width_mid,
                ||self.tracks_with_sizes_scrolled(),
                |_, t|io_conns(
                    t.color.dark.rgb,
                    t.color.darker.rgb,
                    ||self.arrangement.midi_outs_with_sizes()
                )))
    }

}
