use crate::*;
use ClockCommand::{Play, Pause};
use self::ArrangerCommand as Cmd;
/// Root view for standalone `tek_arranger`
pub struct Arranger {
    pub jack:      Arc<RwLock<JackConnection>>,
    pub midi_ins:  Vec<JackPort<MidiIn>>,
    pub midi_outs: Vec<JackPort<MidiOut>>,
    pub clock:     Clock,
    pub pool:      PoolModel,
    pub tracks:    Vec<ArrangerTrack>,
    pub scenes:    Vec<ArrangerScene>,
    pub splits:    [u16;2],
    pub selected:  ArrangerSelection,
    pub color:     ItemPalette,
    pub size:      Measure<TuiOut>,
    pub note_buf:  Vec<u8>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub editor:    MidiEditor,
    pub editing:   AtomicBool,
    pub perf:      PerfModel,
    pub compact:   bool,
}
render!(TuiOut: (self: Arranger) => self.size.of(EdnView::from_source(self, Self::EDN)));
impl EdnViewData<TuiOut> for &Arranger {
    fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        use EdnItem::*;
        let tracks_w = self.tracks_with_sizes().last().unwrap().3 as u16;
        match item {
            Nil             => Box::new(()),
            Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            Sym(":editor")  => (&self.editor).boxed(),
            Sym(":pool")    => self.pool().boxed(),
            Sym(":status")  => self.status().boxed(),
            Sym(":toolbar") => self.toolbar().boxed(),
            Sym(":tracks")  => self.track_row(tracks_w).boxed(),
            Sym(":scenes")  => self.scene_row(tracks_w).boxed(),
            Sym(":inputs")  => self.input_row(tracks_w).boxed(),
            Sym(":outputs") => self.output_row(tracks_w).boxed(),
            _ => panic!("no content for {item:?}")
        }
    }
}
impl Arranger {
    const EDN: &'static str = include_str!("arranger.edn");
    pub const LEFT_SEP: char = '▎';
    pub const TRACK_MIN_WIDTH: usize = 9;

