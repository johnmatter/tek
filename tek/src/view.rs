use crate::*;
use std::fmt::Write;
#[derive(Debug)] pub(crate) struct ViewCache {
    beat: Arc<RwLock<String>>,
    time: Arc<RwLock<String>>,
    bpm:  Arc<RwLock<String>>,
    sr:   Arc<RwLock<String>>,
    buf:  Arc<RwLock<String>>,
    lat:  Arc<RwLock<String>>,
    stop: Arc<str>,
}
impl Default for ViewCache {
    fn default () -> Self {
        Self {
            beat: Arc::new(RwLock::new(String::with_capacity(16))),
            time: Arc::new(RwLock::new(String::with_capacity(16))),
            bpm:  Arc::new(RwLock::new(String::with_capacity(16))),
            sr:   Arc::new(RwLock::new(String::with_capacity(16))),
            buf:  Arc::new(RwLock::new(String::with_capacity(16))),
            lat:  Arc::new(RwLock::new(String::with_capacity(16))),
            stop: "⏹".into(),
        }
    }
}
view!(TuiOut: |self: Tek| self.size.of(View(self, self.view)); {
    ":editor"  => (&self.editor).boxed(),
    ":pool"    => self.view_pool().boxed(),
    ":sample"  => self.view_sample(self.is_editing()).boxed(),
    ":sampler" => self.view_sampler(self.is_editing(), &self.editor).boxed(),
    ":status"  => self.view_editor().boxed(),
    ":toolbar" => self.view_clock().boxed(),
    ":tracks"  => self.view_tracks().boxed(),
    ":inputs"  => self.view_inputs().boxed(),
    ":outputs" => self.view_outputs().boxed(),
    ":scenes"  => self.view_scenes().boxed(),
    ":scene-add" => Fill::x(Align::x(Fixed::x(23, button(" C-a ", format!(" add scene ({}/{})",
        self.selected().scene().unwrap_or(0),
        self.scenes().len()))))).boxed(),
});
provide_num!(u16: |self: Tek| {
    ":sidebar-w" => self.w_sidebar(),
    ":sample-h"  => if self.is_editing() { 0 } else { 5 },
    ":samples-w" => if self.is_editing() { 4 } else { 11 },
    ":samples-y" => if self.is_editing() { 1 } else { 0 },
    ":pool-w"    => if self.is_editing() { 5 } else {
        let w = self.size.w();
        if w > 60 { 20 } else if w > 40 { 15 } else { 10 }
    } });
