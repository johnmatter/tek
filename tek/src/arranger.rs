use crate::*;
mod arranger_scene;   pub use self::arranger_scene::*;
mod arranger_select;  pub use self::arranger_select::*;
mod arranger_track;   pub use self::arranger_track::*;
mod arranger_h;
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
        let scenes_w = self.sidebar_w();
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
    pub const TRACK_MIN_WIDTH: usize = 4;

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
        let active = match self.selected {
            ArrangerSelection::Track(t)   if self.is_editing() => Some(t),
            ArrangerSelection::Clip(t, _) if self.is_editing() => Some(t),
            _ => None
        };
        let big = self.editor_w();
        let mut x = 0;
        self.tracks.iter().enumerate().map(move |(index, track)|{
            let width = if Some(index) == active { big } else { track.width.max(8) };
            let data = (index, track, x, x + width);
            x += width;
            data
        })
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
            //let color = track.color();
            let color: ItemPalette = track.color().dark.into();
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
            let color: ItemPalette = track.color();
            let color: ItemPalette = track.color().dark.into();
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
            let color  = track.color();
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
            let color: ItemPalette = track.color().dark.into();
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
            let color: ItemPalette = track.color().dark.into();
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
                let color  = scene.color();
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
            let color: ItemPalette = track.color().dark.into();
            let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
            let cells = Map::new(scenes, move|(_, scene, y1, y2), s| {
                let h = (y2 - y1) as u16;
                let color = scene.color();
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
fn phat_lo (fg: Color, bg: Color) -> impl Content<TuiOut> {
    Fixed::y(1, Tui::fg_bg(fg, bg, RepeatH(&"▄")))
}
/// A phat line
fn phat_hi (fg: Color, bg: Color) -> impl Content<TuiOut> {
    Fixed::y(1, Tui::fg_bg(fg, bg, RepeatH(&"▀")))
}
/// A cell that is 3-row on its own, but stacks, giving (N+1)*2 rows per N cells.
fn phat_cell <T: Content<TuiOut>> (
    color: ItemPalette, last: ItemPalette, field: T
) -> impl Content<TuiOut> {
    Bsp::s(phat_lo(color.base.rgb, last.base.rgb),
        Bsp::n(phat_hi(color.base.rgb, last.base.rgb),
            Fixed::y(1, Fill::x(Tui::fg_bg(color.lightest.rgb, color.base.rgb, field))),
        )
    )
}
fn phat_cell_3 <T: Content<TuiOut>> (
    field: T, top: Color, middle: Color, bottom: Color
) -> impl Content<TuiOut> {
    Bsp::s(phat_lo(middle, top),
        Bsp::n(phat_hi(middle, bottom),
            Fill::y(Fill::x(Tui::bg(middle, field))),
        )
    )
}
fn phat_sel_3 <T: Content<TuiOut>> (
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
audio!(|self: Arranger, client, scope|{
    // Start profiling cycle
    let t0 = self.perf.get_t0();
    // Update transport clock
    //if Control::Quit == ClockAudio(self).process(client, scope) {
        //return Control::Quit
    //}
    //// Update MIDI sequencers
    //let tracks   = &mut self.tracks;
    //let note_buf = &mut self.note_buf;
    //let midi_buf = &mut self.midi_buf;
    //if Control::Quit == TracksAudio(tracks, note_buf, midi_buf).process(client, scope) {
        //return Control::Quit
    //}
    // FIXME: one of these per playing track
    //self.now.set(0.);
    //if let ArrangerSelection::Clip(t, s) = self.selected {
        //let clip = self.scenes.get(s).map(|scene|scene.clips.get(t));
        //if let Some(Some(Some(clip))) = clip {
            //if let Some(track) = self.tracks().get(t) {
                //if let Some((ref started_at, Some(ref playing))) = track.player.play_clip {
                    //let clip = clip.read().unwrap();
                    //if *playing.read().unwrap() == *clip {
                        //let pulse = self.current().pulse.get();
                        //let start = started_at.pulse.get();
                        //let now   = (pulse - start) % clip.length as f64;
                        //self.now.set(now);
                    //}
                //}
            //}
        //}
    //}
    // End profiling cycle
    self.perf.update(t0, scope);
    return Control::Continue
});
has_clock!(|self: Arranger|&self.clock);
has_clips!(|self: Arranger|self.pool.clips);
has_editor!(|self: Arranger|self.editor);
handle!(TuiIn: |self: Arranger, input|ArrangerCommand::execute_with_state(self, input.event()));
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
#[derive(Clone, Debug)] pub enum ArrangerCommand {
    History(isize),
    Color(ItemPalette),
    Clock(ClockCommand),
    Scene(ArrangerSceneCommand),
    Track(ArrangerTrackCommand),
    Clip(ArrangerClipCommand),
    Select(ArrangerSelection),
    Zoom(usize),
    Phrases(PoolCommand),
    Editor(MidiEditCommand),
    StopAll,
    Clear,
}
#[derive(Clone, Debug)]
pub enum ArrangerClipCommand {
    Get(usize, usize),
    Put(usize, usize, Option<Arc<RwLock<MidiClip>>>),
    Enqueue(usize, usize),
    Edit(Option<Arc<RwLock<MidiClip>>>),
    SetLoop(usize, usize, bool),
    SetColor(usize, usize, ItemPalette),
}
keymap!(KEYS_ARRANGER = |state: Arranger, input: Event| ArrangerCommand {
    key(Char('u'))        => Cmd::History(-1),
    key(Char('U'))        => Cmd::History(1),
    // TODO: k: toggle on-screen keyboard
    ctrl(key(Char('k')))  => { todo!("keyboard") },
    // Transport: Play/pause
    key(Char(' '))        => Cmd::Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),
    // Transport: Play from start or rewind to start
    shift(key(Char(' '))) => Cmd::Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),
    key(Char('e'))        => Cmd::Editor(MidiEditCommand::Show(state.pool.clip().clone())),
    ctrl(key(Char('a')))  => Cmd::Scene(ArrangerSceneCommand::Add),
    ctrl(key(Char('A')))  => return None,//Cmd::Scene(ArrangerSceneCommand::Add),
    ctrl(key(Char('t')))  => Cmd::Track(ArrangerTrackCommand::Add),
    // Tab: Toggle visibility of clip pool column
    key(Tab)              => Cmd::Phrases(PoolCommand::Show(!state.pool.visible)),
}, {
    use ArrangerSelection    as Selected;
    use ArrangerSceneCommand as Scene;
    use ArrangerTrackCommand as Track;
    use ArrangerClipCommand  as Clip;
    let t_len = state.tracks.len();
    let s_len = state.scenes.len();
    match state.selected {
        Selected::Clip(t, s) => clip_keymap(state, input, t, s),
        Selected::Scene(s)   => scene_keymap(state, input, s),
        Selected::Track(t)   => track_keymap(state, input, t),
        Selected::Mix        => match input {

            kpat!(Delete)    => Some(Cmd::Clear),
            kpat!(Char('0')) => Some(Cmd::StopAll),
            kpat!(Char('c')) => Some(Cmd::Color(ItemPalette::random())),

            kpat!(Up)    => return None,
            kpat!(Down)  => Some( Cmd::Select(Selected::Scene(0))),
            kpat!(Left)  => return None,
            kpat!(Right) => Some( Cmd::Select(Selected::Track(0))),

            _ => None
        },
    }
}.or_else(||if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    Some(Cmd::Editor(command))
} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    Some(Cmd::Phrases(command))
} else {
    None
})?);