    fn toolbar (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(2, Align::x(TransportView::new(true, &self.clock))))
    }
    fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        Align::e(Fixed::x(self.sidebar_w(), PoolView(self.compact, &self.pool)))
    }
    fn status (&self) -> impl Content<TuiOut> + use<'_> {
        Bsp::e(self.editor.clip_status(), self.editor.edit_status())
    }
    fn is_editing (&self) -> bool {
        !self.pool.visible
    }
    fn sidebar_w (&self) -> u16 {
        let w = self.size.w();
        let w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        let w = if self.pool.visible { w } else { 8 };
        w
    }
    fn editor_w (&self) -> usize {
        //self.editor.note_len() / self.editor.note_zoom().get()
        (5 + (self.editor.time_len().get() / self.editor.time_zoom().get()))
            .min(self.size.w().saturating_sub(20))
            .max(16)
        //self.editor.time_axis().get().max(16)
        //50
    }
    pub fn scenes_with_sizes (&self, h: usize)
        -> impl Iterator<Item = (usize, &ArrangerScene, usize, usize)>
    {
        let mut y = 0;
        let editing = self.is_editing();
        let (selected_track, selected_scene) = match self.selected {
            ArrangerSelection::Clip(t, s) => (Some(t), Some(s)),
            _ => (None, None)
        };
        self.scenes.iter().enumerate().map(move|(s, scene)|{
            let active = editing && selected_track.is_some() && selected_scene == Some(s);
            let height = if active { 15 } else { h };
            let data   = (s, scene, y, y + height);
            y += height;
            data
        })
    }
    pub fn tracks_with_sizes (&self)
        -> impl Iterator<Item = (usize, &ArrangerTrack, usize, usize)>
    {
        tracks_with_sizes(self.tracks.iter(), match self.selected {
            ArrangerSelection::Track(t)   if self.is_editing() => Some(t),
            ArrangerSelection::Clip(t, _) if self.is_editing() => Some(t),
            _ => None
        }, self.editor_w())
    }

    fn play_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        let h = 2;
        Fixed::y(h, Bsp::e(
            Fixed::xy(self.sidebar_w() as u16, h, self.play_header()),
            Fill::x(Align::c(Fixed::xy(tracks_w, h, self.play_cells())))
        ))
    }
    fn play_header (&self) -> BoxThunk<TuiOut> {
        (||Tui::bold(true, Tui::fg(TuiTheme::g(128), "Playing")).boxed()).into()
    }
    fn play_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            //let color = track.color;
            let color: ItemPalette = track.color.dark.into();
            let timebase = self.clock().timebase();
            let value = Tui::fg_bg(color.lightest.rgb, color.base.rgb,
                if let Some((_, Some(clip))) = track.player.play_clip().as_ref() {
                    let length  = clip.read().unwrap().length;
                    let elapsed = track.player.pulses_since_start().unwrap() as usize;
                    format!("+{:>}", timebase.format_beats_1_short((elapsed % length) as f64))
                } else {
                    String::new()
                });
            let cell = Bsp::s(value, phat_hi(color.dark.rgb, color.darker.rgb));
            Tui::bg(color.base.rgb, map_east(x1 as u16, (x2 - x1) as u16, cell))
        })).boxed()).into()
    }

    fn next_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        let h = 2;
        Fixed::y(h, Bsp::e(
            Fixed::xy(self.sidebar_w() as u16, h, self.next_header()),
            Fill::x(Align::c(Fixed::xy(tracks_w, h, self.next_cells())))
        ))
    }
    fn next_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (||Tui::bold(true, Tui::fg(TuiTheme::g(128), "Next")).boxed()).into()
    }
    fn next_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            let color: ItemPalette = track.color;
            let color: ItemPalette = track.color.dark.into();
            let current  = &self.clock().playhead;
            let timebase = &current.timebase;
            let cell = Self::cell(color, Tui::bold(true, {
                let mut result = String::new();
                if let Some((t, _)) = track.player.next_clip().as_ref() {
                    let target  = t.pulse.get();
                    let current = current.pulse.get();
                    if target > current {
                        result = format!("-{:>}", timebase.format_beats_0_short(target - current))
                    }
                }
                result
            }));
            let cell = Tui::fg_bg(color.lightest.rgb, color.base.rgb, cell);
            let cell = Bsp::s(cell, phat_hi(color.dark.rgb, color.darker.rgb));
            Tui::bg(color.base.rgb, map_east(x1 as u16, (x2 - x1) as u16, cell))
        })).boxed()).into()
    }
    /// beats until switchover
    fn cell_until_next (track: &ArrangerTrack, current: &Arc<Moment>)
        -> Option<impl Content<TuiOut>>
    {
        let timebase = &current.timebase;
        let mut result = String::new();
        if let Some((t, _)) = track.player.next_clip().as_ref() {
            let target  = t.pulse.get();
            let current = current.pulse.get();
            if target > current {
                result = format!("-{:>}", timebase.format_beats_0_short(target - current))
            }
        }
        Some(result)
    }

    fn track_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        let h = 3;
        let border = |x|x;//Rugged(Style::default().fg(Color::Rgb(0,0,0)).bg(Color::Reset)).enclose2(x);
        Fixed::y(h, Bsp::e(
            Fixed::xy(self.sidebar_w() as u16, h, self.track_header()),
            Fill::x(Align::c(Fixed::xy(tracks_w, h, border(self.track_cells()))))
        ))
    }
    fn track_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (||Tui::bold(true, Bsp::s(
            row!(
                Tui::fg(TuiTheme::g(128), "add "),
                Tui::fg(TuiTheme::orange(), "t"),
                Tui::fg(TuiTheme::g(128), "rack"),
            ),
            row!(
                Tui::fg(TuiTheme::orange(), "a"),
                Tui::fg(TuiTheme::g(128), "dd scene"),
            ),
        ).boxed())).into()
    }
    fn track_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        let iter = ||self.tracks_with_sizes();
        (move||Align::x(Map::new(iter, move|(_, track, x1, x2), i| {
            let name   = Push::x(1, &track.name);
            let color  = track.color;
            let fg     = color.lightest.rgb;
            let bg     = color.base.rgb;
            let active = self.selected.track() == Some(i);
            let bfg    = if active { Color::Rgb(255,255,255) } else { Color::Rgb(0,0,0) };
            let border = Style::default().fg(bfg).bg(bg);
            Tui::bg(bg, map_east(x1 as u16, (x2 - x1) as u16,
                Outer(border).enclose(Tui::fg_bg(fg, bg, Tui::bold(true, Fill::x(Align::x(name)))))
            ))
        })).boxed()).into()
    }

    fn input_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        let h = 2 + self.midi_ins[0].connect.len() as u16;
        Fixed::y(h, Bsp::e(
            Fixed::xy(self.sidebar_w() as u16, h, self.input_header()),
            Fill::x(Align::c(Fixed::xy(tracks_w, h, self.input_cells())))
        ))
    }
    fn input_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (||Bsp::s(
            Tui::bold(true, row!(
                Tui::fg(TuiTheme::g(128), "midi "),
                Tui::fg(TuiTheme::orange(), "I"),
                Tui::fg(TuiTheme::g(128), "ns"),
            )),
            Bsp::s(
                Fill::x(Tui::bold(true,  Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64),
                    Align::w(&self.midi_ins[0].name)))),
                self.midi_ins.get(0)
                    .and_then(|midi_in|midi_in.connect.get(0))
                    .map(|connect|Fill::x(Align::w(
                        Tui::bold(false, Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64), connect.info())))))
            )
        ).boxed()).into()
    }
    fn input_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            let w = (x2 - x1) as u16;
            let color: ItemPalette = track.color.dark.into();
            map_east(x1 as u16, w, Fixed::x(w, Self::cell(color, Bsp::n(
                Self::rec_mon(color.base.rgb, false, false),
                phat_hi(color.base.rgb, color.dark.rgb)
            ))))
        })).boxed()).into()
    }
    fn rec_mon (bg: Color, rec: bool, mon: bool) -> impl Content<TuiOut> {
        row!(
          Tui::fg_bg(if rec { Color::Red   } else { bg }, bg, "▐"),
          Tui::fg_bg(if rec { Color::White } else { Color::Rgb(0,0,0) }, bg, "REC"),
          Tui::fg_bg(if rec { Color::White } else { bg }, bg, "▐"),
          Tui::fg_bg(if mon { Color::White } else { Color::Rgb(0,0,0) }, bg, "MON"),
          Tui::fg_bg(if mon { Color::White } else { bg }, bg, "▌"),
        )
    }

    fn output_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        let h = 2 + self.midi_outs[0].connect.len() as u16;
        Fixed::y(h, Bsp::e(
            Fixed::xy(self.sidebar_w() as u16, h, self.output_header()),
            Fill::x(Align::c(Fixed::xy(tracks_w, h, self.output_cells())))
        ))
    }
    fn output_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (||Bsp::s(
            Tui::bold(true, row!(
                Tui::fg(TuiTheme::g(128), "midi "),
                Tui::fg(TuiTheme::orange(), "O"),
                Tui::fg(TuiTheme::g(128), "uts"),
            )),
            Bsp::s(
                Fill::x(Tui::bold(true,  Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64),
                    Align::w(&self.midi_outs[0].name)))),
                self.midi_outs.get(0)
                    .and_then(|midi_out|midi_out.connect.get(0))
                    .map(|connect|Fill::x(Align::w(
                        Tui::bold(false, Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64), connect.info())))))
            ),
        ).boxed()).into()
    }
    fn output_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            let w = (x2 - x1) as u16;
            let color: ItemPalette = track.color.dark.into();
            map_east(x1 as u16, w, Fixed::x(w, Self::cell(color, Bsp::n(
                Self::mute_solo(color.base.rgb, false, false),
                phat_hi(color.dark.rgb, color.darker.rgb)
            ))))
        })).boxed()).into()
    }
    fn mute_solo (bg: Color, mute: bool, solo: bool) -> impl Content<TuiOut> {
        row!(
          Tui::fg_bg(if mute { Color::White } else { Color::Rgb(0,0,0) }, bg, "MUTE"),
          Tui::fg_bg(if mute { Color::White } else { bg }, bg, "▐"),
          Tui::fg_bg(if solo { Color::White } else { Color::Rgb(0,0,0) }, bg, "SOLO"),
        )
    }

    fn scene_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        let h = (self.size.h() as u16).saturating_sub(8).max(8);
        let border = |x|x;//Skinny(Style::default().fg(Color::Rgb(0,0,0)).bg(Color::Reset)).enclose2(x);
        Bsp::e(
            Tui::bg(Color::Reset, Fixed::xy(self.sidebar_w() as u16, h, self.scene_headers())),
            Tui::bg(Color::Reset, Fill::x(Align::c(Fixed::xy(tracks_w, h, border(self.scene_cells())))))
        )
    }
    fn scene_headers <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (||{
            let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
            let selected = self.selected.scene();
            Fill::y(Align::c(Map::new(||self.scenes_with_sizes(2), move|(_, scene, y1, y2), i| {
                let h      = (y2 - y1) as u16;
                let name   = format!("🭬{}", &scene.name);
                let color  = scene.color;
                let active = selected == Some(i);
                let mid    = if active { color.light } else { color.base };
                let top    = Some(last_color.read().unwrap().base.rgb);
                let cell   = phat_sel_3(
                    active,
                    Tui::bold(true, name.clone()),
                    Tui::bold(true, name),
                    top,
                    mid.rgb,
                    Color::Rgb(0, 0, 0)
                );
                *last_color.write().unwrap() = color;
                map_south(y1 as u16, h + 1, Fixed::y(h + 1, cell))
            }))).boxed()
        }).into()
    }
    fn scene_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        let editing = self.is_editing();
        let tracks  = move||self.tracks_with_sizes();
        let scenes  = ||self.scenes_with_sizes(2);
        let selected_track = self.selected.track();
        let selected_scene = self.selected.scene();
        (move||Fill::y(Align::c(Map::new(tracks, move|(_, track, x1, x2), t| {
            let w = (x2 - x1) as u16;
            let color: ItemPalette = track.color.dark.into();
            let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
            let cells = Map::new(scenes, move|(_, scene, y1, y2), s| {
                let h = (y2 - y1) as u16;
                let color = scene.color;
                let (name, fg, bg) = if let Some(c) = &scene.clips[t] {
                    let c = c.read().unwrap();
                    (c.name.to_string(), c.color.lightest.rgb, c.color.base.rgb)
                } else {
                    ("⏹ ".to_string(), TuiTheme::g(64), TuiTheme::g(32))
                };
                let last   = last_color.read().unwrap().clone();
                let active = editing && selected_scene == Some(s) && selected_track == Some(t);
                let editor = Thunk::new(||&self.editor);
                let cell   = Thunk::new(move||phat_sel_3(
                    selected_track == Some(t) && selected_scene == Some(s),
                    Tui::fg(fg, Push::x(1, Tui::bold(true, name.to_string()))),
                    Tui::fg(fg, Push::x(1, Tui::bold(true, name.to_string()))),
                    if selected_track == Some(t) && selected_scene.map(|s|s+1) == Some(s) {
                        None
                    } else {
                        Some(bg.into())
                    },
                    bg.into(),
                    bg.into(),
                ));
                let cell = Either(active, editor, cell);
                *last_color.write().unwrap() = bg.into();
                map_south(
                    y1 as u16,
                    h + 1,
                    Fill::x(Fixed::y(h + 1, cell))
                )
            });
            let column = Fixed::x(w, Tui::bg(Color::Reset, Align::y(cells)).boxed());
            Fixed::x(w, map_east(x1 as u16, w, column))
        }))).boxed()).into()
    }
    fn cell_clip <'a> (
        scene: &'a ArrangerScene, index: usize, track: &'a ArrangerTrack, w: u16, h: u16
    ) -> impl Content<TuiOut> + use<'a> {
        scene.clips.get(index).map(|clip|clip.as_ref().map(|clip|{
            let clip = clip.read().unwrap();
            let mut bg = TuiTheme::border_bg();
            let name   = clip.name.to_string();
            let max_w  = name.len().min((w as usize).saturating_sub(2));
            let color  = clip.color;
            bg = color.dark.rgb;
            if let Some((_, Some(ref playing))) = track.player.play_clip() {
                if *playing.read().unwrap() == *clip {
                    bg = color.light.rgb
                }
            };
            Fixed::xy(w, h, &Tui::bg(bg, Push::x(1, Fixed::x(w, &name.as_str()[0..max_w]))));
        }))
    }

    fn track_column_separators <'a> (&'a self) -> impl Content<TuiOut> + 'a {
        let scenes_w = 16;//.max(SCENES_W_OFFSET + ArrangerScene::longest_name(&self.scenes) as u16);
        let fg = Color::Rgb(64,64,64);
        Map::new(move||self.tracks_with_sizes(), move|(_n, _track, x1, x2), _i|{
            Push::x(scenes_w, map_east(x1 as u16, (x2 - x1) as u16,
                Fixed::x((x2 - x1) as u16, Tui::fg(fg, RepeatV(&"·")))))
        })
    }

    pub fn track_widths (tracks: &[ArrangerTrack]) -> Vec<(usize, usize)> {
        let mut widths = vec![];
        let mut total = 0;
        for track in tracks.iter() {
            let width = track.width;
            widths.push((width, total));
            total += width;
        }
        widths.push((0, total));
        widths
    }

    fn scene_row_sep <'a> (&'a self) -> impl Content<TuiOut> + 'a {
        let fg = Color::Rgb(255,255,255);
        Map::new(move||self.scenes_with_sizes(1), |_, _|"")
        //Map(||rows.iter(), |(_n, _scene, y1, _y2), _i| {
            //let y = to.area().y() + (y / PPQ) as u16 + 1;
            //if y >= to.buffer.area.height { break }
            //for x in to.area().x()..to.area().x2().saturating_sub(2) {
                ////if x < to.buffer.area.x && y < to.buffer.area.y {
                    //if let Some(cell) = to.buffer.cell_mut(ratatui::prelude::Position::from((x, y))) {
                        //cell.modifier = Modifier::UNDERLINED;
                        //cell.underline_color = fg;
                    //}
                ////}
            //}
        //})
    }

    //pub fn scene_heights (scenes: &[ArrangerScene], factor: usize) -> Vec<(usize, usize)> {
        //let mut total = 0;
        //if factor == 0 {
            //scenes.iter().map(|scene|{
                //let pulses = scene.pulses().max(PPQ);
                //total += pulses;
                //(pulses, total - pulses)
            //}).collect()
        //} else {
            //(0..=scenes.len()).map(|i|{
                //(factor*PPQ, factor*PPQ*i)
            //}).collect()
        //}
    //}
    //fn cursor (&self) -> impl Content<TuiOut> + '_ {
        //let color    = self.color;
        //let bg       = color.lighter.rgb;//Color::Rgb(0, 255, 0);
        //let selected = self.selected();
        //let cols     = Arranger::track_widths(&self.tracks);
        //let rows     = Arranger::scene_heights(&self.scenes, 1);
        //let scenes_w = 16.max(SCENES_W_OFFSET + ArrangerScene::longest_name(&self.scenes) as u16);
        //let focused  = true;
        //let reticle  = Reticle(Style {
            //fg:              Some(self.color.lighter.rgb),
            //bg:              None,
            //underline_color: None,
            //add_modifier:    Modifier::empty(),
            //sub_modifier:    Modifier::DIM
        //});
        //RenderThunk::new(move|to: &mut TuiOut|{
            //let area = to.area();
            //let [x, y, w, h] = area.xywh();
            //let mut track_area: Option<[u16;4]> = match selected {
                //ArrangerSelection::Track(t) | ArrangerSelection::Clip(t, _) => Some([
                    //x + scenes_w + cols[t].1 as u16, y,
                    //cols[t].0 as u16,  h,
                //]),
                //_ => None
            //};
            //let mut scene_area: Option<[u16;4]> = match selected {
                //ArrangerSelection::Scene(s) | ArrangerSelection::Clip(_, s) => Some([
                    //x, y + HEADER_H + (rows[s].1 / PPQ) as u16,
                    //w, (rows[s].0 / PPQ) as u16
                //]),
                //_ => None
            //};
            //let mut clip_area: Option<[u16;4]> = match selected {
                //ArrangerSelection::Clip(t, s) => Some([
                    //(scenes_w + x + cols[t].1 as u16).saturating_sub(1),
                    //HEADER_H + y + (rows[s].1/PPQ) as u16,
                    //cols[t].0 as u16 + 2,
                    //(rows[s].0 / PPQ) as u16
                //]),
                //_ => None
            //};
            //if let Some([x, y, width, height]) = track_area {
                //to.fill_fg([x,         y, 1, height], bg);
                //to.fill_fg([x + width, y, 1, height], bg);
            //}
            //if let Some([_, y, _, height]) = scene_area {
                //to.fill_ul([x, y - 1,          w, 1], bg);
                //to.fill_ul([x, y + height - 1, w, 1], bg);
            //}
            //if focused {
                //to.place(if let Some(clip_area) = clip_area {
                    //clip_area
                //} else if let Some(track_area) = track_area {
                    //track_area.clip_h(HEADER_H)
                //} else if let Some(scene_area) = scene_area {
                    //scene_area.clip_w(scenes_w)
                //} else {
                    //area.clip_w(scenes_w).clip_h(HEADER_H)
                //}, &reticle)
            //};
        //})
    //}

    /// A 1-row cell.
    fn cell <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
        Tui::fg_bg(color.lightest.rgb, color.base.rgb, Fixed::y(1, field))
    }
}
/// A phat line
pub fn phat_lo (fg: Color, bg: Color) -> impl Content<TuiOut> {
    Fixed::y(1, Tui::fg_bg(fg, bg, RepeatH(&"▄")))
}
/// A phat line
pub fn phat_hi (fg: Color, bg: Color) -> impl Content<TuiOut> {
    Fixed::y(1, Tui::fg_bg(fg, bg, RepeatH(&"▀")))
}
/// A cell that is 3-row on its own, but stacks, giving (N+1)*2 rows per N cells.
pub fn phat_cell <T: Content<TuiOut>> (
    color: ItemPalette, last: ItemPalette, field: T
) -> impl Content<TuiOut> {
    Bsp::s(phat_lo(color.base.rgb, last.base.rgb),
        Bsp::n(phat_hi(color.base.rgb, last.base.rgb),
            Fixed::y(1, Fill::x(Tui::fg_bg(color.lightest.rgb, color.base.rgb, field))),
        )
    )
}
pub fn phat_cell_3 <T: Content<TuiOut>> (
    field: T, top: Color, middle: Color, bottom: Color
) -> impl Content<TuiOut> {
    Bsp::s(phat_lo(middle, top),
        Bsp::n(phat_hi(middle, bottom),
            Fill::y(Fill::x(Tui::bg(middle, field))),
        )
    )
}
pub fn phat_sel_3 <T: Content<TuiOut>> (
    selected: bool, field_1: T, field_2: T, top: Option<Color>, middle: Color, bottom: Color
) -> impl Content<TuiOut> {
    let border = Style::default().fg(Color::Rgb(255,255,255)).bg(middle);
    Either(selected,
        Tui::bg(middle, Outer(border).enclose(Align::w(Bsp::s("", Bsp::n("", Fill::y(field_1)))))),
        Bsp::s(Fixed::y(1, top.map(|top|phat_lo(middle, top))),
            Bsp::n(Fixed::y(1, phat_hi(middle, bottom)),
                Fill::xy(Tui::bg(middle, field_2)),
            )
        )
    )
}
has_clock!(|self: Arranger|&self.clock);
has_clips!(|self: Arranger|self.pool.clips);
has_editor!(|self: Arranger|self.editor);
impl Arranger {
    pub fn activate (&mut self) -> Usually<()> {
        if let ArrangerSelection::Scene(s) = self.selected {
            for (t, track) in self.tracks.iter_mut().enumerate() {
                let clip = self.scenes[s].clips[t].clone();
                if track.player.play_clip.is_some() || clip.is_some() {
                    track.player.enqueue_next(clip.as_ref());
                }
            }
            if self.clock().is_stopped() {
                self.clock().play_from(Some(0))?;
            }
        } else if let ArrangerSelection::Clip(t, s) = self.selected {
            let clip = self.scenes[s].clips[t].clone();
            self.tracks[t].player.enqueue_next(clip.as_ref());
        };
        Ok(())
    }
    pub fn selected_clip (&self) -> Option<Arc<RwLock<MidiClip>>> {
        self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    }
    pub fn toggle_loop (&mut self) {
        if let Some(clip) = self.selected_clip() {
            clip.write().unwrap().toggle_loop()
        }
    }
    pub fn randomize_color (&mut self) {
        match self.selected {
            ArrangerSelection::Mix        => { self.color = ItemPalette::random() },
            ArrangerSelection::Track(t)   => { self.tracks[t].color = ItemPalette::random() },
            ArrangerSelection::Scene(s)   => { self.scenes[s].color = ItemPalette::random() },
            ArrangerSelection::Clip(t, s) => if let Some(clip) = &self.scenes[s].clips[t] {
                clip.write().unwrap().color = ItemPalette::random();
            }
        }
    }
}

