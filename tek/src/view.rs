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
    last_color: Arc<RwLock<ItemPalette>>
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
            last_color: Arc::new(RwLock::new(ItemPalette::G[0]))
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
    ":sidebar-w" => self.w_sidebar(),
    ":sample-h"  => if self.is_editing() { 0 } else { 5 },
    ":samples-w" => if self.is_editing() { 4 } else { 11 },
    ":samples-y" => if self.is_editing() { 1 } else { 0 },
    ":outs-y"    => self.size.h().saturating_sub(self.midi_outs.len() + 7) as u16,
});
macro_rules! per_track {
    ($area:expr;|$self:ident,$track:ident,$index:ident|$content:expr) => {{
        let tracks = ||$self.tracks_sizes($self.is_editing(), $self.editor_w());
        Box::new(move||Align::x(Map::new(tracks, move|(_, $track, x1, x2), $index| {
            let width   = (x2 - x1) as u16;
            let content = Fixed::y(1, $content);
            let styled  = Tui::fg_bg($track.color.lightest.rgb, $track.color.base.rgb, content);
            Either(x2 >= $area, (),
                map_east(x1 as u16, width, Fixed::x(width, styled))) }))).into() }} }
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
        let compact = self.size.w() > 80;
        let theme   = ItemPalette::G[96];
        Outer(false, Style::default().fg(Tui::g(0))).enclose(row!(
            Thunk::new(move||{
                let fmtd = self.fmtd.read().unwrap();
                Either::new(compact,
                    row!(FieldH(theme, "SR",  fmtd.sr.view.clone()),
                         FieldH(theme, "Buf", fmtd.buf.view.clone()),
                         FieldH(theme, "Lat", fmtd.lat.view.clone())),
                    row!(FieldV(theme, "SR",  fmtd.sr.view.clone()),
                         FieldV(theme, "Buf", fmtd.buf.view.clone()),
                         FieldV(theme, "Lat", fmtd.lat.view.clone()))) }),
            " ",
            self.view_play_pause(),
            " ",
            Thunk::new(move||{
                let fmtd = self.fmtd.read().unwrap();
                Either::new(compact,
                    row!(FieldH(theme, "BPM",  fmtd.bpm.view.clone()),
                         FieldH(theme, "Beat", fmtd.beat.view.clone()),
                         FieldH(theme, "Time", fmtd.time.view.clone())),
                    row!(FieldV(theme, "BPM",  fmtd.bpm.view.clone()),
                         FieldV(theme, "Beat", fmtd.beat.view.clone()),
                         FieldV(theme, "Time", fmtd.time.view.clone()))) }),
        ))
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
        self.editor.as_ref().map(|e|Bsp::e(e.clip_status(), e.edit_status()))
    }
    fn view_pool (&self) -> impl Content<TuiOut> + use<'_> {
        self.pool.as_ref().map(|pool|PoolView(self.is_editing(), pool))
    }
    fn view_row <'a> (
        &'a self, w: u16, h: u16, a: impl Content<TuiOut> + 'a, b: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::x(Align::w(Fixed::xy(self.w_sidebar() as u16, h, a))),
            Fill::x(Align::c(Fixed::xy(w, h, b)))
        ))
    }
    fn view_inputs (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.w();
        let fg = Tui::g(224);
        let bg = Tui::g(64);
        let mut h = 2.max(1 + self.midi_ins.len());
        for midi_in in self.midi_ins.iter() { h += midi_in.conn().len() }
        let conn = move|conn: &PortConnect|{
            Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg, conn.info()))))
        };
        let header: ThunkBox<_> = io_header!(
            self,
            " I ",
            " midi ins",
            self.midi_ins.len(),
            self.midi_ins().get(0).map(move|input: &JackMidiIn|Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(input.name())))),
                input.conn().get(0).map(conn)
            )));
        let rec = false;
        let mon = false;
        let cells: ThunkBox<_> = per_track!(self.size.w();|self, track, t|{
            let bg  = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
            let bg2 = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            Bsp::s(
                Self::wrap(bg, fg, Tui::bold(true, row!(
                    Tui::fg_bg(if rec { White } else { track.color.darkest.rgb }, bg, "Recrd"),
                    Tui::fg_bg(if mon { White } else { track.color.darkest.rgb }, bg, "Monit"),
                ))),
                Self::wrap(bg, fg, row!(
                    Tui::fg_bg(if rec { White } else { track.color.darkest.rgb  }, bg, "P▞▞▞▞"),
                    Tui::fg_bg(if mon { White } else { track.color.darkest.rgb  }, bg, "S▞▞▞▞"),
                ))
            )
        });
        self.view_row(w, h as u16, header, cells)
    }
    fn view_outputs (&self) -> impl Content<TuiOut> + use<'_> {
        let fg = Tui::g(224);
        let bg = Tui::g(64);
        let mut h = 2.max(1 + self.midi_outs.len());
        for midi_out in self.midi_outs.iter() { h += midi_out.conn().len() }
        let header: ThunkBox<_> = io_header!(
            self,
            " O ",
            " midi outs",
            self.midi_outs.len(),
            self.midi_outs().get(0).map(move|output: &JackMidiOut|Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(output.name())))),
                output.conn().get(0).map(|connect|Fill::x(Align::w(Tui::bold(false,
                    Tui::fg_bg(fg, bg, connect.info()))))))));
        let mute = false;
        let solo = false;
        let cells: ThunkBox<_> = per_track!(self.size.w();|self, track, t|{
            let bg  = if self.selected().track() == Some(t+1) { track.color.light.rgb } else { track.color.base.rgb };
            let bg2 = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            Bsp::s(
                Self::wrap(bg, fg, Tui::bold(true, row!(
                    Tui::fg_bg(if mute { White } else { track.color.darkest.rgb }, bg, "Play "),
                    Tui::fg_bg(if solo { White } else { track.color.darkest.rgb }, bg, "Solo "),
                ))),
                Self::wrap(bg, fg, row!(
                    Tui::fg_bg(if mute { White } else { track.color.darkest.rgb  }, bg, "P▞▞▞▞"),
                    Tui::fg_bg(if solo { White } else { track.color.darkest.rgb  }, bg, "S▞▞▞▞"),
                ))
            )
        });
        self.view_row(self.w(), h as u16, header, cells)
    }
    fn wrap (bg: Color, fg: Color, content: impl Content<TuiOut>) -> impl Content<TuiOut> {
        Bsp::e(Tui::fg_bg(bg, Reset, "▐"), Bsp::w(Tui::fg_bg(bg, Reset, "▌"), Tui::fg_bg(fg, bg, content)))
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
    fn view_track_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected.track().unwrap_or(0), self.tracks().len());
        self.fmtd.write().unwrap().trks.update(Some(data),
            rewrite!(buf, "({}/{})", data.0, data.1));
        button(" T ", Bsp::e(" track ",
            self.fmtd.read().unwrap().trks.view.clone()))
    }
    fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        let data = (self.selected().scene().unwrap_or(0), self.scenes().len());
        self.fmtd.write().unwrap().scns.update(Some(data),
            rewrite!(buf, "({}/{})", data.0, data.1));
        button(" C-a ", Bsp::e(" add scene ",
            self.fmtd.read().unwrap().scns.view.clone()))
    }
    fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let bstyle  = Style::default().fg(Tui::g(0));
        let size_w  = self.size.w();
        let size_h  = self.size.h();
        let editing = self.is_editing();
        let tracks  = move||self.tracks_sizes(editing, self.editor_w());
        let scenes  = move||self.scenes_sizes(editing, 2, 15);
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        let header  = move||{
            let last_color = Arc::new(RwLock::new(ItemPalette::G[0]));
            let cell = {
                let last_color = last_color.clone();
                move|i, color: &ItemPalette, name: Arc<str>|phat_sel_3(
                    self.selected().scene() == Some(i),
                    Tui::bold(true, Bsp::e("🭬", name.clone())),
                    Tui::bold(true, Bsp::e("🭬", name)),
                    if i == 0 { Some(Reset) }
                        else if self.selected().scene() == Some(i) { None }
                        else { Some(last_color.read().unwrap().base.rgb) },
                    if self.selected().scene() == Some(i+1) { color.light } else { color.base }.rgb,
                    Some(Reset)
                )
            };
            Map::new(scenes, move|(_, scene, y1, y2), s| {
                let height = (1 + y2 - y1) as u16;
                let cell = cell(s, &scene.color, scene.name.clone());
                *last_color.write().unwrap() = scene.color;
                Either(y2 > size_h, (), map_south(y1 as u16, height,
                    Push::y(1, Fixed::y(height, Outer(false, bstyle)
                        .enclose(cell)))))
            }).boxed()
        };
        let content: ThunkBox<_> = per_track!(self.size.w(); |self, track, t|{
            let tab = " Tab ";
            let last_color = self.fmtd.read().unwrap().last_color.clone();
            let same_track = selected_track == Some(t+1);
            Map::new(scenes, move|(_, scene, y1, y2), s| {
                let height = (1 + y2 - y1) as u16;
                let last_color = last_color.clone();
                Thunk::new(move||{
                    let mut fg = Tui::g(64);
                    let mut bg = ItemPalette::G[32];
                    if let Some(clip) = &scene.clips[t] {
                        let clip = clip.read().unwrap();
                        fg = clip.color.lightest.rgb;
                        bg = clip.color
                    };
                    // weird offsetting:
                    let selected = same_track && selected_scene == Some(s+1);
                    let neighbor = same_track && selected_scene == Some(s);
                    let active = editing && selected;
                    let top = if s == 0 {
                        Some(Reset)
                    } else if neighbor {
                        Some(last_color.read().unwrap().light.rgb)
                    } else {
                        Some(last_color.read().unwrap().base.rgb)
                    };
                    let mid = if selected { bg.light } else { bg.base }.rgb;
                    *last_color.write().unwrap() = bg;
                    let name = if active {
                        self.editor.as_ref()
                            .map(|e|e.clip().as_ref().map(|c|c.clone()))
                            .flatten()
                            .map(|c|c.read().unwrap().name.clone())
                            .unwrap_or_else(||"".into())
                    } else {
                        self.fmtd.read().unwrap().edit.clone()
                    };
                    let label = move||{
                        let clip = scene.clips[t].clone();
                        let icon = " ⏹ ";
                        let name = clip.map(|c|c.read().unwrap().name.clone());
                        Align::nw(Tui::fg(fg, Bsp::e(icon, Bsp::e(Tui::bold(true, name), " "))))};
                    let editor = Thunk::new(move||Bsp::a(
                        Fill::xy(Align::nw(button(tab, label()))),
                        &self.editor));
                    let cell = Thunk::new(move||Bsp::a(
                        When::new(selected, Fill::y(Align::n(button(tab, "edit")))),
                        phat_sel_3(
                            selected,
                            label(),
                            label(),
                            top,
                            mid,
                            Some(Reset)
                        )));

                    Either(y2 > size_h, (), map_south(y1 as u16, height,
                        Push::y(1, Fixed::y(height, Outer(false, bstyle)
                            .enclose(Either::new(active, editor, cell))))))
                })
            })
        });
        let border = move|x|Outer(false, bstyle).enclose_bg(x);
        border(self.view_row(
            self.w(),
            size_h as u16,
            <_ as Into<ThunkBox<_>>>::into(header),
            <_ as Into<ThunkBox<_>>>::into(content),
        ))
    }
    fn w (&self) -> u16 {
        self.tracks_sizes(self.is_editing(), self.editor_w())
            .last()
            .map(|x|x.3 as u16)
            .unwrap_or(0)
    }
    fn w_sidebar (&self) -> u16 {
        let w = self.size.w();
        let w = if w > 80 { 20 } else if w > 70 { 18 } else if w > 60 { 16 }
            else if w > 50 { 14 } else if w > 40 { 12 } else { 10 };
        let w = if self.is_editing() { w / 2 } else { w };
        w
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
