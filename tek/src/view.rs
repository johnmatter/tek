use crate::*;
use std::fmt::Write;
macro_rules! def_sizes_iter {
    ($Type:ident => $($Item:ty),+) => {
        trait $Type<'a> = Iterator<Item=(usize, $(&'a $Item,)+ usize, usize)> + Send + Sync + 'a;
    }
}
def_sizes_iter!(ScenesSizes  => Scene);
def_sizes_iter!(TracksSizes  => Track);
def_sizes_iter!(InputsSizes  => JackMidiIn);
def_sizes_iter!(OutputsSizes => JackMidiOut);
def_sizes_iter!(PortsSizes   => Arc<str>, [PortConnect]);

#[derive(Debug, Default)] struct ViewMemo<T, U> { value: T, view:  Arc<RwLock<U>> }
impl<T: PartialEq, U> ViewMemo<T, U> {
    fn new (value: T, view: U) -> Self {
        Self {
            value,
            view: Arc::new(view.into())
        }
    }
    fn update <R> (&mut self, newval: T, render: impl Fn(&mut U, &T, &T)->R) -> Option<R> {
        if newval != self.value {
            let result = render(&mut*self.view.write().unwrap(), &newval, &self.value);
            self.value = newval;
            return Some(result);
        }
        None
    }
}
#[derive(Debug)] pub(crate) struct ViewCache {
    sr:   ViewMemo<Option<(bool, f64)>, String>,
    buf:  ViewMemo<Option<f64>, String>,
    lat:  ViewMemo<Option<f64>, String>,
    bpm:  ViewMemo<Option<f64>, String>,
    beat: ViewMemo<Option<f64>, String>,
    time: ViewMemo<Option<f64>, String>,
    scns: ViewMemo<Option<(usize, usize)>, String>,
    trks: ViewMemo<Option<(usize, usize)>, String>,
    stop: Arc<str>,
    edit: Arc<str>,
}
impl Default for ViewCache {
    fn default () -> Self {
        Self {
            beat: ViewMemo::new(None, String::with_capacity(16)),
            time: ViewMemo::new(None, String::with_capacity(16)),
            bpm:  ViewMemo::new(None, String::with_capacity(16)),
            sr:   ViewMemo::new(None, String::with_capacity(16)),
            buf:  ViewMemo::new(None, String::with_capacity(16)),
            lat:  ViewMemo::new(None, String::with_capacity(16)),
            scns: ViewMemo::new(None, String::with_capacity(16)),
            trks: ViewMemo::new(None, String::with_capacity(16)),
            stop: "⏹".into(),
            edit: "edit".into(),
        }
    }
}
view!(TuiOut: |self: Tek| self.size.of(View(self, self.view)); {
    ":editor"    => (&self.editor).boxed(),
    ":inputs"    => self.view_inputs().boxed(),
    ":outputs"   => self.view_outputs().boxed(),
    ":pool"      => self.view_pool().boxed(),
    ":sample"    => ().boxed(),//self.view_sample(self.is_editing()).boxed(),
    ":sampler"   => ().boxed(),//self.view_sampler(self.is_editing(), &self.editor).boxed(),
    ":scene-add" => self.view_scene_add().boxed(),
    ":scenes"    => self.view_scenes().boxed(),
    ":status"    => self.view_editor().boxed(),
    ":toolbar"   => self.view_clock().boxed(),
    ":track-add" => self.view_track_add().boxed(),
    ":tracks"    => self.view_tracks().boxed(),
});
provide_num!(u16: |self: Tek| {
    ":h-ins"     => self.h_inputs(),
    ":h-outs"    => self.h_outputs(),
    ":h-sample"  => if self.is_editing() { 0 } else { 5 },
    ":w-samples" => if self.is_editing() { 4 } else { 11 },
    ":w-sidebar" => self.w_sidebar(),
    ":y-ins"     => (self.size.h() as u16).saturating_sub(self.h_inputs() + 1),
    ":y-outs"    => (self.size.h() as u16).saturating_sub(self.h_outputs() + 1),
    ":y-samples" => if self.is_editing() { 1 } else { 0 },
});
macro_rules! rewrite {
    ($buf:ident, $($rest:tt)*) => { |$buf,_,_|{$buf.clear();write!($buf, $($rest)*)} } }