//pub struct ArrangerVCursor {
    //cols:     Vec<(usize, usize)>,
    //rows:     Vec<(usize, usize)>,
    //color:    ItemPalette,
    //reticle:  Reticle,
    //selected: ArrangerSelection,
    //scenes_w: u16,
//}

//pub(crate) const HEADER_H:        u16 = 0; // 5
//pub(crate) const SCENES_W_OFFSET: u16 = 0;
//from!(|args:(&Arranger, usize)|ArrangerVCursor = Self {
    //cols:     Arranger::track_widths(&args.0.tracks),
    //rows:     Arranger::scene_heights(&args.0.scenes, args.1),
    //selected: args.0.selected(),
    //scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(&args.0.scenes) as u16,
    //color:    args.0.color,
    //reticle:  Reticle(Style {
        //fg:              Some(args.0.color.lighter.rgb),
        //bg:              None,
        //underline_color: None,
        //add_modifier:    Modifier::empty(),
        //sub_modifier:    Modifier::DIM
    //}),
//});
//impl Content<TuiOut> for ArrangerVCursor {
    //fn render (&self, to: &mut TuiOut) {
        //let area     = to.area();
        //let focused  = true;
        //let selected = self.selected;
        //let get_track_area = |t: usize| [
            //self.scenes_w + area.x() + self.cols[t].1 as u16, area.y(),
            //self.cols[t].0 as u16, area.h(),
        //];
        //let get_scene_area = |s: usize| [
            //area.x(), HEADER_H + area.y() + (self.rows[s].1 / PPQ) as u16,
            //area.w(), (self.rows[s].0 / PPQ) as u16
        //];
        //let get_clip_area = |t: usize, s: usize| [
            //(self.scenes_w + area.x() + self.cols[t].1 as u16).saturating_sub(1),
            //HEADER_H + area.y() + (self.rows[s].1/PPQ) as u16,
            //self.cols[t].0 as u16 + 2,
            //(self.rows[s].0 / PPQ) as u16
        //];
        //let mut track_area: Option<[u16;4]> = None;
        //let mut scene_area: Option<[u16;4]> = None;
        //let mut clip_area:  Option<[u16;4]> = None;
        //let area = match selected {
            //ArrangerSelection::Mix => area,
            //ArrangerSelection::Track(t) => {
                //track_area = Some(get_track_area(t));
                //area
            //},
            //ArrangerSelection::Scene(s) => {
                //scene_area = Some(get_scene_area(s));
                //area
            //},
            //ArrangerSelection::Clip(t, s) => {
                //track_area = Some(get_track_area(t));
                //scene_area = Some(get_scene_area(s));
                //clip_area  = Some(get_clip_area(t, s));
                //area
            //},
        //};
        //let bg = self.color.lighter.rgb;//Color::Rgb(0, 255, 0);
        //if let Some([x, y, width, height]) = track_area {
            //to.fill_fg([x,         y, 1, height], bg);
            //to.fill_fg([x + width, y, 1, height], bg);
        //}
        //if let Some([_, y, _, height]) = scene_area {
            //to.fill_ul([area.x(), y - 1,          area.w(), 1], bg);
            //to.fill_ul([area.x(), y + height - 1, area.w(), 1], bg);
        //}
        //if focused {
            //to.place(if let Some(clip_area) = clip_area {
                //clip_area
            //} else if let Some(track_area) = track_area {
                //track_area.clip_h(HEADER_H)
            //} else if let Some(scene_area) = scene_area {
                //scene_area.clip_w(self.scenes_w)
            //} else {
                //area.clip_w(self.scenes_w).clip_h(HEADER_H)
            //}, &self.reticle)
        //};
    //}
