use crate::*;
use std::fmt::Write;
#[derive(Debug, Default)] struct ViewMemo<T, U> {
    value: T,
    view:  Arc<RwLock<U>>
}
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
    ":pool"      => self.view_pool().boxed(),
    ":sample"    => ().boxed(),//self.view_sample(self.is_editing()).boxed(),
    ":sampler"   => ().boxed(),//self.view_sampler(self.is_editing(), &self.editor).boxed(),
    ":status"    => self.view_editor().boxed(),
    ":toolbar"   => self.view_clock().boxed(),
    ":tracks"    => self.view_tracks().boxed(),
    ":track-add" => self.view_track_add().boxed(),
    ":inputs"    => self.view_inputs().boxed(),
    ":outputs"   => self.view_outputs().boxed(),
    ":scenes"    => self.view_scenes().boxed(),
    ":scene-add" => self.view_scene_add().boxed(),
});
provide_num!(u16: |self: Tek| {
    ":w-sidebar-w" => self.w_sidebar(),
    ":h-sample-h"  => if self.is_editing() { 0 } else { 5 },
    ":w-samples-w" => if self.is_editing() { 4 } else { 11 },
    ":y-samples-y" => if self.is_editing() { 1 } else { 0 },
    ":h-ins"       => self.h_inputs(),
    ":h-outs"      => self.h_outputs(),
    ":y-ins"       => (self.size.h() as u16).saturating_sub(self.h_inputs()),
    ":y-outs"      => (self.size.h() as u16).saturating_sub(self.h_outputs()),
});
macro_rules! per_track {
    ($area:expr;|$self:ident,$track:ident,$index:ident|$content:expr) => {{
        let tracks = ||$self.tracks_sizes($self.is_editing(), $self.editor_w());
        Box::new(move||Align::x(Map::new(tracks, move|(_, $track, x1, x2), $index| {
            let width   = (x2 - x1) as u16;
            let content = Fixed::y(1, $content);
            let styled  = Tui::fg_bg($track.color.lightest.rgb, $track.color.base.rgb, content);
            Either(x2 >= $area, (),
                map_east(x1 as u16, width, Align::y(Fixed::x(width, styled)))) }))).into() }} }