impl Tek {
    fn update_clock (&self) {
        let compact = self.size.w() > 80;
        let clock   = self.clock();
        let rate    = clock.timebase.sr.get();
        let chunk   = clock.chunk.load(Relaxed) as f64;
        let lat     = chunk / rate * 1000.;
        let delta   = |start: &Moment|clock.global.usec.get() - start.usec.get();
        let mut fmtd = self.fmtd.write().unwrap();
        fmtd.buf.update(Some(chunk), rewrite!(buf, "{chunk}"));
        fmtd.lat.update(Some(lat),   rewrite!(buf, "{lat:.1}ms"));
        fmtd.sr.update(Some((compact, rate)), |buf,_,_|if compact {
            buf.clear(); write!(buf, "{:.1}kHz", rate / 1000.)
        } else {
            buf.clear(); write!(buf, "{:.0}Hz", rate)
        });
        if let Some(now) = clock.started.read().unwrap().as_ref().map(delta) {
            let pulse = clock.timebase.usecs_to_pulse(now);
            let time  = now/1000000.;
            let bpm   = clock.timebase.bpm.get();
            fmtd.beat.update(Some(pulse),
                |buf, _, _|{buf.clear();clock.timebase.format_beats_1_to(buf, pulse)});
            fmtd.time.update(Some(time), rewrite!(buf, "{:.3}s", time));
            fmtd.bpm.update(Some(bpm), rewrite!(buf, "{:.3}",  bpm));
        } else {
            fmtd.beat.update(None, rewrite!(buf, "-.-.--"));
            fmtd.time.update(None, rewrite!(buf, "-.---s"));
            fmtd.bpm.update(None, rewrite!(buf, "---.---"));
        }
    }
    fn view_clock (&self) -> impl Content<TuiOut> + use<'_> {
        self.update_clock();
        let theme = ItemPalette::G[96];
        let fmtd  = self.fmtd.read().unwrap();
        Bsp::a(
            Fill::xy(Align::w(self.view_play_pause())),
            Fill::xy(Align::e(row!(
                FieldH(theme, "SR",   fmtd.sr.view.clone()),
                FieldH(theme, "Buf",  fmtd.buf.view.clone()),
                FieldH(theme, "Lat",  fmtd.lat.view.clone()),
                FieldH(theme, "BPM",  fmtd.bpm.view.clone()),
                FieldH(theme, "Beat", fmtd.beat.view.clone()),
                FieldH(theme, "Time", fmtd.time.view.clone())
            )))
        )
    }
    fn view_meter <'a> (&'a self, label: &'a str, value: f32) -> impl Content<TuiOut> + 'a {
        col!(
            FieldH(ItemPalette::G[128], label, format!("{:>+9.3}", value)),
            Fixed::xy(if value >= 0.0 { 13 }
                else if value >= -1.0 { 12 }
                else if value >= -2.0 { 11 }
                else if value >= -3.0 { 10 }
                else if value >= -4.0 { 9  }
                else if value >= -6.0 { 8  }
                else if value >= -9.0 { 7  }
                else if value >= -12.0 { 6 }
                else if value >= -15.0 { 5 }
                else if value >= -20.0 { 4 }
                else if value >= -25.0 { 3 }
                else if value >= -30.0 { 2 }
                else if value >= -40.0 { 1 }
                else { 0 }, 1, Tui::bg(if value >= 0.0  { Red }
                    else if value >= -3.0 { Yellow }
                    else { Green }, ())))
    }
    fn view_meters (&self, values: &[f32;2]) -> impl Content<TuiOut> + use<'_> {
        Bsp::s(
            format!("L/{:>+9.3}", values[0]),
            format!("R/{:>+9.3}", values[1]),
        )
    }
    fn view_play_pause (&self) -> impl Content<TuiOut> + use<'_> {
        let playing = self.clock.is_rolling();
        let compact = true;//self.is_editing();
        Tui::bg(
            if playing{Rgb(0,128,0)}else{Rgb(128,64,0)},
            Either::new(compact,
                Thunk::new(move||Fixed::x(9, Either::new(playing,
                    Tui::fg(Rgb(0, 255, 0),   " PLAYING "),
                    Tui::fg(Rgb(255, 128, 0), " STOPPED ")))),
                Thunk::new(move||Fixed::x(5, Either::new(playing,
                    Tui::fg(Rgb(0, 255, 0),   Bsp::s(" 🭍🭑🬽 ", " 🭞🭜🭘 ",)),
                    Tui::fg(Rgb(255, 128, 0), Bsp::s(" ▗▄▖ ", " ▝▀▘ ",)))))))
    }
    fn view_editor (&self) -> impl Content<TuiOut> + use<'_> {
        self.editor.as_ref()
            .map(|e|Bsp::e(e.clip_status(), e.edit_status()))
    }
    fn view_pool (&self) -> impl Content<TuiOut> + use<'_> {
        self.pool.as_ref()
            .map(|pool|Fixed::x(self.w_sidebar(), PoolView(self.is_editing(), pool)))
    }
}
macro_rules! per_track {
    ($area:expr;|$self:ident,$track:ident,$index:ident|$content:expr) => {{
        let tracks = ||$self.tracks_sizes($self.is_editing(), $self.editor_w())
            .map_while(|(t, track, x1, x2)|if x2 >= $area {
                None } else { Some((t, track, x1, x2)) });
        Box::new(move||Align::x(Map::new(tracks, move|(_, $track, x1, x2), $index| {
            let width   = (x2 - x1) as u16;
            let content = Fixed::y(1, $content);
            let styled  = Tui::fg_bg($track.color.lightest.rgb, $track.color.base.rgb, content);
            map_east(x1 as u16, width, Align::y(Fixed::x(width, styled))) }))).into() }} }
