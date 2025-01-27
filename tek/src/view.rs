use crate::*;
pub(crate) use std::fmt::Write;
mod clip; pub use self::clip::*;
mod input; pub use self::input::*;
mod output; pub use self::output::*;
macro_rules! def_sizes_iter {
    ($Type:ident => $($Item:ty),+) => {
        pub(crate) trait $Type<'a> =
            Iterator<Item=(usize, $(&'a $Item,)+ usize, usize)> + Send + Sync + 'a;}}
def_sizes_iter!(ScenesSizes  => Scene);
def_sizes_iter!(TracksSizes  => Track);
def_sizes_iter!(InputsSizes  => JackMidiIn);
def_sizes_iter!(OutputsSizes => JackMidiOut);
def_sizes_iter!(PortsSizes   => Arc<str>, [PortConnect]);
pub(crate) trait ScenesColors<'a> = Iterator<Item=SceneColor<'a>>;
pub(crate) type SceneColor<'a> = (usize, &'a Scene, usize, usize, Option<ItemPalette>);

#[derive(Debug, Default)] struct ViewMemo<T, U> { value: T, view:  Arc<RwLock<U>> }
impl<T: PartialEq, U> ViewMemo<T, U> {
    fn new (value: T, view: U) -> Self { Self { value, view: Arc::new(view.into()) } }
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
#[macro_export] macro_rules! rewrite {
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
                FieldH(theme, "Sel",  self.selected.describe(&self.tracks, &self.scenes)),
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
    fn w_tracks_area (&self) -> u16 {
        self.w().saturating_sub(2 * self.w_sidebar())
    }
    fn h_tracks_area (&self) -> u16 {
        self.h().saturating_sub(self.h_inputs() + self.h_outputs() + 10)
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
        &'a self, 
        w: u16,
        h: u16,
        a: impl Content<TuiOut> + 'a,
        b: impl Content<TuiOut> + 'a,
        c: impl Content<TuiOut> + 'a,
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::xy(Align::c(Fixed::x(w, Align::x(b)))),
            Bsp::a(
                Fill::xy(Align::w(Fixed::x(self.w_sidebar() as u16, a))),
                Fill::xy(Align::e(Fixed::x(self.w_sidebar() as u16, c))),
            ),
        ))
    }
    fn row_top <'a> (
        &'a self,
        w: u16,
        h: u16,
        a: impl Content<TuiOut> + 'a,
        b: impl Content<TuiOut> + 'a,
        c: impl Content<TuiOut> + 'a,
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::x(Align::n(Fixed::x(w, Align::x(Tui::bg(Green, b))))),
            Bsp::a(
                Fill::x(Align::nw(Fixed::x(self.w_sidebar() as u16, Tui::bg(Red, a)))),
                Fill::x(Align::ne(Fixed::x(self.w_sidebar() as u16, Tui::bg(Yellow, c)))),
            ),
        ))
    }
    fn per_track <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        self.per_track_top(move|index, track|Fill::y(Align::y(f(index, track))))
    }
    fn per_track_top <'a, T: Content<TuiOut> + 'a> (
        &'a self, f: impl Fn(usize, &'a Track)->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        let width  = self.w_tracks_area();
        let filter = move|(t, track, x1, x2)|if x2 as u16 >= width {None} else {Some((t, track, x1, x2))};
        let tracks = move||self.tracks_sizes(self.is_editing(), self.editor_w()).map_while(filter);
        Align::x(Tui::bg(Green, Map::new(tracks, move|(index, track, x1, x2), _|{
            let width   = (x2 - x1) as u16;
            map_east(x1 as u16, width, Fixed::x(width, Tui::fg_bg(
                track.color.lightest.rgb,
                track.color.base.rgb,
                f(index, track)))) }))) }
    fn io_ports <'a, T: PortsSizes<'a>> (
        &'a self, fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        Map::new(iter,
            move|(index, name, connections, y, y2), _|map_south(y as u16, (y2-y) as u16, Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(Bsp::e(" 󰣲 ", name))))),
                Map::new(||connections.iter(), move|connect, index|map_south(index as u16, 1,
                    Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg,
                        &connect.info)))))))))}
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
        let key = Tui::fg_bg(Tui::g(0), Tui::orange(),
            Bsp::e(Tui::fg_bg(Tui::orange(), Reset, "▐"), Bsp::e(key, Tui::fg(Tui::g(96), "▐"))));
        Tui::bold(true, Bsp::e(key,
            When::new(!self.is_editing(), Tui::fg_bg(Tui::g(255), Tui::g(96), label)))) }
    fn button3 <'a, K, L, V> (&'a self, key: K, label: L, value: V) -> impl Content<TuiOut> + 'a
    where K: Content<TuiOut> + 'a, L: Content<TuiOut> + 'a, V: Content<TuiOut> + 'a {
        let editing = self.is_editing();
        let key = Tui::fg_bg(Tui::g(0), Tui::orange(),
            Bsp::e(Tui::fg_bg(Tui::orange(), Reset, "▐"), Bsp::e(key, Tui::fg(if editing {
                Tui::g(128)
            } else {
                Tui::g(96)
            }, "▐"))));
        Tui::bold(true, Bsp::e(key, Bsp::e(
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
}