macro_rules! io_header {
    ($self:ident, $key:expr, $label:expr, $count:expr, $content:expr) => {
        (move||{
            let button = $self.button($key, format!("{:10} ({})", $label, $count));
            Bsp::s(Fill::x(Align::w(button)), $content).boxed() }).into() } }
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
    fn view_row <'a> (
        &'a self, w: u16, h: u16, a: impl Content<TuiOut> + 'a, b: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::xy(Align::w(Fixed::x(self.w_sidebar() as u16, a))),
            Fill::xy(Align::c(Fixed::x(w, b)))
        ))
    }
    fn view_inputs (&self) -> impl Content<TuiOut> + use<'_> {
        let fg = Tui::g(224);
        let bg = Tui::g(64);
        let conn = move|conn: &PortConnect|Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg, conn.info()))));
        let header: ThunkBox<_> = io_header!(self, " I ", " midi ins", self.midi_ins.len(),
            Map::new(||self.midi_ins.iter(), move|input, index|map_south(index as u16, 1, Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(input.name())))),
                Map::new(||input.conn().iter(), move|connect, index|map_south(index as u16, 0,
                    Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg, connect.info()))))))))));
        let cells: ThunkBox<_> = per_track!(self.size.w();|self, track, t|{
            let rec = track.player.recording;
            let mon = track.player.monitoring;
            let bg  = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
            let bg2 = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            Bsp::s(
                Self::wrap(bg, fg, Tui::bold(true, Bsp::e(
                    Tui::fg_bg(if rec { White } else { track.color.darkest.rgb }, bg, "Recrd"),
                    Tui::fg_bg(if mon { White } else { track.color.darkest.rgb }, bg, "Monit"),
                ))),
                Map::new(||self.midi_ins.iter(), move|input, index|map_south(index as u16, 1,
                    Self::wrap(bg, fg, Bsp::e(
                        Tui::fg_bg(if rec { White } else { track.color.darkest.rgb  }, bg, "R▞▞▞▞"),
                        Tui::fg_bg(if mon { White } else { track.color.darkest.rgb  }, bg, "M▞▞▞▞"),
                    )))))});
        Tui::bg(Black, self.view_row(self.w(), self.h_inputs(), header, cells))
    }
    fn h_inputs (&self) -> u16 {
        let mut h = 1;
        for midi_in in self.midi_ins.iter() { h += 1 + midi_in.conn().len() as u16 }
        h
    }
    fn view_outputs (&self) -> impl Content<TuiOut> + use<'_> {
        let fg = Tui::g(224);
        let bg = Tui::g(64);
        let conn = move|conn: &PortConnect|Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg, conn.info()))));
        let header: ThunkBox<_> = io_header!(self, " O ", " midi outs", self.midi_outs.len(),
            Map::new(||self.midi_outs.iter(), move|output, index|map_south(index as u16, 0, Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(output.name())))),
                Map::new(||output.conn().iter(), move|connect, index|map_south(index as u16, 0,
                    Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg, connect.info()))))))))));
        let mute = false;
        let solo = false;
        let cells: ThunkBox<_> = per_track!(self.size.w();|self, track, t|{
            let bg  = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
            let bg2 = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            Bsp::s(
                Self::wrap(bg, fg, Tui::bold(true, Bsp::e(
                    Tui::fg_bg(if mute { White } else { track.color.darkest.rgb }, bg, "Play "),
                    Tui::fg_bg(if solo { White } else { track.color.darkest.rgb }, bg, "Solo "),))),
                Map::new(||self.midi_outs.iter(), move|output, index|map_south(index as u16, 1u16,
                    Self::wrap(bg, fg, Bsp::e(
                        Tui::fg_bg(if mute { White } else { track.color.darkest.rgb  }, bg, "P▞▞▞▞"),
                        Tui::fg_bg(if solo { White } else { track.color.darkest.rgb  }, bg, "S▞▞▞▞"))))))});
        Tui::bg(Black, self.view_row(self.w(), self.h_outputs(), header, cells))
    }
    fn h_outputs (&self) -> u16 {
        let mut h = 1;
        for midi_out in self.midi_outs.iter() { h += 1 + midi_out.conn().len() as u16 }
        h
    }
    fn wrap (bg: Color, fg: Color, content: impl Content<TuiOut>) -> impl Content<TuiOut> {
        Bsp::e(Tui::fg_bg(bg, Reset, "▐"), Bsp::w(Tui::fg_bg(bg, Reset, "▌"), Tui::fg_bg(fg, bg, content)))
    }
    fn tracks_sizes <'a> (&'a self, editing: bool, bigger: usize)
        -> impl Iterator<Item=(usize, &'a Track, usize, usize)> + Send + Sync + 'a
    {
        let mut x = 0;
        let active = match self.selected() {
            Selection::Track(t)   if editing => Some(t.saturating_sub(1)),
            Selection::Clip(t, _) if editing => Some(t.saturating_sub(1)),
            _ => None
        };
        self.tracks().iter().enumerate().map(move |(index, track)|{
            let width = if Some(index) == active { bigger } else { track.width.max(8) };
            let data = (index, track, x, x + width);
            x += width + Self::WIDTH_OFFSET;
            data
        })
    }
    fn w_tracks (&self, editing: bool, bigger: usize) -> u16 {
        self.tracks_sizes(editing, bigger).last().map(|(_, _, _, x)|x as u16).unwrap_or(0)
    }
    fn view_tracks (&self) -> impl Content<TuiOut> + use<'_> {
        let height = 1;
        let header: ThunkBox<_> =
            (move||Tui::bg(Tui::g(32), Fill::x(Align::w(self.view_track_add()))).boxed()).into();
        let content: ThunkBox<_> = per_track!(self.size.w();|self, track, t|{
            let active = self.selected().track() == Some(t+1);
            let name   = &track.name;
            let fg     = track.color.lightest.rgb;
            let bg     = if active { track.color.light.rgb } else { track.color.base.rgb };
            let bg2    = Reset;//if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            let bfg    = if active { Rgb(255,255,255) } else { Rgb(0,0,0) };
            Outer(active, Style::default().fg(bfg).bg(bg))
                .enclose(Self::wrap(bg, fg, Tui::bold(true, Fill::x(Align::nw(name)))))
        });
        self.view_row(self.w(), height, header, content)
    }
    fn scenes_sizes (&self, editing: bool, height: usize, larger: usize,)
        -> impl Iterator<Item = (usize, &Scene, usize, usize)> + Send + Sync
    {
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
    fn h_scenes (&self, editing: bool, height: usize, larger: usize) -> u16 {
        self.scenes_sizes(editing, height, larger).last().map(|(_, _, _, y)|y as u16).unwrap_or(0)
    }
    fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let bstyle  = Style::default().fg(Tui::g(0));
        let size_w  = self.size.w();
        let size_h  = self.size.h();
        let editing = self.is_editing();
        let tracks  = move||self.tracks_sizes(editing, self.editor_w());
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        let header_cell = move|t, s, bg: &ItemPalette, last: Option<ItemPalette>, name: Arc<str>|{
            let selected = t && self.selected().scene() == Some(s+1);
            let neighbor = t && self.selected().scene() == Some(s);
            Phat {
                width:    0,
                height:   0,
                selected,
                content:  Tui::bold(true, Bsp::e("🭬", name.clone())),
                colors:   colors(
                    bg, last, selected, neighbor, s == self.scenes.len().saturating_sub(1)
                )
            }
        };
        let header = move||{
            Align::y(Map::new(
                move||self.scenes_sizes(editing, 2, 15).map_while(
                    move|(s, scene, y1, y2)|if y2 > size_h { None } else { Some((s, scene, y1, y2, if s == 0 {
                        None
                    } else {
                        Some(self.scenes[s-1].color)
                    })) }),
                move|(_, scene, y1, y2, last), s| {
                    let height = (1 + y2 - y1) as u16;
                    map_south(y1 as u16, height, Fixed::y(height,
                        header_cell(true, s, &scene.color, last, scene.name.clone()))) })).boxed()
        };
        let content: ThunkBox<_> = per_track!(self.size.w(); |self, track, t|{
            let tab = " Tab ";
            let same_track = selected_track == Some(t+1);
            Map::new(
                move||self.scenes_sizes(editing, 2, 15).map_while(
                    move|(s, scene, y1, y2)|if y2 > size_h { None } else { Some((s, scene, y1, y2, if s == 0 {
                        None
                    } else {
                        Some(self.scenes[s-1].clips[t].as_ref()
                            .map(|c|c.read().unwrap().color)
                            .unwrap_or(ItemPalette::G[32])) })) }),
                move|(_, scene, y1, y2, last), s| {
                    let height = (1 + y2 - y1) as u16;
                    let (fg, bg) = if let Some(clip) = &scene.clips[t] {
                        let clip = clip.read().unwrap();
                        (clip.color.lightest.rgb, clip.color)
                    } else {
                        (Tui::g(96), ItemPalette::G[32])
                    };
                    let selected = same_track && selected_scene == Some(s+1);
                    let neighbor = same_track && selected_scene == Some(s);
                    let active   = editing && selected;
                    map_south(y1 as u16, height, Fixed::y(height, Phat {
                        width:  0,
                        height: 0,
                        selected,
                        content: {
                            let clip = scene.clips[t].clone();
                            let icon = " ⏹ ";
                            let name = clip.map(|c|c.read().unwrap().name.clone());
                            Bsp::a(
                                Fill::xy(Align::nw(Tui::fg(fg, Bsp::e(icon, Bsp::e(Tui::bold(true, name), " "))))),
                                When(active, &self.editor)
                            )
                        },
                        colors: colors(
                            &bg, last, selected, neighbor, s == self.scenes.len().saturating_sub(1)
                        ),
                    }))
                })
        });
        //let border = move|x|Outer(false, bstyle).enclose_bg(x);
        self.view_row(
            self.w(),
            size_h as u16,
            <_ as Into<ThunkBox<_>>>::into(header),
            <_ as Into<ThunkBox<_>>>::into(content),
        )
    }
    fn w (&self) -> u16 {
        self.tracks_sizes(self.is_editing(), self.editor_w())
            .last()
            .map(|x|x.3 as u16)
            .unwrap_or(0)
    }
    fn w_sidebar (&self) -> u16 {
        let w = (self.size.w() / 10);
        let w = w.min(if w > 80 { 20 } else if w > 70 { 18 } else if w > 60 { 16 }
            else if w > 50 { 14 } else if w > 40 { 12 } else { 10 });
        //let w = if self.is_editing() { w / 2 } else { w };
        w as u16
    }
    fn button <'a> (
        &'a self, key: impl Content<TuiOut> + 'a, label: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        let compact = !self.is_editing();
        Tui::bold(true, Bsp::e(
            Margin::x(1, Tui::fg_bg(Tui::g(0), Tui::orange(), key)),
            When::new(compact, Margin::x(1, Tui::fg_bg(Tui::g(255), Tui::g(96), label))),
        ))
    }
    fn view_track_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected.track().unwrap_or(0), self.tracks().len());
        self.fmtd.write().unwrap().trks.update(Some(data),
            rewrite!(buf, "({}/{})", data.0, data.1));
        button(" T ", Bsp::e(" track   ",
            self.fmtd.read().unwrap().trks.view.clone()))
    }
    fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected().scene().unwrap_or(0), self.scenes().len());
        self.fmtd.write().unwrap().scns.update(Some(data),
            rewrite!(buf, "({}/{})", data.0, data.1));
        button(" C-a ", Bsp::e(" add scene ",
            self.fmtd.read().unwrap().scns.view.clone()))
    }
}
fn button <'a> (
    key:   impl Content<TuiOut> + 'a,
    label: impl Content<TuiOut> + 'a
) -> impl Content<TuiOut> + 'a {
    Tui::bold(true, Bsp::e(
        Margin::x(1, Tui::fg_bg(Tui::g(0),   Tui::orange(), key)),
        Margin::x(1, Tui::fg_bg(Tui::g(255), Tui::g(96),    label)),
    ))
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