impl Tek {

    // SIZES //////////////////////////////////////////////////////////////////////////////////////
    fn w (&self) -> u16 { self.size.w() as u16 }
    fn h (&self) -> u16 { self.size.h() as u16 }
    fn w_sidebar (&self) -> u16 {
        self.w() / if self.is_editing() { 16 } else { 8 } as u16
    }
    fn w_tracks (&self, editing: bool, bigger: usize) -> u16 {
        self.tracks_sizes(editing, bigger).last().map(|(_, _, _, x)|x as u16).unwrap_or(0)
    }
    fn h_inputs (&self) -> u16 {
        1 + self.inputs_sizes().last().map(|(_, _, _, _, y)|y as u16).unwrap_or(0)
    }
    fn h_outputs (&self) -> u16 {
        1 + self.outputs_sizes().last().map(|(_, _, _, _, y)|y as u16).unwrap_or(0)
    }
    fn h_scenes (&self, editing: bool, height: usize, larger: usize) -> u16 {
        self.scenes_sizes(editing, height, larger).last().map(|(_, _, _, y)|y as u16).unwrap_or(0)
    }

    // THINGS WITH SIZES //////////////////////////////////////////////////////////////////////////
    const TRACK_SPACING: usize = 0;
    fn tracks_sizes <'a> (&'a self, editing: bool, bigger: usize) -> impl TracksSizes<'a> {
        let mut x = 0;
        let active = match self.selected() {
            Selection::Track(t)   if editing => Some(t.saturating_sub(1)),
            Selection::Clip(t, _) if editing => Some(t.saturating_sub(1)),
            _ => None
        };
        self.tracks().iter().enumerate().map(move |(index, track)|{
            let width = if Some(index) == active { bigger } else { track.width.max(8) };
            let data = (index, track, x, x + width);
            x += width + Self::TRACK_SPACING;
            data
        })
    }
    fn inputs_sizes (&self) -> impl PortsSizes<'_> {
        let mut y = 0;
        self.midi_ins.iter().enumerate().map(move|(i, input)|{
            let height = 1 + input.conn().len();
            let data   = (i, input.name(), input.conn(), y, y + height);
            y += height;
            data
        })
    }
    fn outputs_sizes (&self) -> impl PortsSizes<'_> {
        let mut y = 0;
        self.midi_outs.iter().enumerate().map(move|(i, output)|{
            let height = 1 + output.conn().len();
            let data   = (i, output.name(), output.conn(), y, y + height);
            y += height;
            data
        })
    }
    fn scenes_sizes (&self, editing: bool, height: usize, larger: usize) -> impl ScenesSizes<'_> {
        let mut y = 0;
        let (selected_track, selected_scene) = match self.selected() {
            Selection::Clip(t, s) => (Some(t.saturating_sub(1)), Some(s.saturating_sub(1))),
            _ => (None, None)
        };
        self.scenes().iter().enumerate().map(move|(s, scene)|{
            let active = editing && selected_track.is_some() && selected_scene == Some(s);
            let height = if active { larger } else { height };
            let data   = (s, scene, y, y + height);
            y += height;
            data
        })
    }

    /// COMPONENTS ////////////////////////////////////////////////////////////////////////////////
    fn row <'a> (
        &'a self, w: u16, h: u16, a: impl Content<TuiOut> + 'a, b: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::xy(Align::w(Fixed::x(self.w_sidebar() as u16, a))),
            Fill::xy(Align::c(Fixed::x(w, b)))))}
    fn row_top <'a> (
        &'a self, w: u16, h: u16, a: impl Content<TuiOut> + 'a, b: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::xy(Align::nw(Fixed::xy(self.w_sidebar() as u16, h, a))),
            Fill::xy(Align::n(Fixed::xy(w, h, b)))))}
    fn per_track <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        let width  = self.size.w();
        let filter = move|(t, track, x1, x2)|if x2 >= width {None} else {Some((t, track, x1, x2))};
        let tracks = move||self.tracks_sizes(self.is_editing(), self.editor_w()).map_while(filter);
        Map::new(tracks, move|(index, track, x1, x2), _|{
            let width   = (x2 - x1) as u16;
            let content = Fixed::y(1, f(index, track));
            let styled  = Tui::fg_bg(track.color.lightest.rgb, track.color.base.rgb, content);
            map_east(x1 as u16, width, Align::y(Fixed::x(width, styled))) }) }
    fn per_track_top <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        let width  = self.size.w();
        let filter = move|(t, track, x1, x2)|if x2 >= width {None} else {Some((t, track, x1, x2))};
        let tracks = move||self.tracks_sizes(self.is_editing(), self.editor_w()).map_while(filter);
        Map::new(tracks, move|(index, track, x1, x2), _|{
            let width   = (x2 - x1) as u16;
            let content = Fixed::y(1, f(index, track));
            let styled  = Tui::fg_bg(track.color.lightest.rgb, track.color.base.rgb, content);
            map_east(x1 as u16, width, Fixed::x(width, styled)) }) }
    fn io_heading <'a, T: PortsSizes<'a>> (
        &'a self, key: &'a str, label: &'a str, count: usize,
        fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a,
    ) -> impl Content<TuiOut> + 'a {
        self.heading(key, label, count, self.io_ports(fg, bg, iter))
    }
    fn io_ports <'a, T: PortsSizes<'a>> (
        &'a self, fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        Map::new(iter,
            move|(index, name, connections, y, y2), _|map_south(y as u16, (y2-y) as u16, Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(Bsp::e(" 󰣲 ", name))))),
                Map::new(||connections.iter(), move|connect, index|map_south(index as u16, 1,
                    Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg,
                        &connect.info[..(self.w_sidebar() as usize).min(connect.info.len())])))))))))}
    fn io_connections <'a, T: PortsSizes<'a>> (
        &'a self, fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        Map::new(iter,
            move|(index, name, connections, y, y2), _|map_south(y as u16, (y2-y) as u16, Bsp::s(
                Fill::x(Tui::bold(true, Self::wrap(bg, fg, Fill::x(Align::w("▞▞▞▞ ▞▞▞▞"))))),
                Map::new(||connections.iter(), move|connect, index|map_south(index as u16, 1,
                    Fill::x(Align::w(Tui::bold(false, Self::wrap(bg, fg, Fill::x(""))))))))))}
    fn heading <'a> (
        &'a self, key: &'a str, label: &'a str, count: usize,
        content: impl Content<TuiOut> + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        let count = format!("{count}");
        Fill::xy(Align::w(Bsp::s(Fill::x(Align::w(self.button3(key, label, count))), content)))
    }
    fn button2 <'a, K, L> (&'a self, key: K, label: L) -> impl Content<TuiOut> + 'a
    where K: Content<TuiOut> + 'a, L: Content<TuiOut> + 'a {
        Tui::bold(true, Bsp::e(
            Tui::fg_bg(Tui::g(0), Tui::orange(), Bsp::e(key, Tui::fg(Tui::g(96), "▐"))),
            When::new(!self.is_editing(), Tui::fg_bg(Tui::g(255), Tui::g(96), label)))) }
    fn button3 <'a, K, L, V> (&'a self, key: K, label: L, value: V) -> impl Content<TuiOut> + 'a
    where K: Content<TuiOut> + 'a, L: Content<TuiOut> + 'a, V: Content<TuiOut> + 'a {
        let editing = self.is_editing();
        Tui::bold(true, Bsp::e(
            Tui::fg_bg(Tui::g(0), Tui::orange(), Bsp::e(key, Tui::fg(if editing {
                Tui::g(128)
            } else {
                Tui::g(96)
            }, "▐"))),
            Bsp::e(
                When::new(!editing, Bsp::e(
                    Tui::fg_bg(Tui::g(255), Tui::g(96), label),
                    Tui::fg_bg(Tui::g(128), Tui::g(96), "▐"),
                )),
                Bsp::e(
                    Tui::fg_bg(Tui::g(224), Tui::g(128), value),
                    Tui::fg_bg(Tui::g(128), Reset, "▌"),
                )
            ))) }
    fn wrap (bg: Color, fg: Color, content: impl Content<TuiOut>) -> impl Content<TuiOut> {
        Bsp::e(Tui::fg_bg(bg, Reset, "▐"), Bsp::w(Tui::fg_bg(bg, Reset, "▌"),
            Tui::fg_bg(fg, bg, content))) }

    // TRACKS /////////////////////////////////////////////////////////////////////////////////////
    fn view_tracks (&self) -> impl Content<TuiOut> + use<'_> {
        let height = 3;
        let heading: ThunkBox<_> =
            (move||Tui::bg(Tui::g(32), Fill::x(Align::w(self.view_track_add()))).boxed()).into();
        let content = self.per_track(|t, track|{
            let active = self.selected().track() == Some(t+1);
            let name   = &track.name;
            let fg     = track.color.lightest.rgb;
            let bg     = if active { track.color.light.rgb } else { track.color.base.rgb };
            let bg2    = Reset;//if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            let bfg    = if active { Rgb(255,255,255) } else { Rgb(0,0,0) };
            Self::wrap(bg, fg, Tui::bold(true, Fill::x(Align::nw(name))))
        });
        self.row(self.w(), height, heading, content)
    }
    fn view_track_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected.track().unwrap_or(0), self.tracks().len());
        self.fmtd.write().unwrap().trks.update(Some(data),
            rewrite!(buf, "({}/{})", data.0, data.1));
        self.button3(" T", "track", self.fmtd.read().unwrap().trks.view.clone())
    }

    // ACTIVE CLIPS ///////////////////////////////////////////////////////////////////////////////
    fn view_clips_into (&self) -> impl Content<TuiOut> + use<'_> {
        let heading = Align::e("Into:");
        let content = self.per_track_top(|_, _|Tui::bg(Reset, " --- "));
        self.row_top(self.w(), 1, heading, content)
    }
    fn view_clips_from (&self) -> impl Content<TuiOut> + use<'_> {
        let heading = Align::e("From:");
        let content = self.per_track_top(|_, _|Tui::bg(Reset, " --- "));
        self.row_top(self.w(), 1, heading, content)
    }
    fn view_clips_next (&self) -> impl Content<TuiOut> + use<'_> {
        let heading = Align::e("Next:");
        let content = self.per_track_top(|_, _|Tui::bg(Reset, " --- "));
        self.row_top(self.w(), 1, heading, content)
    }

    // INPUTS /////////////////////////////////////////////////////////////////////////////////////
    fn view_inputs (&self) -> impl Content<TuiOut> + use<'_> {
        let fg      = Tui::g(224);
        let key     = " I";
        let label   = "midi ins";
        let count   = self.midi_ins.len();
        let heading = Fill::x(Align::w(self.button3(key, label, format!("{count}"))));
        let rows    = self.io_ports(fg, Tui::g(32), ||self.inputs_sizes());
        let columns = self.per_track_top(move|t, track|{
            let rec = track.player.recording;
            let mon = track.player.monitoring;
            let rec = if rec { White } else { track.color.darkest.rgb };
            let mon = if mon { White } else { track.color.darkest.rgb };
            let bg  = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
            let bg2 = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            Self::wrap(bg, fg, Tui::bold(true, Fill::x(Bsp::e(
                Tui::fg_bg(rec, bg, "Rec  "),
                Tui::fg_bg(rec, bg, "Mon  ")))))});
        let toggles = self.per_track_top(move|t, track|self.io_connections(
            track.color.dark.rgb, track.color.darker.rgb, ||self.inputs_sizes()));
            //let toggles = Map::new(||self.inputs_sizes(), move|(index, name, conn, y, y2), _|
                //map_south(y as u16, (y2-y) as u16, Self::wrap(bg, fg, Fill::x(Bsp::e(
                    //Tui::fg_bg(rec, bg, format!("{y} {y2} {name}")),
                    //Tui::fg_bg(mon, bg, "M▞▞▞▞"))))));
            //Bsp::a(Fill::y(Align::n(headers)), Fill::y(Align::n(toggles)))});
        Bsp::s(
            Bsp::s(
                self.row_top(self.w(), 1, heading, columns),
                self.row_top(self.w(), self.h_inputs() - 1, rows, toggles),
            ),
            self.view_clips_into()
        )
    }

    // OUTPUTS ////////////////////////////////////////////////////////////////////////////////////
    fn view_outputs (&self) -> impl Content<TuiOut> + use<'_> {
        let fg      = Tui::g(224);
        let key     = " O";
        let label   = "midi outs";
        let count   = self.midi_outs.len();
        let heading = Fill::x(Align::w(self.button3(key, label, format!("{count}"))));
        let rows    = self.io_ports(fg, Tui::g(32), ||self.outputs_sizes());
        let columns = self.per_track_top(move|t, track|{
            let mute = false;
            let solo = false;
            let mute = if mute { White } else { track.color.darkest.rgb };
            let solo = if solo { White } else { track.color.darkest.rgb };
            let bg   = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
            let bg2  = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            Self::wrap(bg, fg, Tui::bold(true, Fill::x(Bsp::e(
                Tui::fg_bg(mute, bg, "Play "),
                Tui::fg_bg(solo, bg, "Solo ")))))});
        let toggles = self.per_track_top(move|t, track|self.io_connections(
            track.color.dark.rgb, track.color.darker.rgb, ||self.outputs_sizes()));
        //Map::new(||self.outputs_sizes(), move|(index, name, conn, y, y2), _|
                //map_south(y as u16, (y2-y) as u16, Self::wrap(bg, fg, Fill::x(Bsp::e(
                    //Tui::fg_bg(mute, bg, "P▞▞▞▞"),
                    //Tui::fg_bg(solo, bg, "S▞▞▞▞"))))));
            //Bsp::a(Fill::y(Align::n(headers)), Fill::y(Align::n(toggles)))});
        Align::n(Bsp::s(
            Bsp::s(self.view_clips_next(), self.view_clips_from()),
            Bsp::s(
                self.row_top(self.w(), 1, heading, columns),
                self.row_top(self.w(), self.h_outputs() - 1, rows, toggles),
            )
        ))
    }

    // SCENES /////////////////////////////////////////////////////////////////////////////////////
    fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.size.w() as u16;
        let h = self.size.h() as u16;
        let editing = self.is_editing();
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        self.row(w, h,
            Align::y(Map::new(
                move||self.scenes_sizes(editing, 2, 15).map_while(
                    move|(s, scene, y1, y2)|if y2 as u16 > h {
                        None
                    } else { Some((s, scene, y1, y2, if s == 0 {
                        None
                    } else {
                        Some(self.scenes[s-1].color)
                    })) }),
                move|(_, scene, y1, y2, prev), s| {
                    let height = (1 + y2 - y1) as u16;
                    let bg     = scene.color;
                    let fg     = scene.color.lightest.rgb;
                    let name   = Some(scene.name.clone());
                    map_south(y1 as u16, height, Fixed::y(height, self.view_clip_cell(
                        true, s, &bg, prev, name, " ⯈ ", fg)))
                })).boxed(),
            self.per_track(move|t, track|{
                let same_track = selected_track == Some(t+1);
                Map::new(
                    move||self.scenes_sizes(editing, 2, 15).map_while(
                        move|(s, scene, y1, y2)|if y2 as u16 > h { None } else { Some((s, scene, y1, y2, if s == 0 {
                            None } else { Some(self.scenes[s-1].clips[t].as_ref()
                                .map(|c|c.read().unwrap().color)
                                .unwrap_or(ItemPalette::G[32])) })) }),
                    move|(_, scene, y1, y2, prev), s| {
                        let height = (1 + y2 - y1) as u16;
                        let (name, fg, bg) = if let Some(clip) = &scene.clips[t] {
                            let clip = clip.read().unwrap();
                            (Some(clip.name.clone()), clip.color.lightest.rgb, clip.color)
                        } else {
                            (None, Tui::g(96), ItemPalette::G[32])
                        };
                        let active = editing && same_track && selected_scene == Some(s+1);
                        let edit = |x|Bsp::b(x, When(active, &self.editor));
                        map_south(y1 as u16, height, edit(Fixed::y(height, self.view_clip_cell(
                            same_track, s, &bg, prev, name, " ⏹ ", fg))))})
            }))
    }
    const TAB: &str = " Tab";
    fn view_clip_cell <'a> (
        &self,
        same_track: bool,
        scene:      usize,
        color:      &ItemPalette,
        prev:       Option<ItemPalette>,
        name:       Option<Arc<str>>,
        icon:       &'a str,
        fg:         Color,
    ) -> impl Content<TuiOut> + use<'a> {
        let selected_scene = self.selected().scene();
        let selected = same_track && selected_scene == Some(scene+1);
        let neighbor = same_track && selected_scene == Some(scene);
        let is_last  = scene == self.scenes.len().saturating_sub(1);
        let colors   = colors(color, prev, selected, neighbor, is_last);
        let content  = Fill::x(Align::w(Tui::fg(fg, Tui::bold(true, Bsp::e(icon, name)))));
        Phat { width: 0, height: 0, selected, content, colors, }
    }
    fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected().scene().unwrap_or(0), self.scenes().len());
        self.fmtd.write().unwrap().scns.update(Some(data), rewrite!(buf, "({}/{})", data.0, data.1));
        self.button3(" S", "add scene", self.fmtd.read().unwrap().scns.view.clone())
    }
}
fn colors (
    this: &ItemPalette,
    prev: Option<ItemPalette>,
    selected: bool,
    neighbor: bool,
    is_last: bool,
) -> [Color;4] {
    let fg = this.lightest.rgb;
    let bg = if selected { this.light } else { this.base }.rgb;
    let hi = if neighbor {
        prev.map(|prev|prev.light.rgb)
    } else {
        prev.map(|prev|prev.base.rgb)
    }.unwrap_or(Reset);
    let lo = if is_last {
        Reset
    } else if selected {
        this.light.rgb
    } else {
        this.base.rgb
    };
    [fg, bg, hi, lo]
}
