use crate::*;

/// A three-column row.
struct Tryptich<A, B, C> {
    pub top:    bool,
    pub h:      u16,
    pub left:   (u16, A),
    pub middle: (u16, B),
    pub right:  (u16, C),
}
impl Tryptich<(), (), ()> {
    fn center (h: u16) -> Self {
        Self { h, top: false, left: (0, ()), middle: (0, ()), right: (0, ()) }
    }
    fn top (h: u16) -> Self {
        Self { h, top: true, left: (0, ()), middle: (0, ()), right: (0, ()) }
    }
}
impl<A, B, C> Tryptich<A, B, C> {
    fn left <D> (self, w: u16, content: D) -> Tryptich<D, B, C> {
        Tryptich { left: (w, content), ..self }
    }
    fn middle <D> (self, w: u16, content: D) -> Tryptich<A, D, C> {
        Tryptich { middle: (w, content), ..self }
    }
    fn right <D> (self, w: u16, content: D) -> Tryptich<A, B, D> {
        Tryptich { right: (w, content), ..self }
    }
}

impl<A, B, C> Content<TuiOut> for Tryptich<A, B, C>
where A: Content<TuiOut>, B: Content<TuiOut>, C: Content<TuiOut> {
    fn content (&self) -> impl Render<TuiOut> {
        let Self { top, h, left: (w_a, ref a), middle: (w_b, ref b), right: (w_c, ref c) } = *self;
        if top {
            Fixed::y(h, Bsp::a(
                Fill::x(Align::n(Fixed::x(w_b, Align::x(Tui::bg(Reset, b))))),
                Bsp::a(
                    Fill::x(Align::nw(Fixed::x(w_a, Tui::bg(Reset, a)))),
                    Fill::x(Align::ne(Fixed::x(w_c, Tui::bg(Reset, c)))),
                ),
            ))
        } else {
            Fixed::y(h, Bsp::a(
                Fill::xy(Align::c(Fixed::x(w_b, Align::x(Tui::bg(Reset, b))))),
                Bsp::a(
                    Fill::xy(Align::w(Fixed::x(w_a, Tui::bg(Reset, a)))),
                    Fill::xy(Align::e(Fixed::x(w_c, Tui::bg(Reset, c)))),
                ),
            ))
        }
    }
}

impl Tek {

    pub fn redraw_arranger (&self) { /*FIXME: remove*/ }