//}
//impl Arranger {
    //fn render_mode (state: &Self) -> impl Content<TuiOut> + use<'_> {
        //match state.mode {
            //ArrangerMode::H => todo!("horizontal arranger"),
            //ArrangerMode::V(factor) => Self::render_mode_v(state, factor),
        //}
    //}
//}
//render!(TuiOut: (self: Arranger) => {
    //let pool_w = if self.pool.visible { self.splits[1] } else { 0 };
    //let color  = self.color;
    //let layout = Bsp::a(Fill::xy(ArrangerStatus::from(self)),
        //Bsp::n(Fixed::x(pool_w, PoolView(self.pool.visible, &self.pool)),
        //Bsp::n(TransportView::new(true, &self.clock),
        //Bsp::s(Fixed::y(1, MidiEditStatus(&self.editor)),
        //Bsp::n(Fill::x(Fixed::y(20,
            //Bsp::a(Fill::xy(Tui::bg(color.darkest.rgb, "background")),
            //Bsp::a(
                //Fill::xy(Outer(Style::default().fg(color.dark.rgb).bg(color.darkest.rgb))),
                //Self::render_mode(self))))), Fill::y(&"fixme: self.editor"))))));
    //self.size.of(layout)
//});
    //Align::n(Fill::xy(lay!(
        //Align::n(Fill::xy(Tui::bg(self.color.darkest.rgb, " "))),
        //Align::n(Fill::xy(ArrangerVRowSep::from((self, 1)))),
        //Align::n(Fill::xy(ArrangerVColSep::from(self))),
        //Align::n(Fill::xy(ArrangerVClips::new(self, 1))),
        //Align::n(Fill::xy(ArrangerVCursor::from((self, 1))))))))))))))));
        //Align::n(Fill::xy(":")))))))))))));
        //"todo:"))))))));
        //Bsp::s(
            //Align::n(Fixed::y(1, Fill::x(ArrangerVIns::from(self)))),
            //Bsp::s(
                //Fixed::y(20, Align::n(ArrangerVClips::new(self, 1))),
                //Fill::x(Fixed::y(1, ArrangerVOuts::from(self)))))))))))));
        //Bsp::s(
            //Bsp::s(
                //Bsp::s(
                    //Fill::xy(ArrangerVClips::new(self, 1)),
                    //Fill::x(ArrangerVOuts::from(self)))))

                //let cell  = phat_sel_3(
                    //selected_track == Some(i) && selected_scene == Some(j),
                    //Tui::fg(TuiTheme::g(64), Push::x(1, name)),
                    //Tui::fg(TuiTheme::g(64), Push::x(1, name)),
                    //if selected_track == Some(i) && selected_scene.map(|s|s+1) == Some(j) {
                        //None
                    //} else {
                        //Some(TuiTheme::g(32).into())
                    //},
                    //TuiTheme::g(32).into(),
                    //TuiTheme::g(32).into(),
                //);
