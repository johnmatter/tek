use crate::*;
#[derive(Default)]
pub struct App {
    pub jack:       Arc<RwLock<JackConnection>>,
    pub edn:        String,
    pub clock:      Clock,
    pub color:      ItemPalette,
    pub editing:    AtomicBool,
    pub pool:       Option<PoolModel>,
    pub editor:     Option<MidiEditor>,
    pub player:     Option<MidiPlayer>,
    pub sampler:    Option<Sampler>,
    pub midi_buf:   Vec<Vec<Vec<u8>>>,
    pub midi_ins:   Vec<JackPort<MidiIn>>,
    pub midi_outs:  Vec<JackPort<MidiOut>>,
    pub audio_ins:  Vec<JackPort<AudioIn>>,
    pub audio_outs: Vec<JackPort<AudioOut>>,
    pub note_buf:   Vec<u8>,
    pub tracks:     Vec<ArrangerTrack>,
    pub scenes:     Vec<ArrangerScene>,
    pub selected:   ArrangerSelection,
    pub splits:     Vec<u16>,
    pub size:       Measure<TuiOut>,
    pub perf:       PerfModel,
}
impl App {
    pub fn sequencer (
        jack:       &Arc<RwLock<JackConnection>>,
        pool:       PoolModel,
        editor:     MidiEditor,
        player:     Option<MidiPlayer>,
        midi_froms: &[PortConnection],
        midi_tos:   &[PortConnection],
    ) -> Self {
        Self {
            edn:      include_str!("sequencer.edn").to_string(),
            jack:     jack.clone(),
            pool:     Some(pool),
            editor:   Some(editor),
            player:   player,
            editing:  false.into(),
            midi_buf: vec![vec![];65536],
            color:    ItemPalette::random(),
            ..Default::default()
        }
    }
    pub fn groovebox (
        jack:        &Arc<RwLock<JackConnection>>,
        pool:        PoolModel,
        editor:      MidiEditor,
        player:      Option<MidiPlayer>,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        sampler:     Sampler,
        audio_froms: &[&[PortConnection]],
        audio_tos:   &[&[PortConnection]],
    ) -> Self {
        Self {
            edn:     include_str!("groovebox.edn").to_string(),
            sampler: Some(sampler),
            ..Self::sequencer(
                jack, pool, editor,
                player, midi_froms, midi_tos
            )
        }
    }
    pub fn arranger (
        jack:        &Arc<RwLock<JackConnection>>,
        pool:        PoolModel,
        editor:      MidiEditor,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        sampler:     Sampler,
        audio_froms: &[&[PortConnection]],
        audio_tos:   &[&[PortConnection]],
        scenes:      usize,
        tracks:      usize,
        track_width: usize,
    ) -> Self {
        Self {
            edn: include_str!("arranger.edn").to_string(),
            ..Self::groovebox(
                jack, pool, editor,
                None, midi_froms, midi_tos,
                sampler, audio_froms, audio_tos
            )
        }
    }
}
render!(TuiOut: (self: App) => self.size.of(EdnView::from_source(self, self.edn.as_ref())));
audio!(|self: App, _client, _scope|Control::Continue);
handle!(TuiIn: |self: App, input| Ok(None));
impl EdnViewData<TuiOut> for &App {
    fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        use EdnItem::*;
        let w = self.tracks_with_sizes().last().map(|x|x.3 as u16).unwrap_or(0);
        match item {
            Nil             => Box::new(()),
            Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            Sym(":editor")  => (&self.editor).boxed(),
            Sym(":inputs")  => self.input_row(w, 3).boxed(),
            Sym(":outputs") => self.output_row(w, 3).boxed(),
            Sym(":pool")    => self.pool().boxed(),
            Sym(":sample")  => self.sample().boxed(),
            Sym(":sampler") => self.sampler().boxed(),
            Sym(":scenes")  => self.scene_row(w).boxed(),
            Sym(":status")  => self.status(0).boxed(),
            Sym(":toolbar") => self.toolbar().boxed(),
            Sym(":tracks")  => self.track_row(w, 3).boxed(),
            _ => panic!("no content for {item:?}")
        }
    }
    fn get_unit (&self, item: EdnItem<&str>) -> u16 {
        use EdnItem::*;
        match item.to_str() {
            ":sample-h"  => if self.compact() { 0 } else { 5 },
            ":samples-w" => if self.compact() { 4 } else { 11 },
            ":samples-y" => if self.compact() { 1 } else { 0 },
            ":pool-w"    => if self.compact() { 5 } else {
                let w = self.size.w();
                if w > 60 { 20 } else if w > 40 { 15 } else { 10 }
            },
            _ => 0
        }
    }
}
impl App {
    fn compact (&self) -> bool { false }
    fn toolbar (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(2, Align::x(TransportView::new(true, &self.clock))))
    }
    fn status (&self, note_pt: usize) -> impl Content<TuiOut> + use<'_> {
        self.editor.as_ref()
            .map(|e|Bsp::e(e.clip_status(), e.edit_status()))
    }
    fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        self.pool.as_ref()
            .map(|pool|Align::e(Fixed::x(self.sidebar_w(), PoolView(self.compact(), pool))))
    }
    fn editor (&self) -> impl Content<TuiOut> + '_ {
        &self.editor
    }
    fn sample <'a> (&'a self) -> impl Content<TuiOut> + 'a {
        let compact = self.is_editing();
        if let (Some(editor), Some(sampler)) = (&self.editor, &self.sampler) {
            let note_pt  = editor.note_point();
            let sample_h = if compact { 0 } else { 5 };
            return Some(Max::y(sample_h, Fill::xy(Bsp::a(
                Fill::x(Align::w(Fixed::y(1, self.status(note_pt)))),
                sampler.viewer(note_pt)
            ))))
        }
        None
    }
    fn sampler (&self) -> impl Content<TuiOut> + use<'_> {
        let compact = self.is_editing();
        if let (Some(editor), Some(sampler)) = (&self.editor, &self.sampler) {
            let note_pt   = editor.note_point();
            let w = if compact { 4 } else { 40 };
            let y = if compact { 1 } else { 0 };
            return Some(Fixed::x(w, Push::y(y, Fill::y(sampler.list(compact, editor)))))
        }
        None
    }

    fn row <'a> (
        &'a self, w: u16, h: u16, a: impl Content<TuiOut> + 'a, b: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::e(
            Fixed::xy(self.sidebar_w() as u16, h, a),
            Fill::x(Align::c(Fixed::xy(w, h, b)))
        ))
    }
    fn track_row (&self, w: u16, h: u16) -> impl Content<TuiOut> + '_ {
        self.row(w, h, track_header(&self), track_cells(&self))
    }
    fn input_row (&self, w: u16, h: u16) -> impl Content<TuiOut> + '_ {
        self.row(w, h, input_header(&self), input_cells(&self))
    }
    fn output_row (&self, w: u16, h: u16) -> impl Content<TuiOut> + '_ {
        self.row(w, h, output_header(&self), output_cells(&self))
    }
    fn scene_row  (&self, w: u16) -> impl Content<TuiOut> + '_ { "" }

    pub fn tracks_with_sizes (&self)
        -> impl Iterator<Item = (usize, &ArrangerTrack, usize, usize)>
    {
        tracks_with_sizes(self.tracks.iter(), match self.selected {
            ArrangerSelection::Track(t)   if self.is_editing() => Some(t),
            ArrangerSelection::Clip(t, _) if self.is_editing() => Some(t),
            _ => None
        }, self.editor_w())
    }
    fn is_editing (&self) -> bool {
        self.editing.load(Relaxed)
    }
    fn editor_w (&self) -> usize {
        let editor = self.editor.as_ref().expect("missing editor");
        (5 + (editor.time_len().get() / editor.time_zoom().get()))
            .min(self.size.w().saturating_sub(20))
            .max(16)
    }
    fn sidebar_w (&self) -> u16 {
        let w = self.size.w();
        let w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        let w = if self.is_editing() { 8 } else { w };
        w
    }
}
pub fn tracks_with_sizes <'a> (
    tracks: impl Iterator<Item=&'a ArrangerTrack>,
    active: Option<usize>,
    bigger: usize
) -> impl Iterator<Item=(usize,&'a ArrangerTrack,usize,usize)> {
    let mut x = 0;
    tracks.enumerate().map(move |(index, track)|{
        let width = if Some(index) == active { bigger } else { track.width.max(8) };
        let data = (index, track, x, x + width);
        x += width;
        data
    })
}
pub fn track_header <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    (||Tui::bg(TuiTheme::g(32), Tui::bold(true, Bsp::s(
        row!(
            Tui::fg(TuiTheme::g(128), "add "),
            Tui::fg(TuiTheme::orange(), "t"),
            Tui::fg(TuiTheme::g(128), "rack"),
        ),
        row!(
            Tui::fg(TuiTheme::orange(), "a"),
            Tui::fg(TuiTheme::g(128), "dd scene"),
        ),
    ))).boxed()).into()
}
pub fn track_cells <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    let iter = ||state.tracks_with_sizes();
    (move||Align::x(Map::new(iter, move|(_, track, x1, x2), i| {
        let name   = Push::x(1, &track.name);
        let color  = track.color();
        let fg     = color.lightest.rgb;
        let bg     = color.base.rgb;
        let active = state.selected.track() == Some(i);
        let bfg    = if active { Color::Rgb(255,255,255) } else { Color::Rgb(0,0,0) };
        let border = Style::default().fg(bfg).bg(bg);
        Tui::bg(bg, map_east(x1 as u16, (x2 - x1) as u16,
            Outer(border).enclose(Tui::fg_bg(fg, bg, Tui::bold(true, Fill::x(Align::x(name)))))
        ))
    })).boxed()).into()
}
fn help_tag <'a>(before: &'a str, key: &'a str, after: &'a str) -> impl Content<TuiOut> + 'a {
    let lo = TuiTheme::g(128);
    let hi = TuiTheme::orange();
    Tui::bold(true, row!(Tui::fg(lo, before), Tui::fg(hi, key), Tui::fg(lo, after)))
}
fn input_header <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    let fg = TuiTheme::g(224);
    let bg = TuiTheme::g(64);
    (move||Bsp::s(help_tag("midi ", "I", "ns"), state.midi_ins.get(0).map(|inp|Bsp::s(
        Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(inp.name.clone())))),
        inp.connect.get(0).map(|connect|Fill::x(Align::w(Tui::bold(false,
            Tui::fg_bg(fg, bg, connect.info()))))),
    ))).boxed()).into()
}
fn input_cells <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    (move||Align::x(Map::new(||state.tracks_with_sizes(), move|(_, track, x1, x2), i| {
        let w = (x2 - x1) as u16;
        let color: ItemPalette = track.color().dark.into();
        map_east(x1 as u16, w, Fixed::x(w, cell(color, Bsp::n(
            rec_mon(color.base.rgb, false, false),
            phat_hi(color.base.rgb, color.dark.rgb)
        ))))
    })).boxed()).into()
}
fn output_header <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    let fg = TuiTheme::g(224);
    let bg = TuiTheme::g(64);
    (move||Bsp::s(help_tag("midi ", "O", "uts"), state.midi_outs.get(0).map(|out|Bsp::s(
        Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(out.name.clone())))),
        out.connect.get(0).map(|connect|Fill::x(Align::w(Tui::bold(false,
            Tui::fg_bg(fg, bg, connect.info()))))),
    ))).boxed()).into()
}
fn output_cells <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    (move||Align::x(Map::new(||state.tracks_with_sizes(), move|(_, track, x1, x2), i| {
        let w = (x2 - x1) as u16;
        let color: ItemPalette = track.color().dark.into();
        map_east(x1 as u16, w, Fixed::x(w, cell(color, Bsp::n(
            mute_solo(color.base.rgb, false, false),
            phat_hi(color.dark.rgb, color.darker.rgb)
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
fn mute_solo (bg: Color, mute: bool, solo: bool) -> impl Content<TuiOut> {
    row!(
      Tui::fg_bg(if mute { Color::White } else { Color::Rgb(0,0,0) }, bg, "MUTE"),
      Tui::fg_bg(if mute { Color::White } else { bg }, bg, "▐"),
      Tui::fg_bg(if solo { Color::White } else { Color::Rgb(0,0,0) }, bg, "SOLO"),
    )
}
fn cell <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
    Tui::fg_bg(color.lightest.rgb, color.base.rgb, Fixed::y(1, field))
}