    pub fn view_arranger (&self) -> impl Content<TuiOut> + use<'_> {
        let inputs = self.view_inputs();
        let tracks = self.view_tracks();
        let scenes = self.view_scenes();
        let outputs = self.view_outputs();
        Bsp::s(inputs, Bsp::s(tracks, Bsp::n(outputs, scenes)))
    }

    pub fn view_tracks (&self) -> impl Content<TuiOut> + use<'_> {
        let w = (self.size.w() as u16).saturating_sub(2 * self.w_sidebar());
        let s = self.w_sidebar() as u16;
        let data = (self.selected.track().unwrap_or(0), self.tracks().len());
        let editing = self.is_editing();
        self.fmtd.write().unwrap().trks.update(Some(data), rewrite!(buf, "{}/{}", data.0, data.1));
        Tryptich::center(1)
            .left(s,
                button_3("t", "track", self.fmtd.read().unwrap().trks.view.clone(), editing))
            .middle(w,
                self.per_track(|t, track|track_header(t, track, self.selected().track() == Some(t))))
            .right(s,
                button_2("T", "add track", editing))
    }

    pub fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let editing = self.is_editing();
        let s       = self.w_sidebar() as u16;
        let w       = self.w_tracks_area();
        let w_full  = self.w();
        let h       = self.h_scenes();
        let h_area  = self.h_tracks_area();
        let st      = self.selected().track();
        let ss      = self.selected().scene();
        let track_scroll = {
            let offset = self.track_scroll;
            let length = self.w_tracks_area() as usize;
            let total  = self.w_tracks() as usize;
            Fill::x(Fixed::y(1, ScrollbarH { offset, length, total }))
        };
        let scene_scroll = {
            let offset = self.scene_scroll;
            let length = self.h_tracks_area() as usize;
            let total  = self.h_scenes() as usize;
            Fill::y(Fixed::x(1, ScrollbarV { offset, length, total }))
        };
        let row = Tryptich::center(h)
            .left(s, Map::new(
                move||self.scenes_with_colors(editing, h_area),
                move|(s, scene, y1, y2, prev): SceneWithColor, _|view_scene_name(
                    w_full,
                    (1 + y2 - y1) as u16,
                    y1 as u16,
                    s,
                    scene,
                    prev,
                    s == self.scenes.len().saturating_sub(1),
                    self.selected().scene(),
                )
            ))
            .middle(w, self.per_track(move|t, track|Map::new(
                move||self.scenes_with_track_colors(editing, h_area, t),
                move|(s, scene, y1, y2, prev): SceneWithColor, _|self.view_scene_clip(
                    w, (1 + y2 - y1) as u16, y1 as u16,
                    scene, prev, s, t, editing, st == Some(t), ss)
            )));
        Tui::bg(Reset, Bsp::s(track_scroll, Bsp::e(scene_scroll, Fixed::y(h_area, row))))
    }

    fn view_scene_clip (
        &self,
        width:          u16,
        height:         u16,
        offset:         u16,
        scene:          &Scene,
        prev:           Option<ItemPalette>,
        scene_index:    usize,
        track_index:    usize,
        editing:        bool,
        same_track:     bool,
        selected_scene: Option<usize>
    ) -> impl Content<TuiOut> + use<'_> {
        let (name, fg, bg) = if let Some(clip) = &scene.clips[track_index] {
            let clip = clip.read().unwrap();
            (Some(clip.name.clone()), clip.color.lightest.rgb, clip.color)
        } else {
            (None, Tui::g(96), ItemPalette::G[32])
        };
        let active = editing && same_track && selected_scene == Some(scene_index);
        let edit = |x|Bsp::b(x, When(active, &self.editor));
        map_south(offset, height, edit(Fixed::y(height, scene_cell(
            scene_index == self.scenes.len().saturating_sub(1),
            self.selected().scene(),
            same_track,
            scene_index,
            &bg,
            prev,
            name,
            " ⏹ ",
            fg
        ))))
    }

    pub fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        let editing = self.is_editing();
        let data = (self.selected().scene().unwrap_or(0), self.scenes().len());
        self.fmtd.write().unwrap().scns.update(Some(data), rewrite!(buf, "({}/{})", data.0, data.1));
        button_3("S", "add scene", self.fmtd.read().unwrap().scns.view.clone(), editing)
    }

    pub fn view_outputs (&self) -> impl Content<TuiOut> + use<'_> {
        let height = self.h_outputs().saturating_sub(1);
        let w_mid  = self.w_tracks_area();
        let w_side = self.w_sidebar() as u16;
        let tracks = ||self.tracks_sizes_scrolled();
        view_outputs(
            view_output_nexts(w_mid, w_side, tracks),
            view_output_froms(w_mid, w_side, tracks),
            view_output_conns(w_mid, w_side, tracks, height, ||self.outputs_sizes()),
            view_output_ports(w_mid, w_side, tracks,
                self.midi_outs.len(), self.selected().track(), self.is_editing()))
    }

    pub fn view_inputs (&self) -> impl Content<TuiOut> + use<'_> {
        let height = self.h_inputs().saturating_sub(1);
        let w_mid  = self.w_tracks_area();
        let w_side = self.w_sidebar() as u16;
        let tracks = ||self.tracks_sizes_scrolled();
        view_inputs(
            view_input_intos(w_mid, w_side, tracks),
            view_input_routes(w_mid, w_side, tracks, height, ||self.inputs_sizes()),
            view_input_ports(w_mid, w_side, tracks,
                self.midi_ins.len(), self.selected().track(), self.is_editing()))
    }

    /// Render something centered for each track.
    fn per_track <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        self.per_track_top(move|index, track|Fill::y(Align::y(f(index, track))))
    }

    /// Render something top-aligned for each track.
    fn per_track_top <'a, T: Content<TuiOut> + 'a> (
        &'a self, callback: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        per_track_top(self.w_tracks_area(), move||self.tracks_sizes_scrolled(), callback)
    }

}

fn view_scene_name (
    width:  u16,
    height: u16,
    offset: u16,
    index:  usize,
    scene:  &Scene,
    prev:   Option<ItemPalette>,
    last:   bool,
    select: Option<usize>,
) -> impl Content<TuiOut> {
    Fill::x(map_south(offset, height, Fixed::y(height, scene_cell(
        last,
        select,
        true,
        index,
        &scene.color,
        prev,
        Some(scene.name.clone()),
        " ⯈ ",
        scene.color.lightest.rgb
    ))))
}

fn view_inputs <'a, T, U, V> (
    intos: T, routes: U, ports: V,
) -> impl Content<TuiOut> + use<'a, T, U, V> where
    T: Content<TuiOut> + 'a,
    U: Content<TuiOut> + 'a,
    V: Content<TuiOut> + 'a,
{
    Bsp::s(Bsp::s(routes, ports), intos)
}