macro_rules! per_track {
    (|$self:ident,$track:ident,$index:ident|$content:expr) => {{
        let tracks = ||$self.tracks_sizes($self.is_editing(), $self.editor_w());
        Box::new(move||Align::x(Map::new(tracks, move|(_, $track, x1, x2), $index| {
            let width   = (x2 - x1) as u16;
            let content = Fixed::y(1, $content);
            let styled  = Tui::fg_bg($track.color.lightest.rgb, $track.color.base.rgb, content);
            map_east(x1 as u16, width, Fixed::x(width, styled))
        }))).into()
    }}
}
macro_rules! io_header {
    ($self:ident, $key:expr, $label:expr, $count:expr, $content:expr) => {
        (move||{
            let button = $self.button($key, format!("{:10} ({})", $label, $count));
            Bsp::s(Fill::x(Align::w(button)), $content).boxed()
        }).into()
    }
}
impl Tek {
    fn view_clock (&self) -> impl Content<TuiOut> + use<'_> {
        Outer(false, Style::default().fg(Tui::g(0))).enclose(row!(
            self.view_engine_stats(), " ",
            self.view_play_pause(),   " ",
            self.view_beat_stats(),
        ))
    }
    fn view_beat_stats (&self) -> impl Content<TuiOut> + use<'_> {
        let compact = self.size.w() > 80;
        let clock = self.clock();
        let delta = |start: &Moment|clock.global.usec.get() - start.usec.get();
        let mut fmtd_beat = self.fmtd.beat.write().unwrap();
        let mut fmtd_time = self.fmtd.time.write().unwrap();
        let mut fmtd_bpm  = self.fmtd.bpm.write().unwrap();
        fmtd_beat.clear();
        fmtd_time.clear();
        fmtd_bpm.clear();
        if let Some(now) = clock.started.read().unwrap().as_ref().map(delta) {
            clock.timebase.format_beats_1_to(&mut*fmtd_beat, clock.timebase.usecs_to_pulse(now));
            write!(&mut fmtd_time, "{:.3}s", now/1000000.);
            write!(&mut fmtd_bpm,  "{:.3}", clock.timebase.bpm.get());
        } else {
            write!(&mut fmtd_beat, "-.-.--");
            write!(&mut fmtd_time, "-.---s");
            write!(&mut fmtd_bpm,  "---.---");
        }
        let theme = ItemPalette::G[128];
        Thunk::new(move||Either::new(compact,
            row!(FieldH(theme, "BPM",  self.fmtd.bpm.clone()),
                 FieldH(theme, "Beat", self.fmtd.beat.clone()),
                 FieldH(theme, "Time", self.fmtd.time.clone())),
            row!(FieldV(theme, "BPM",  self.fmtd.bpm.clone()),
                 FieldV(theme, "Beat", self.fmtd.beat.clone()),
                 FieldV(theme, "Time", self.fmtd.time.clone()))))
    }
    fn view_engine_stats (&self) -> impl Content<TuiOut> + use<'_> {
        let compact = self.size.w() > 80;
        let clock   = self.clock();
        let rate    = clock.timebase.sr.get();
        let chunk   = clock.chunk.load(Relaxed);
        let mut fmtd_sr  = self.fmtd.sr.write().unwrap();
        let mut fmtd_buf = self.fmtd.buf.write().unwrap();
        let mut fmtd_lat = self.fmtd.lat.write().unwrap();
        fmtd_sr.clear();
        write!(&mut fmtd_sr, "{}", if compact {format!("{:.1}kHz", rate / 1000.)} else {format!("{:.0}Hz", rate)});
        fmtd_buf.clear();
        write!(&mut fmtd_buf, "{chunk}");
        fmtd_lat.clear();
        write!(&mut fmtd_lat, "{:.1}ms", chunk as f64 / rate * 1000.);
        let theme = ItemPalette::G[128];
        Either::new(compact,
            row!(FieldH(theme, "SR",  self.fmtd.sr.clone()),
                 FieldH(theme, "Buf", self.fmtd.buf.clone()),
                 FieldH(theme, "Lat", self.fmtd.lat.clone())),
            row!(FieldV(theme, "SR",  self.fmtd.sr.clone()),
                 FieldV(theme, "Buf", self.fmtd.buf.clone()),
                 FieldV(theme, "Lat", self.fmtd.lat.clone())))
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
        let compact = self.is_editing();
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
    fn view_scene_add (&self) -> impl Content<TuiOut> + use<'_> {
        button(" C-a ", format!(" add scene ({}/{})",
            self.selected().scene().unwrap_or(0),
            self.scenes().len()))
    }
    fn view_row <'a> (
        &'a self, w: u16, h: u16, a: impl Content<TuiOut> + 'a, b: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::e(
            Fixed::x(self.w_sidebar() as u16, a),
            Fill::x(Align::c(Fixed::xy(w, h, b)))
        ))
    }
    fn view_inputs (&self) -> impl Content<TuiOut> + use<'_> {
        let fg = Tui::g(224);
        let bg = Tui::g(64);
        let h  = 1 + self.midi_ins.len() as u16;
        let header: ThunkBox<_> = io_header!(self, "   I ", " midi ins", self.midi_ins.len(), self.midi_ins().get(0).map(
            move|input: &JackPort<MidiIn>|Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(input.name.clone())))),
                input.connect.get(0).map(|connect|Fill::x(Align::w(Tui::bold(false,
                    Tui::fg_bg(fg, bg, connect.info()))))))));
        let rec = false;
        let mon = false;
        let cells: ThunkBox<_> = per_track!(|self, track, _t|Bsp::s(Tui::bold(true, row!(
            Tui::fg_bg(if rec { White } else { track.color.light.rgb }, track.color.dark.rgb, "Rcrd"),
            Tui::fg_bg(if rec { White } else { track.color.dark.rgb },  track.color.dark.rgb, "▐"),
            Tui::fg_bg(if mon { White } else { track.color.light.rgb }, track.color.dark.rgb, "Mntr"),
        )), row!(
            Tui::fg_bg(if rec { White } else { track.color.light.rgb }, track.color.darker.rgb, "CH**"),
            Tui::fg_bg(if rec { White } else { track.color.dark.rgb },  track.color.darker.rgb, "▐"),
            Tui::fg_bg(if mon { White } else { track.color.light.rgb }, track.color.darker.rgb, "CH**"),
        )));
        self.view_row(self.w(), h, header, cells)
    }
    fn view_outputs (&self) -> impl Content<TuiOut> + use<'_> {
        let fg = Tui::g(224);
        let bg = Tui::g(64);
        let h = 1 + self.midi_outs.len() as u16;
        let header: ThunkBox<_> = io_header!(self, "   O ", " midi outs", self.midi_outs.len(), self.midi_outs().get(0).map(
            move|output: &JackPort<MidiOut>|Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(output.name.clone())))),
                output.connect.get(0).map(|connect|Fill::x(Align::w(Tui::bold(false,
                    Tui::fg_bg(fg, bg, connect.info()))))))));
        let mute = false;
        let solo = false;
        let cells: ThunkBox<_> = per_track!(|self, track, _t|Bsp::s(Tui::bold(true, row!(
            Tui::fg_bg(if mute { White } else { track.color.light.rgb }, track.color.dark.rgb, "Mute"),
            Tui::fg_bg(if mute { White } else { track.color.dark.rgb  }, track.color.dark.rgb, "▐"),
            Tui::fg_bg(if solo { White } else { track.color.light.rgb }, track.color.dark.rgb, "Solo"),
        )), row!(
            Tui::fg_bg(if mute { White } else { track.color.light.rgb  }, track.color.darker.rgb, "CH**"),
            Tui::fg_bg(if mute { White } else { track.color.darker.rgb }, track.color.darker.rgb, "▐"),
            Tui::fg_bg(if solo { White } else { track.color.light.rgb  }, track.color.darker.rgb, "CH**"),
        )));
        self.view_row(self.w(), h, header, cells)
    }
    fn view_tracks (&self) -> impl Content<TuiOut> + use<'_> {
        let h = 1;
        let add_track = ||self.button(" C-t ", format!(" add track ({}/{})",
            self.selected.track().unwrap_or(0),
            self.tracks().len()));
        let header: ThunkBox<_> =
            (move||Tui::bg(Tui::g(32), Fill::x(Align::w(add_track()))).boxed()).into();
        let cells: ThunkBox<_> = per_track!(|self, track, t|{
            let active = self.selected().track() == Some(t+1);
            let name = &track.name;
            let fg   = track.color.lightest.rgb;
            let bg   = if active { track.color.light.rgb } else { track.color.base.rgb };
            let bg2  = if t > 0 { self.tracks()[t - 1].color.base.rgb } else { Reset };
            let bfg  = if active { Rgb(255,255,255) } else { Rgb(0,0,0) };
            let bs   = Style::default().fg(bfg).bg(bg);
            let cell = Bsp::e(
                Tui::fg_bg(bg, bg2, "▐"),
                Tui::fg_bg(fg, bg, Tui::bold(true, Fill::x(Align::nw(name)))));
            Outer(active, bs).enclose(cell)
        });
        self.view_row(self.w(), 1, header, cells)
    }
    fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        let header: ThunkBox<_> = (move||{
            let last_color = Arc::new(RwLock::new(ItemPalette::G[0]));
            let iter = ||self.scenes_sizes(self.is_editing(), 2, 15);
            Map::new(iter, move|(_, scene, y1, y2), i| {
                let cell = phat_sel_3(
                    self.selected().scene() == Some(i),
                    Tui::bold(true, Bsp::e("🭬", &scene.name)),
                    Tui::bold(true, Bsp::e("🭬", &scene.name)),
                    if i == 0 { Some(Reset) }
                        else if self.selected().scene() == Some(i) { None }
                        else { Some(last_color.read().unwrap().base.rgb) },
                    if self.selected().scene() == Some(i+1) { scene.color.light } else { scene.color.base }.rgb,
                    Some(Reset)
                );
                let h = (1 + y2 - y1) as u16;
                *last_color.write().unwrap() = scene.color;
                map_south(y1 as u16, h, Push::y(1, Fixed::y(h,
                    Outer(false, Style::default().fg(Tui::g(0))).enclose(cell))))
            }).boxed()
        }).into();
        let editing = self.is_editing();
        let tracks = move||self.tracks_sizes(editing, self.editor_w());
        let scenes = move||self.scenes_sizes(editing, 2, 15);
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        let border = |x|Outer(false, Style::default().fg(Tui::g(0))).enclose(x);
        let d = 6 + self.midi_ins.len() + self.midi_outs.len();
        let cells: ThunkBox<_> = (move||Align::c(Map::new(tracks, {
            let last_color = Arc::new(RwLock::new(ItemPalette::default()));
            let area = self.size.w().saturating_sub(self.w_sidebar() as usize * 2);
            move|(_, track, x1, x2), t| {
                let last_color = last_color.clone();
                let same_track = selected_track == Some(t+1);
                let w = (x2 - x1) as u16;
                map_east(x1 as u16, w, border(Map::new(scenes, move|(_, scene, y1, y2), s|{
                    let last_color = last_color.clone();
                    Either(x2 >= area, (), Thunk::new(move||{
                        let last_color = last_color.clone();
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

                        //let top = if neighbor { None } else { Some(last_color.read().unwrap().base.rgb) };
                        let top = if s == 0 {
                            Some(Reset)
                        } else if neighbor {
                            Some(last_color.read().unwrap().light.rgb)
                        } else {
                            Some(last_color.read().unwrap().base.rgb)
                        };
                        let mid = if selected { bg.light } else { bg.base }.rgb;
                        let low = Some(Reset);
                        let h = (1 + y2 - y1) as u16;
                        *last_color.write().unwrap() = bg;
                        let tab = " Tab ";
                        let name = if active {
                            self.editor.as_ref()
                                .map(|e|e.clip().as_ref().map(|c|c.clone()))
                                .flatten()
                                .map(|c|c.read().unwrap().name.clone())
                                .unwrap_or_else(||"".into())
                        } else {
                            "edit".into()
                        };
                        let label = move||{
                            let clip = scene.clips[t].clone();
                            let icon = " ⏹ ";
                            let name = clip.map(|c|c.read().unwrap().name.clone());
                            Align::nw(Tui::fg(fg, Bsp::e(icon, Bsp::e(Tui::bold(true, name), " "))))
                        };
                        let area = self.size.h().saturating_sub(d);//self.w_sidebar() as usize * 2);
                        Either(y2 > area, (), map_south(y1 as u16, h, Push::y(1, Fixed::y(h, Either::new(active,
                            Thunk::new(move||Bsp::a(
                                Fill::xy(Align::nw(button(tab, label()))),
                                &self.editor)),
                            Thunk::new(move||Bsp::a(
                                When::new(selected, Fill::y(Align::n(button(tab, "edit")))),
                                phat_sel_3(
                                    selected,
                                    Fill::xy(label()),
                                    Fill::xy(label()),
                                    top, mid, low
                                )
                            )),
                        )))))

                    }))
                }))).boxed()
            }
        })).boxed()).into();
        Outer(false, Style::default().fg(Tui::g(0))).enclose_bg({
            let w = self.w();
            let d = 6 + self.midi_ins.len() + self.midi_outs.len();
            let h = self.size.h().saturating_sub(d) as u16;
            self.view_row(w, h, header, cells)}) }
    fn w (&self) -> u16 {
        self.tracks_sizes(self.is_editing(), self.editor_w())
            .last()
            .map(|x|x.3 as u16)
            .unwrap_or(0)
    }
    fn w_sidebar (&self) -> u16 {
        let w = self.size.w();
        let w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        let w = if self.is_editing() { 8 } else { w };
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
