use crate::*;

impl Content<TuiOut> for Arrangement {
    fn content (&self) -> impl Render<TuiOut> {
        panic!();
        let ins     = |x|Bsp::n(self.view_inputs_0(),  x);
        let tracks  = |x|Bsp::s(self.view_tracks_0(),  x);
        let devices = |x|Bsp::s(self.view_devices_0(), x);
        let outs    = |x|Bsp::s(self.view_outputs_0(), x);
        let bg      = |x|Tui::bg(Reset, x);
        //let track_scroll = |x|Bsp::s(&self.track_scroll, x);
        //let scene_scroll = |x|Bsp::e(&self.scene_scroll, x);
        self.size.of(outs(tracks(devices(ins(bg(self.view_scenes_clips()))))))
    }
}

impl<T> TracksView for T
where T: ScenesView + HasMidiIns + HasMidiOuts + HasSize<TuiOut> + HasTrackScroll + HasSelection + HasMidiIns + HasEditor {}

pub trait TracksView:
    ScenesView + HasMidiIns + HasMidiOuts + HasSize<TuiOut> + HasTrackScroll + HasSelection + HasMidiIns + HasEditor
{
    /// Height taken by all inputs.
    fn h_inputs (&self) -> u16 {
        self.midi_ins_with_sizes().last().map(|(_, _, _, _, y)|y as u16).unwrap_or(0)
    }
    /// Height taken by all outputs.
    fn h_outputs (&self) -> u16 {
        self.midi_outs_with_sizes().last().map(|(_, _, _, _, y)|y as u16).unwrap_or(0)
    }
    /// Render input matrix.
    fn view_inputs_0 (&self) -> impl Content<TuiOut> + '_ {
        Tui::bg(Reset, Bsp::s(
            self.view_input_intos(),
            Bsp::s(self.view_input_routes(), self.view_input_ports()),
        ))
    }
    fn view_input_ports (&self) -> impl Content<TuiOut> + '_ {
        let is_editing = self.is_editing();
        Tryptich::top(1)
            .left(20, button_3("i", "midi ins", format!("{}",
                self.midi_ins().len()), is_editing))
            .right(20, button_2("I", "add midi in", is_editing))
            .middle(self.width().saturating_sub(40) as u16,
                per_track_top(||self.tracks_with_sizes_scrolled(),
                    move|t, track|{
                        let rec = track.sequencer.recording;
                        let mon = track.sequencer.monitoring;
                        let rec = if rec { White } else { track.color.darkest.rgb };
                        let mon = if mon { White } else { track.color.darkest.rgb };
                        let bg  = if self.arrangement().selection().track() == Some(t) {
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
    fn view_input_routes (&self) -> impl Content<TuiOut> + '_ {
        Tryptich::top(self.h_inputs())
            .left(self.w_side(),
                io_ports(Tui::g(224), Tui::g(32), ||self.midi_ins_with_sizes()))
            .middle(self.w_mid(),
                per_track_top(||self.tracks_with_sizes_scrolled(),
                    move|_, &Track { color, .. }|io_conns(
                        color.dark.rgb, color.darker.rgb, ||self.midi_ins_with_sizes())))
    }
    fn view_input_intos (&self) -> impl Content<TuiOut> + '_ {
        Tryptich::top(2)
            .left(self.w_side(),
                Bsp::s(Align::e("Input:"), Align::e("Into clip:")))
            .middle(self.w_mid(),
                per_track_top(||self.tracks_with_sizes_scrolled(),
                    |_, _|Tui::bg(Reset, Align::c(Bsp::s(OctaveVertical::default(), " ------ ")))))
    }
    /// Render output matrix.
    fn view_outputs_0 (&self) -> impl Content<TuiOut> + '_ {
        Tui::bg(Reset, Align::n(Bsp::s(
            Bsp::s(self.view_output_ports(), self.view_output_conns()),
            Bsp::s(self.view_output_nexts(), self.view_output_froms()),
        )))
    }
    fn view_output_ports (&self) -> impl Content<TuiOut> + '_ {
        Tryptich::top(1)
            .left(self.w_side(),  self.view_output_count())
            .right(self.w_side(), self.view_output_add())
            .middle(self.w_mid(), self.view_output_map())
    }
    fn view_output_count (&self) -> impl Content<TuiOut> {
        button_3("o", "midi outs", format!("{}", self.midi_outs().len()),
            self.is_editing()
        )
    }
    fn view_output_add (&self) -> impl Content<TuiOut> {
        button_2("O", "add midi out", self.is_editing())
    }
    fn view_output_map (&self) -> impl Content<TuiOut> + '_ {
        per_track_top(||self.tracks_with_sizes_scrolled(), move|i, t|{
            let mute = false;
            let solo = false;
            let mute = if mute { White } else { t.color.darkest.rgb };
            let solo = if solo { White } else { t.color.darkest.rgb };
            let bg_1 = if self.arrangement().selection().track() == Some(i) {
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
    fn view_output_conns (&self) -> impl Content<TuiOut> + '_ {
        Tryptich::top(self.h_outputs())
            .left(self.w_side(), io_ports(
                Tui::g(224), Tui::g(32), ||self.midi_outs_with_sizes()))
            .middle(self.w_mid(), per_track_top(||self.tracks_with_sizes_scrolled(),
                |_, t|io_conns(
                    t.color.dark.rgb,
                    t.color.darker.rgb,
                    ||self.midi_outs_with_sizes()
                )))
    }
    fn view_output_nexts (&self) -> impl Content<TuiOut> + '_ {
        Tryptich::top(2).left(self.w_side(), Align::ne("From clip:"))
            .middle(self.w_mid(), per_track_top(||self.tracks_with_sizes_scrolled(),
                |_, _|Tui::bg(Reset, Align::c(Bsp::s(" ------ ", OctaveVertical::default())))))
    }
    fn view_output_froms (&self) -> impl Content<TuiOut> + '_ {
        let label = Align::ne("Next clip:");
        Tryptich::top(2).left(self.w_side(), label)
            .middle(self.w_mid(), per_track_top(
                ||self.tracks_with_sizes_scrolled(), |t, track|{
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
    /// Render track headers
    fn view_tracks_0 (&self) -> impl Content<TuiOut> + '_ {
        let w_side = self.w_side();
        let w_mid  = self.w_mid();
        let is_editing = self.is_editing();
        let track_selected = self.arrangement().selection().track();
        Tryptich::center(3)
            .left(w_side,
                button_3("t", "track", format!("{}", self.tracks().len()), is_editing))
            .right(w_side, button_2("T", "add track", is_editing))
            .middle(w_mid, per_track(||self.tracks_with_sizes_scrolled(),
                move|index, track|wrap(
                    if track_selected == Some(index) {
                        track.color.light
                    } else {
                        track.color.base
                    }.rgb,
                    track.color.lightest.rgb,
                    Tui::bold(true, Fill::xy(Align::nw(&track.name)))
                )))
    }
    /// Render device switches.
    fn view_devices_0 (&self) -> impl Content<TuiOut> + '_ {
        let w_side = self.w_side();
        let w_mid  = self.w_mid();
        let is_editing = self.is_editing();
        let track_selected = self.arrangement().selection().track();
        Tryptich::top(1)
            .left(w_side, button_3("d", "devices", format!("{}", 0), is_editing))
            .right(w_side, button_2("D", "add device", is_editing))
            .middle(w_mid, per_track_top(||self.tracks_with_sizes_scrolled(),
                move|index, track|{
                    let bg = if track_selected == Some(index) {
                        track.color.light
                    } else {
                        track.color.base
                    };
                    let fg = Tui::g(224);
                    track.devices.get(0).map(|device|wrap(bg.rgb, fg, device.name()))
                }))
    }
    fn tracks_width_available (&self) -> u16 {
        (self.width() as u16).saturating_sub(40)
    }
    fn tracks_with_sizes_scrolled <'t> (&'t self) -> impl TracksSizes<'t> {
        self.tracks_with_sizes(&self.selection(), self.is_editing().then_some(20/*FIXME*/))
            .map_while(move|(t, track, x1, x2)|
                ((x2 as u16) < self.tracks_width_available())
                    .then_some((t, track, x1, x2)))
    }
    fn view_track_names (&self, theme: ItemTheme) -> impl Content<TuiOut> {
        let content = Fixed::y(1, Align::w(Tui::bg(theme.darker.rgb, Align::w(Fill::x(
            Stack::east(move|add: &mut dyn FnMut(&dyn Render<TuiOut>)|{
                for (index, track, x1, x2) in self
                    .tracks_with_sizes(&self.selection(), None)
                    .skip(self.track_scroll())
                {
                    add(&Fixed::x(track.width as u16,
                        Tui::bg(if self.selection().track() == Some(index) {
                            track.color.light.rgb
                        } else {
                            track.color.base.rgb
                        }, Align::nw(Tui::fg(
                            Rgb(255, 255, 255), Tui::bold(true,
                                format!("{}", track.name)))))));
                }
            }))))));
        Bsp::w(
            self.view_track_header(theme, row!(
                Tui::bold(true, button_2("t", "rack ", false)),
                button_2("T", "+", false)
            )),
            content
        )
    }
    fn view_track_outputs <'a> (&'a self, theme: ItemTheme) -> impl Content<TuiOut> {
        let mut max_outputs = 0u16;
        for track in self.tracks().iter() {
            max_outputs = max_outputs.max(track.sequencer.midi_outs.len() as u16);
        }
        let content = Align::w(Fixed::y(1 + max_outputs*2,
            Tui::bg(theme.darker.rgb, Align::w(Fill::x(
                Stack::east(move|add: &mut dyn FnMut(&dyn Render<TuiOut>)|{
                    for (index, track, x1, x2) in self
                        .tracks_with_sizes(&self.selection(), None)
                        .skip(self.track_scroll())
                    {
                        add(&Fixed::x(track.width as u16, Align::nw(Bsp::s(
                            Tui::bg(if self.selection().track() == Some(index) {
                                track.color.light.rgb
                            } else {
                                track.color.base.rgb
                            }, Fill::x(Align::w(format!("[mut] [sol]")))),
                            Map::south(2, ||track.sequencer.midi_outs.iter(),
                                |port, index|Tui::fg(Rgb(255, 255, 255),
                                    Fixed::y(2, Tui::bg(track.color.dark.rgb, Fill::x(Align::w(
                                        format!("o{index}: {}", port.name())))))))))));
                    }
                }))))));
        Bsp::w(
            self.view_track_header(theme, row!(
                Tui::bold(true, button_2("o", "utput", false)),
                button_2("O", "+", false)
            )),
            content
        )
    }
    fn view_track_inputs <'a> (&'a self, theme: ItemTheme) -> impl Content<TuiOut> {
        let mut h = 0u16;
        for track in self.tracks().iter() {
            h = h.max(track.sequencer.midi_ins.len() as u16);
        }
        let content = Tui::bg(theme.darker.rgb, Align::w(Fill::x(
            Stack::east(move|add: &mut dyn FnMut(&dyn Render<TuiOut>)|{
                for (index, track, x1, x2) in self
                    .tracks_with_sizes(&self.selection(), None)
                    .skip(self.track_scroll())
                {
                    add(&Fixed::xy(track.width as u16, h + 1,
                        Align::nw(Bsp::s(
                            Tui::bg(track.color.base.rgb,
                                Fill::x(Align::w(format!("[rec] [mon]")))),
                            Map::south(1, ||track.sequencer.midi_ins.iter(),
                                |port, index|Tui::fg_bg(Rgb(255, 255, 255), track.color.dark.rgb,
                                    Fill::x(Align::w(format!("i{index}: {}", port.name())))))))));
                }

            }))));
        Bsp::w(
            self.view_track_header(theme, row!(
                Tui::bold(true, button_2("i", "nputs", false)),
                button_2("I", "+", false)
            )),
            Fixed::y(h, Fill::x(Align::w(Fixed::y(h + 1, content)))),
        )
    }
    fn view_track_devices <'a> (&'a self, theme: ItemTheme) -> impl Content<TuiOut> {
        let mut h = 2u16;
        for track in self.tracks().iter() {
            h = h.max(track.devices.len() as u16);
        }
        Bsp::w(
            self.view_track_header(theme, row!(
                Tui::bold(true, button_2("d", "evice", false)),
                button_2("D", "+", false)
            )),
            Fixed::y(h, Tui::bg(theme.darker.rgb, Align::w(Fill::x(Stack::east(
                move|add: &mut dyn FnMut(&dyn Render<TuiOut>)|{
                    for (index, track, x1, x2) in self
                        .tracks_with_sizes(&self.selection(), None)
                        .skip(self.track_scroll())
                    {
                        add(&Fixed::xy(track.width as u16, h + 1,
                            Tui::bg(track.color.dark.rgb, Align::nw(Map::south(1, move||0..h,
                                |_, index|format!("d{index}: {}", "--------"))))));
                    }
                }))))))
    }
    fn view_track_header <'a, T: Content<TuiOut>> (
        &'a self, theme: ItemTheme, content: T
    ) -> impl Content<TuiOut> {
        Fixed::x(12, Tui::bg(theme.darker.rgb, Fill::x(Align::e(content))))
    }
}