fn clip_keymap (state: &Arranger, input: &Event, t: usize, s: usize) -> Option<ArrangerCommand> {
    use ArrangerSelection    as Selected;
    use ArrangerSceneCommand as Scene;
    use ArrangerTrackCommand as Track;
    use ArrangerClipCommand  as Clip;
    let t_len = state.tracks.len();
    let s_len = state.scenes.len();
    Some(match input {

        kpat!(Char('g')) => Cmd::Phrases(PoolCommand::Select(0)),
        kpat!(Char('q')) => Cmd::Clip(Clip::Enqueue(t, s)),
        kpat!(Char('l')) => Cmd::Clip(Clip::SetLoop(t, s, false)),

        kpat!(Enter)     => if state.scenes[s].clips[t].is_none() {
            // FIXME: get this clip from the pool (autoregister via intmut)
            let (_, clip) = state.add_clip();
            Cmd::Clip(Clip::Put(t, s, Some(clip)))
        } else {
            return None
        },
        kpat!(Delete)    => Cmd::Clip(Clip::Put(t, s, None)),
        kpat!(Char('p')) => Cmd::Clip(Clip::Put(t, s, state.pool.clip().clone())),
        kpat!(Char(',')) => Cmd::Clip(Clip::Put(t, s, None)),
        kpat!(Char('.')) => Cmd::Clip(Clip::Put(t, s, None)),
        kpat!(Char('<')) => Cmd::Clip(Clip::Put(t, s, None)),
        kpat!(Char('>')) => Cmd::Clip(Clip::Put(t, s, None)),

        kpat!(Up)    => Cmd::Select(if s > 0 { Selected::Clip(t, s - 1) } else { Selected::Track(t) }),
        kpat!(Down)  => Cmd::Select(Selected::Clip(t, (s + 1).min(s_len.saturating_sub(1)))),
        kpat!(Left)  => Cmd::Select(if t > 0 { Selected::Clip(t - 1, s) } else { Selected::Scene(s) }),
        kpat!(Right) => Cmd::Select(Selected::Clip((t + 1).min(t_len.saturating_sub(1)), s)),

        _ => return None
    })
}
fn scene_keymap (state: &Arranger, input: &Event, s: usize) -> Option<ArrangerCommand> {
    use ArrangerSelection    as Selected;
    use ArrangerSceneCommand as Scene;
    use ArrangerTrackCommand as Track;
    use ArrangerClipCommand  as Clip;
    let t_len = state.tracks.len();
    let s_len = state.scenes.len();
    Some(match input {

        kpat!(Char(',')) => Cmd::Scene(Scene::Swap(s, s - 1)),
        kpat!(Char('.')) => Cmd::Scene(Scene::Swap(s, s + 1)),
        kpat!(Char('<')) => Cmd::Scene(Scene::Swap(s, s - 1)),
        kpat!(Char('>')) => Cmd::Scene(Scene::Swap(s, s + 1)),
        kpat!(Char('q')) => Cmd::Scene(Scene::Enqueue(s)),
        kpat!(Delete)    => Cmd::Scene(Scene::Delete(s)),
        kpat!(Char('c')) => Cmd::Scene(Scene::SetColor(s, ItemPalette::random())),

        kpat!(Up)    => Cmd::Select(if s > 0 { Selected::Scene(s - 1) } else { Selected::Mix }),
        kpat!(Down)  => Cmd::Select(Selected::Scene((s + 1).min(s_len.saturating_sub(1)))),
        kpat!(Left)  => return None,
        kpat!(Right) => Cmd::Select(Selected::Clip(0, s)),

        _ => return None
    })
}
fn track_keymap (state: &Arranger, input: &Event, t: usize) -> Option<ArrangerCommand> {
    use ArrangerSelection    as Selected;
    use ArrangerSceneCommand as Scene;
    use ArrangerTrackCommand as Track;
    use ArrangerClipCommand  as Clip;
    let t_len = state.tracks.len();
    let s_len = state.scenes.len();
    Some(match input {

        kpat!(Char(',')) => Cmd::Track(Track::Swap(t, t - 1)),
        kpat!(Char('.')) => Cmd::Track(Track::Swap(t, t + 1)),
        kpat!(Char('<')) => Cmd::Track(Track::Swap(t, t - 1)),
        kpat!(Char('>')) => Cmd::Track(Track::Swap(t, t + 1)),
        kpat!(Delete)    => Cmd::Track(Track::Delete(t)),
        kpat!(Char('c')) => Cmd::Track(Track::SetColor(t, ItemPalette::random())),

        kpat!(Up)    => return None,
        kpat!(Down)  => Cmd::Select(Selected::Clip(t, 0)),
        kpat!(Left)  => Cmd::Select(if t > 0 { Selected::Track(t - 1) } else { Selected::Mix }),
        kpat!(Right) => Cmd::Select(Selected::Track((t + 1).min(t_len.saturating_sub(1)))),

        _ => return None
    })
}