fn view_input_intos <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid: u16, w_side: u16, tracks: U,
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(2)
        .left(w_side, Bsp::s(Align::e("Input:"), Align::e("Into:")))
        .middle(w_mid, per_track_top(w_mid, tracks, |_, _|Tui::bg(Reset,
            Align::c(Bsp::s(OctaveVertical::default(), " ------ ")))))
}

fn view_input_routes <'a, T, U, V, W> (
    w_mid: u16, w_side: u16, tracks: U, height: u16, inputs: W
) -> impl Content<TuiOut> + use<'a, T, U> where
    T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a,
    V: PortsSizes<'a>,  W: Fn()->T + Send + Sync + 'a,
{
    Tryptich::top(height)
        .left(w_side, io_ports(Tui::g(224), Tui::g(32), inputs))
        .middle(w_mid, per_track_top(w_mid, tracks, move|_, &Track { color, .. }|{
            io_conns(color.dark.rgb, color.darker.rgb, inputs)
        }))
}

fn view_input_ports <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid:          u16,
    w_side:         u16,
    tracks:         U,
    port_count:     usize,
    selected_track: Option<usize>,
    editing:        bool,
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(1)
        .left(w_side,  button_3("i", "midi ins", format!("{port_count}"), editing))
        .right(w_side, button_2("I", "add midi in", editing))
        .middle(w_mid, per_track_top(w_mid, tracks, move|t, track|{
            let rec = track.player.recording;
            let mon = track.player.monitoring;
            let rec = if rec { White } else { track.color.darkest.rgb };
            let mon = if mon { White } else { track.color.darkest.rgb };
            let bg  = if selected_track == Some(t) {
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

fn view_outputs <'a, T, U, V, W> (
    nexts: T, froms: U, conns: V, outputs: W,
) -> impl Content<TuiOut> + use<'a, T, U, V, W> where
    T: Content<TuiOut> + 'a,
    U: Content<TuiOut> + 'a,
    V: Content<TuiOut> + 'a,
    W: Content<TuiOut> + 'a,
{
    Align::n(Bsp::s(Bsp::s(nexts, froms), Bsp::s(outputs, conns)))
}

fn view_output_nexts <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid: u16, w_side: u16, tracks: U
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(2)
        .left(w_side, Align::ne("From:"))
        .middle(w_mid, per_track_top(w_mid, tracks, |_, _|Tui::bg(Reset,
            Align::c(Bsp::s(" ------ ", OctaveVertical::default())))))
}

fn view_output_froms <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid: u16, w_side: u16, tracks: U
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(2)
        .left(w_side, Align::ne("Next:"))
        .middle(w_mid, per_track_top(w_mid, tracks, |t, track|Either(
            track.player.next_clip.is_some(),
            Thunk::new(||Tui::bg(Reset, format!("{:?}",
                track.player.next_clip.as_ref()
                    .map(|(moment, clip)|clip.as_ref()
                        .map(|clip|clip.read().unwrap().name.clone()))
                    .flatten().as_ref()))),
            Thunk::new(||Tui::bg(Reset, " ------ ")))))
}

fn view_output_conns <'a, T, U, V, W> (
    w_mid: u16, w_side: u16, tracks: U, height: u16, outputs: W
) -> impl Content<TuiOut> + use<'a, T, U, V, W> where
    T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a,
    V: PortsSizes<'a>,  W: Fn()->T + Send + Sync + 'a,
{
    Tryptich::top(height)
        .left(w_side,
            io_ports(Tui::g(224), Tui::g(32), outputs))
        .middle(w_mid,
            per_track_top(w_mid, tracks, |_, t|{
                io_conns(t.color.dark.rgb, t.color.darker.rgb, outputs)
            }))
}

fn view_output_ports <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid: u16,
    w_side: u16,
    tracks_sizes: U,
    port_count: usize,
    selected_track: Option<usize>,
    editing: bool,
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(1)
        .left(w_side,  button_3("o", "midi outs", format!("{port_count}"), editing))
        .right(w_side, button_2("O", "add midi out", editing))
        .middle(w_mid, per_track_top(w_mid, tracks_sizes, move|t, track|{
            let mute = false;
            let solo = false;
            let mute = if mute { White } else { track.color.darkest.rgb };
            let solo = if solo { White } else { track.color.darkest.rgb };
            let bg1 = if selected_track == Some(t) { track.color.light.rgb } else { track.color.base.rgb };
            let bg2 = if t > 0 { track.color.base.rgb } else { Reset };
            wrap(bg1, Tui::g(224), Tui::bold(true, Fill::x(Bsp::e(
                Tui::fg_bg(mute, bg1, "Play "),
                Tui::fg_bg(solo, bg1, "Solo "),
            ))))
        }))
}