pub trait ScenesView: HasEditor + HasSelection + HasSceneScroll + Send + Sync {
    /// Default scene height.
    const H_SCENE:  usize = 2;
    /// Default editor height.
    const H_EDITOR: usize = 15;
    fn arrangement (&self) -> &Arrangement;
    fn h_scenes    (&self) -> u16;
    fn w_side      (&self) -> u16;
    fn w_mid       (&self) -> u16;
    fn view_scenes_names (&self) -> impl Content<TuiOut> {
        Stack::south(move|add: &mut dyn FnMut(&dyn Render<TuiOut>)|{
            for (index, scene) in self.scenes().iter().enumerate().skip(self.scene_scroll()) {
                add(&self.view_scene_name(index, scene));
            }
        })
    }
    fn view_scene_name (&self, index: usize, scene: &Scene) -> impl Content<TuiOut> {
        Fixed::xy(20, if self.selection().scene() == Some(index) && let Some(editor) = self.editor () {
            (editor.height() as u16).max(12)
        } else {
            Self::H_SCENE  as u16
        }, Tui::bg(if self.selection().scene() == Some(index) {
            scene.color.light.rgb
        } else {
            scene.color.base.rgb
        }, Align::nw(Bsp::e(
            format!(" {index:2} "),
            Tui::fg(Rgb(255, 255, 255),
                Tui::bold(true, format!("{}", scene.name)))))))
                //let height   = (1 + y2 - y1 as u16;
                //let name     = Some(scene.name.clone());
                //let content  = Fill::x(Align::w(Tui::bold(true, Bsp::e(" ⯈ ", name))));
                //let selected = self.scene_selected() == Some(s);
                //let neighbor = s > 0 && self.scene_selected() == Some(s - 1);
                //let is_last  = self.scenes().len().saturating_sub(1) == s;
                //let theme    = scene.color;
                //let fg = theme.lightest.rgb;
                //let bg = if selected { theme.light } else { theme.base }.rgb;
                //let hi = if let Some(previous) = previous {
                    //if neighbor { previous.light.rgb } else { previous.base.rgb }
                //} else {
                    //Reset
                //};
                //let lo = if is_last { Reset } else if selected {
                    //theme.light.rgb
                //} else {
                    //theme.base.rgb
                //};
                //add(&Fill::x(map_south(y1 as u16, height, Fixed::y(height, Phat {
                    //width: 0, height: 0, content, colors: [fg, bg, hi, lo]
                //}))))
            //}
    }
    fn scenes_with_prev_color (&self) -> impl Iterator<Item=SceneWith<Option<ItemTheme>>> + Send + Sync {
        self.scenes_iter().map(|(s, scene, y1, y2)|(s, scene, y1, y2,
            (s>0).then(||self.arrangement().scenes()[s-1].color)))
    }
    fn per_track <'a, T: Content<TuiOut> + 'a, U: TracksSizes<'a>> (
        tracks:   impl Fn() -> U + Send + Sync + 'a,
        callback: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        Map::new(tracks, move|(index, track, x1, x2): (usize, &'a Track, usize, usize), _|{
            Tui::fg_bg(track.color.lightest.rgb, track.color.darker.rgb,
                map_east(x1 as u16, (x2 - x1) as u16, callback(index, track))) })
    }
    fn scenes_with_clip (&self, track_index: usize) -> impl Iterator<Item=SceneWith<'_, Option<ItemTheme>>> + Send + Sync {
        self.scenes_iter().map(move|(s, scene, y1, y2)|(s, scene, y1, y2,
            (s>0).then(||self.arrangement().scenes()[s-1].clips[track_index].as_ref()
                .map(|c|c.read().unwrap().color)
                .unwrap_or(ItemTheme::G[32]))))
    }
    /// A scene with size and color.
    fn scenes_iter (&self) -> impl Iterator<Item=(usize, &Scene, usize, usize,)> + Send + Sync {
        let selection = Has::<Selection>::get(self.arrangement());
        self.arrangement().scenes_with_sizes(
            false, // FIXME self.is_editing(),
            Self::H_SCENE, Self::H_EDITOR,
            selection.track(), selection.scene(),
        ).map_while(|(s, scene, y1, y2)|(y2<=self.h_scenes() as usize)
            .then_some((s, scene, y1, y2)))
    }
    /// Height required to display all scenes.
    fn h_scenes_total (&self) -> u16 {
        self.scenes_with_sizes(
            self.is_editing(),
            Self::H_SCENE,
            Self::H_EDITOR,
            self.selection().track(),
            self.selection().scene(),
        )
            .last()
            .map(|(_, _, _, y)|y as u16).unwrap_or(0)
    }
}