command!(|self: ArrangerCommand, state: Arranger|match self {
    Self::Clear            => { todo!() },
    Self::History(_)       => { todo!() },
    Self::Zoom(_)          => { todo!(); },
    Self::Clock(cmd)       => cmd.delegate(state, Self::Clock)?,
    Self::Clip(cmd)        => cmd.delegate(state, Self::Clip)?,
    Self::Scene(cmd)       => cmd.delegate(state, Self::Scene)?,
    Self::Track(cmd)       => cmd.delegate(state, Self::Track)?,
    Self::Editor(cmd)      => cmd.delegate(&mut state.editor, Self::Editor)?,
    Self::Select(selected) => { state.selected = selected; None },
    Self::StopAll          => {
        for track in 0..state.tracks.len() { state.tracks[track].player.enqueue_next(None); }
        None
    },
    Self::Color(palette)   => {
        let old = state.color;
        state.color = palette;
        Some(Self::Color(old))
    },
    Self::Phrases(cmd)     => {
        match cmd {
            // autoselect: automatically load selected clip in editor
            PoolCommand::Select(_) => {
                let undo = cmd.delegate(&mut state.pool, Self::Phrases)?;
                state.editor.set_clip(state.pool.clip().as_ref());
                undo
            },
            // reload clip in editor to update color
            PoolCommand::Phrase(MidiPoolCommand::SetColor(index, _)) => {
                let undo = cmd.delegate(&mut state.pool, Self::Phrases)?;
                state.editor.set_clip(state.pool.clip().as_ref());
                undo
            },
            _ => cmd.delegate(&mut state.pool, Self::Phrases)?
        }
    },
});

command!(|self: ArrangerClipCommand, state: Arranger|match self {
    Self::Get(track, scene) => { todo!() },
    Self::Put(track, scene, clip) => {
        let old = state.scenes[scene].clips[track].clone();
        state.scenes[scene].clips[track] = clip;
        Some(Self::Put(track, scene, old))
    },
    Self::Enqueue(track, scene) => {
        state.tracks[track].player.enqueue_next(state.scenes[scene].clips[track].as_ref());
        None
    },
    _ => None
});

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