fn per_track_top <'a, T: Content<TuiOut> + 'a, U: TracksSizes<'a>> (
    width:    u16,
    tracks:   impl Fn() -> U + Send + Sync + 'a,
    callback: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    Align::x(Tui::bg(Reset, Map::new(tracks, move|(index, track, x1, x2), _|{
        let width = (x2 - x1) as u16;
        map_east(x1 as u16, width, Fixed::x(width, Tui::fg_bg(
            track.color.lightest.rgb,
            track.color.base.rgb,
            callback(index, track)
        )))
    })))
}

fn scene_cell <'a> (
    is_last:    bool,
    selected:   Option<usize>,
    same_track: bool,
    scene:      usize,
    color:      &ItemPalette,
    prev:       Option<ItemPalette>,
    name:       Option<Arc<str>>,
    icon:       &'a str,
    fg:         Color,
) -> impl Content<TuiOut> + use<'a> {
    Phat {
        width:   0,
        height:  0,
        content: Fill::x(Align::w(Tui::bold(true, Bsp::e(icon, name)))),
        colors:  Tek::colors(
            color,
            prev,
            same_track && selected == Some(scene),
            same_track && scene > 0 && selected == Some(scene - 1),
            is_last
        )
    }
}

fn track_header <'a> (t: usize, track: &'a Track, active: bool) -> impl Content<TuiOut> + use<'a> {
    let fg  = track.color.lightest.rgb;
    let bg  = if active { track.color.light.rgb } else { track.color.base.rgb };
    let bg2 = Reset;//if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
    wrap(bg, fg, Tui::bold(true, Fill::x(Align::nw(&track.name))))
}

fn io_ports <'a, T: PortsSizes<'a>> (
    fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    Map::new(iter,
        move|(index, name, connections, y, y2), _|map_south(y as u16, (y2-y) as u16, Bsp::s(
            Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(Bsp::e(" 󰣲 ", name))))),
            Map::new(||connections.iter(), move|connect, index|map_south(index as u16, 1,
                Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg,
                    &connect.info)))))))))
}

fn io_conns <'a, T: PortsSizes<'a>> (
    fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
) -> impl Content<TuiOut> + 'a {
    Map::new(iter,
        move|(index, name, connections, y, y2), _|map_south(y as u16, (y2-y) as u16, Bsp::s(
            Fill::x(Tui::bold(true, wrap(bg, fg, Fill::x(Align::w("▞▞▞▞ ▞▞▞▞"))))),
            Map::new(||connections.iter(), move|connect, index|map_south(index as u16, 1,
                Fill::x(Align::w(Tui::bold(false, wrap(bg, fg, Fill::x(""))))))))))
}

#[cfg(test)] mod test {
    use super::*;
    #[test] fn test_view_arranger () {
        let mut output = TuiOut::default();
        output.area[2] = 9;
        output.area[3] = 9;

        let mut app = Tek::default();
        app.editor = Some(Default::default());
        app.scenes_add(5);
        app.tracks_add(5, Some(5), &[], &[]);

        Content::render(&io_ports(Reset, Reset, ||app.inputs_sizes()),  &mut output);
        Content::render(&io_conns(Reset, Reset, ||app.outputs_sizes()), &mut output);
        Content::render(&app.per_track(|_, _|()),     &mut output);
        Content::render(&app.per_track_top(|_, _|()), &mut output);

        app.redraw_arranger();
        Content::render(&app.view_arranger(), &mut output);
        Content::render(&app.view_inputs(),   &mut output);
        Content::render(&app.view_outputs(),  &mut output);
        Content::render(&app.view_scenes(),   &mut output);

        Content::render(
            &app.view_scene_name(0, 0, 0, 0, &Default::default(), None),
            &mut output);

        Content::render(
            &app.view_scene_clip(0, 0, 0, &{
                let mut scene: Scene = Default::default();
                scene.clips.push(Some(Default::default()));
                scene
            }, None, 0, 0, false, false, None),
            &mut output);

        Content::render(
            &track_header(0, &Default::default(), true),
            &mut output);

        Content::render(&scene_cell(
            false,
            None,
            false,
            0,
            &Default::default(),
            None,
            None,
            &"",
            Default::default(),
        ), &mut output);
    }
}