impl<T: TracksView + ScenesView + Send + Sync> ClipsView for T {}

pub trait ClipsView: TracksView + ScenesView + Send + Sync {

    fn view_scenes_clips <'a> (&'a self)
        -> impl Content<TuiOut> + 'a
    {
        Fill::xy(Stack::<TuiOut, _>::east(move|column: &mut dyn FnMut(&dyn Render<TuiOut>)|{
            for (track_index, track, _, _) in self
                .tracks_with_sizes(&self.selection(), None)
                .skip(self.track_scroll())
            {
                //column(&Fixed::x(5, Fill::xy(Tui::bg(Green, "kyp"))));
                column(&Fixed::x(
                    if self.selection().track() == Some(track_index)
                        && let Some(editor) = self.editor ()
                    {
                        editor.width().max(24).max(track.width)
                    } else {
                        track.width
                    } as u16,
                    Fill::y(self.view_track_clips(track_index, track))
                ))
            }
        }))
    }

    fn view_track_clips <'a> (&'a self, track_index: usize, track: &Track) -> impl Content<TuiOut> {
        Stack::south(move|cell: &mut dyn FnMut(&dyn Render<TuiOut>)|{
            for (scene_index, scene) in self.scenes().iter().enumerate().skip(self.scene_scroll()) {
                let (name, theme) = if let Some(Some(clip)) = &scene.clips.get(track_index) {
                    let clip = clip.read().unwrap();
                    (Some(clip.name.clone()), clip.color)
                } else {
                    (None, ItemTheme::G[32])
                };
                let fg = theme.lightest.rgb;
                let mut outline = theme.base.rgb;
                let bg = if self.selection().track() == Some(track_index)
                    && self.selection().scene() == Some(scene_index)
                {
                    outline = theme.lightest.rgb;
                    theme.light.rgb
                } else if self.selection().track() == Some(track_index)
                    || self.selection().scene() == Some(scene_index)
                {
                    outline = theme.darkest.rgb;
                    theme.base.rgb
                } else {
                    theme.dark.rgb
                };
                cell(&Fixed::xy(
                    if self.selection().track() == Some(track_index)
                        && let Some(editor) = self.editor ()
                    {
                        editor.width().max(24).max(track.width)
                    } else {
                        track.width
                    } as u16,
                    if self.selection().scene() == Some(scene_index)
                        && let Some(editor) = self.editor ()
                    {
                        editor.height().max(12)
                    } else {
                        Self::H_SCENE
                    } as u16,
                    Bsp::b(
                        Fill::xy(Outer(true, Style::default().fg(outline))),
                        Fill::xy(Align::nw(Tui::fg_bg(fg, bg, Align::nw(name.unwrap_or(" ---- ".into())))))
                    )));
                //let (name, theme) = if let Some(clip) = &scene.clips.get(track_index).flatten() {
                    //let clip = clip.read().unwrap();
                    //(Some(clip.name.clone()), clip.color)
                //} else {
                    //(None, ItemTheme::G[32])
                //};
                //let content    = Fill::x(Align::w(Tui::bold(true, Bsp::e(" ⏹ ", name))));
                //let same_track = self.track_selected() == Some(track_index);
                //let selected   = same_track && self.scene_selected() == Some(s);
                //let neighbor   = same_track && s > 0 && self.scene_selected() == Some(s - 1);
                //let is_last    = self.scenes().len().saturating_sub(1) == s;
                //let fg = theme.lightest.rgb;
                //let bg = if selected { theme.light } else { theme.base }.rgb;
                //let hi = if let Some(previous) = previous {
                    //if neighbor { previous.light.rgb } else { previous.base.rgb }
                //} else {
                    //Reset
                //};
                //let lo = if is_last {
                    //Reset
                //} else if selected {
                    //theme.light.rgb
                //} else {
                    //theme.base.rgb
                //};
                //let height = (1 + y2 - y1) as u16;
                //let is_editing = false; //FIXME
                //let editor = (); //FIXME
                //cell(&Fixed::xy(track.width as u16, 2, Bsp::b(Fixed::y(height, Phat {
                    //width: 0, height: 0, content, colors: [fg, bg, hi, lo]
                //}), When(
                    //is_editing && same_track && self.scene_selected() == Some(s),
                    //editor
                //))))
            }
        })
    }

    fn scenes_clips_2 <'a> (
        &'a self,
        theme: ItemTheme
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(self.scenes().len() as u16 * 2, Tui::bg(theme.darker.rgb,
            Align::w(Fill::x(Map::new(||self.scenes().iter().skip(self.scene_scroll()),
                move|scene: &'a Scene, index|self.track_scenes(index, scene))))))
    }

    fn track_scenes <'a> (
        &'a self,
        scene_index: usize,
        scene: &'a Scene
    ) -> impl Content<TuiOut> + 'a {
        Push::y(scene_index as u16 * 2u16, Fixed::xy(20, 2, Map::new(
            move||scene.clips.iter().skip(self.track_scroll()),
            move|clip: &'a Option<Arc<RwLock<MidiClip>>>, track_index|
                self.track_scene_clip(scene_index, scene, track_index, clip))))
    }

    fn track_scene_clip (
        &self,
        scene_index: usize,
        scene: &Scene,
        track_index: usize,
        clip: &Option<Arc<RwLock<MidiClip>>>
    ) -> impl Content<TuiOut> {
        let (theme, text) = if let Some(clip) = clip {
            let clip = clip.read().unwrap();
            (clip.color, clip.name.clone())
        } else {
            (scene.color, Default::default())
        };
        Push::x(track_index as u16 * 14, Tui::bg(theme.dark.rgb, Bsp::e(
            format!(" {scene_index:2} {track_index:2} "),
            Tui::fg(Rgb(255, 255, 255),
                Tui::bold(true, format!("{}", text))))))
    }
}

pub trait HasWidth {
    const MIN_WIDTH: usize;
    /// Increment track width.
    fn width_inc (&mut self);
    /// Decrement track width, down to a hardcoded minimum of [Self::MIN_WIDTH].
    fn width_dec (&mut self);
}

impl HasWidth for Track {
    const MIN_WIDTH: usize = 9;
    fn width_inc (&mut self) {
        self.width += 1;
    }
    fn width_dec (&mut self) {
        if self.width > Track::MIN_WIDTH {
            self.width -= 1;
        }
    }
}