#[derive(PartialEq, Clone, Copy, Debug, Default)]
/// Represents the current user selection in the arranger
pub enum ArrangerSelection {
    /// The whole mix is selected
    #[default] Mix,
    /// A track is selected.
    Track(usize),
    /// A scene is selected.
    Scene(usize),
    /// A clip (track × scene) is selected.
    Clip(usize, usize),
}
/// Focus identification methods
impl ArrangerSelection {
    pub fn is_mix   (&self) -> bool { matches!(self, Self::Mix) }
    pub fn is_track (&self) -> bool { matches!(self, Self::Track(_)) }
    pub fn is_scene (&self) -> bool { matches!(self, Self::Scene(_)) }
    pub fn is_clip  (&self) -> bool { matches!(self, Self::Clip(_, _)) }
    pub fn description (
        &self,
        tracks: &[ArrangerTrack],
        scenes: &[ArrangerScene],
    ) -> Arc<str> {
        format!("Selected: {}", match self {
            Self::Mix => "Everything".to_string(),
            Self::Track(t) => tracks.get(*t).map(|track|format!("T{t}: {}", &track.name))
                .unwrap_or_else(||"T??".into()),
            Self::Scene(s) => scenes.get(*s).map(|scene|format!("S{s}: {}", &scene.name))
                .unwrap_or_else(||"S??".into()),
            Self::Clip(t, s) => match (tracks.get(*t), scenes.get(*s)) {
                (Some(_), Some(scene)) => match scene.clip(*t) {
                    Some(clip) => format!("T{t} S{s} C{}", &clip.read().unwrap().name),
                    None       => format!("T{t} S{s}: Empty")
                },
                _ => format!("T{t} S{s}: Empty"),
            }
        }).into()
    }
    pub fn track (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(t, _) => Some(*t),
            Track(t)   => Some(*t),
            _ => None
        }
    }
    pub fn scene (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(_, s) => Some(*s),
            Scene(s)   => Some(*s),
            _ => None
        }
    }
}
impl Arranger {
    pub fn track_next_name (&self) -> Arc<str> {
        format!("Trk{:02}", self.tracks.len() + 1).into()
    }
    pub fn track_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<&mut ArrangerTrack>
    {
        let name = name.map_or_else(||self.track_next_name(), |x|x.to_string().into());
        let track = ArrangerTrack {
            width:  (name.len() + 2).max(9),
            color:  color.unwrap_or_else(ItemPalette::random),
            player: MidiPlayer::from(&self.clock),
            name,
        };
        self.tracks.push(track);
        let len = self.tracks.len();
        let index = len - 1;
        for scene in self.scenes.iter_mut() {
            while scene.clips.len() < len {
                scene.clips.push(None);
            }
        }
        Ok(&mut self.tracks[index])
    }
    pub fn track_del (&mut self, index: usize) {
        self.tracks.remove(index);
        for scene in self.scenes.iter_mut() {
            scene.clips.remove(index);
        }
    }
    pub fn tracks_add (
        &mut self,
        count: usize,
        width: usize,
        midi_from: &[PortConnection],
        midi_to:   &[PortConnection],
    ) -> Usually<()> {
        let jack = self.jack.clone();
        let track_color_1 = ItemColor::random();
        let track_color_2 = ItemColor::random();
        for i in 0..count {
            let color     = track_color_1.mix(track_color_2, i as f32 / count as f32).into();
            let mut track = self.track_add(None, Some(color))?;
            track.width   = width;
            let port = JackPort::<MidiIn>::new(&jack, &format!("{}I", &track.name), midi_from)?;
            track.player.midi_ins.push(port);
            let port = JackPort::<MidiOut>::new(&jack, &format!("{}O", &track.name), midi_to)?;
            track.player.midi_outs.push(port);
        }
        // TODO: port per track:
        //for connection in midi_from.iter() {
            //let mut split = connection.as_ref().split("=");
            //let number = split.next().unwrap().trim();
            //if let Ok(track) = number.parse::<usize>() {
                //if track < 1 {
                    //panic!("Tracks start from 1")
                //}
                //if track > count {
                    //panic!("Tried to connect track {track} or {count}. Pass -t {track} to increase number of tracks.")
                //}
                //if let Some(port) = split.next() {
                    //if let Some(port) = jack.read().unwrap().client().port_by_name(port).as_ref() {
                        ////jack.read().unwrap().client().connect_ports(port, &self.tracks[track-1].player.midi_ins[0])?;
                    //} else {
                        //panic!("Missing MIDI output: {port}. Use jack_lsp to list all port names.");
                    //}
                //} else {
                    //panic!("No port specified for track {track}. Format is TRACK_NUMBER=PORT_NAME")
                //}
            //} else {
                //panic!("Failed to parse track number: {number}")
            //}
        //}
        //for connection in midi_to.iter() {
            //let mut split = connection.as_ref().split("=");
            //let number = split.next().unwrap().trim();
            //if let Ok(track) = number.parse::<usize>() {
                //if track < 1 {
                    //panic!("Tracks start from 1")
                //}
                //if track > count {
                    //panic!("Tried to connect track {track} or {count}. Pass -t {track} to increase number of tracks.")
                //}
                //if let Some(port) = split.next() {
                    //if let Some(port) = jack.read().unwrap().client().port_by_name(port).as_ref() {
                        ////jack.read().unwrap().client().connect_ports(&self.tracks[track-1].player.midi_outs[0], port)?;
                    //} else {
                        //panic!("Missing MIDI input: {port}. Use jack_lsp to list all port names.");
                    //}
                //} else {
                    //panic!("No port specified for track {track}. Format is TRACK_NUMBER=PORT_NAME")
                //}
            //} else {
                //panic!("Failed to parse track number: {number}")
            //}
        //}
        Ok(())
    }
}
#[derive(Debug)] pub struct ArrangerTrack {
    /// Name of track
    pub name:   Arc<str>,
    /// Preferred width of track column
    pub width:  usize,
    /// Identifying color of track
    pub color:  ItemPalette,
    /// MIDI player state
    pub player: MidiPlayer,
}
has_clock!(|self:ArrangerTrack|self.player.clock());
has_player!(|self:ArrangerTrack|self.player);
impl ArrangerTrack {
    fn longest_name (tracks: &[Self]) -> usize {
        tracks.iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    fn width_inc (&mut self) {
        self.width += 1;
    }
    fn width_dec (&mut self) {
        if self.width > Arranger::TRACK_MIN_WIDTH {
            self.width -= 1;
        }
    }
}
impl Arranger {
    pub fn scene_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<&mut ArrangerScene>
    {
        let scene = ArrangerScene {
            name:  name.map_or_else(||self.scene_default_name(), |x|x.to_string().into()),
            clips: vec![None;self.tracks.len()],
            color: color.unwrap_or_else(ItemPalette::random),
        };
        self.scenes.push(scene);
        let index = self.scenes.len() - 1;
        Ok(&mut self.scenes[index])
    }
    pub fn scene_del (&mut self, index: usize) {
        todo!("delete scene");
    }
    fn scene_default_name (&self) -> Arc<str> {
        format!("Sc{:3>}", self.scenes.len() + 1).into()
    }
    pub fn selected_scene (&self) -> Option<&ArrangerScene> {
        self.selected.scene().and_then(|s|self.scenes.get(s))
    }
    pub fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        self.selected.scene().and_then(|s|self.scenes.get_mut(s))
    }
    pub fn scenes_add (&mut self, n: usize) -> Usually<()> {
        let scene_color_1 = ItemColor::random();
        let scene_color_2 = ItemColor::random();
        for i in 0..n {
            let _scene = self.scene_add(None, Some(
                scene_color_1.mix(scene_color_2, i as f32 / n as f32).into()
            ))?;
        }
        Ok(())
    }
}
#[derive(Default, Debug, Clone)] pub struct ArrangerScene {
    /// Name of scene
    pub(crate) name:  Arc<str>,
    /// Clips in scene, one per track
    pub(crate) clips: Vec<Option<Arc<RwLock<MidiClip>>>>,
    /// Identifying color of scene
    pub(crate) color: ItemPalette,
}
impl ArrangerScene {
    pub fn longest_name (scenes: &[Self]) -> usize {
        scenes.iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    /// Returns the pulse length of the longest clip in the scene
    pub fn pulses (&self) -> usize {
        self.clips.iter().fold(0, |a, p|{
            a.max(p.as_ref().map(|q|q.read().unwrap().length).unwrap_or(0))
        })
    }
    /// Returns true if all clips in the scene are
    /// currently playing on the given collection of tracks.
    pub fn is_playing (&self, tracks: &[ArrangerTrack]) -> bool {
        self.clips.iter().any(|clip|clip.is_some()) && self.clips.iter().enumerate()
            .all(|(track_index, clip)|match clip {
                Some(c) => tracks
                    .get(track_index)
                    .map(|track|{
                        if let Some((_, Some(clip))) = track.player().play_clip() {
                            *clip.read().unwrap() == *c.read().unwrap()
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false),
                None => true
            })
    }
    pub fn clip (&self, index: usize) -> Option<&Arc<RwLock<MidiClip>>> {
        match self.clips.get(index) { Some(Some(clip)) => Some(clip), _ => None }
    }
}
