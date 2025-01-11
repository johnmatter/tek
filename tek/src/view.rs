use crate::*;
render!(TuiOut: (self: App) => self.size.of(EdnView::from_source(self, self.edn.as_ref())));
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
            Sym(":scenes")  => self.scene_row(w, self.size.h().saturating_sub(9) as u16).boxed(),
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
        Fill::x(Fixed::y(2, Align::x(ClockView::new(true, &self.clock))))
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
    fn scene_row  (&self, w: u16, h: u16) -> impl Content<TuiOut> + '_ {
        self.row(w, h, output_header(&self), output_cells(&self))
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
    pub fn scenes_with_sizes (&self, h: usize)
        -> impl Iterator<Item = (usize, &ArrangerScene, usize, usize)>
    {
        scenes_with_sizes(self.scenes.iter(), &self.selected, self.is_editing(), 2, 15)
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
pub fn scenes_with_sizes <'a>(
    scenes:       impl Iterator<Item=&'a ArrangerScene> + 'a,
    selected:     &'a ArrangerSelection,
    editing:      bool,
    scene_height: usize,
    scene_larger: usize,
) -> impl Iterator<Item = (usize, &'a ArrangerScene, usize, usize)> + 'a {
    let mut y = 0;
    let (selected_track, selected_scene) = match selected {
        ArrangerSelection::Clip(t, s) => (Some(t), Some(s)),
        _ => (None, None)
    };
    scenes.enumerate().map(move|(s, scene)|{
        let active = editing && selected_track.is_some() && selected_scene == Some(&s);
        let height = if active { scene_larger } else { scene_height };
        let data   = (s, scene, y, y + height);
        y += height;
        data
    })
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
        let color  = track.color;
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
        let color: ItemPalette = track.color.dark.into();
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
        let color: ItemPalette = track.color.dark.into();
        map_east(x1 as u16, w, Fixed::x(w, cell(color, Bsp::n(
            mute_solo(color.base.rgb, false, false),
            phat_hi(color.dark.rgb, color.darker.rgb)
        ))))
    })).boxed()).into()
}
fn scene_headers <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    (||{
        let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
        let selected = state.selected.scene();
        Fill::y(Align::c(Map::new(||state.scenes_with_sizes(2), move|(_, scene, y1, y2), i| {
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
fn scene_cells <'a> (state: &'a App) -> BoxThunk<'a, TuiOut> {
    let editing = state.is_editing();
    let tracks  = move||state.tracks_with_sizes();
    let scenes  = ||state.scenes_with_sizes(2);
    let selected_track = state.selected.track();
    let selected_scene = state.selected.scene();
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
            let editor = Thunk::new(||&state.editor);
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

///////////////////////////////////////////////////////////////////////////////////////////////////
//render!(TuiOut: (self: Sequencer) => self.size.of(EdnView::from_source(self, Self::EDN)));
//impl EdnViewData<TuiOut> for &Sequencer {
    //fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        //use EdnItem::*;
        //match item {
            //Nil             => Box::new(()),
            //Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            //Sym(":editor")  => (&self.editor).boxed(),
            //Sym(":pool")    => self.pool_view().boxed(),
            //Sym(":status")  => self.status_view().boxed(),
            //Sym(":toolbar") => self.toolbar_view().boxed(),
            //_ => panic!("no content for {item:?}")
        //}
    //}
//}
//impl Sequencer {
    //const EDN: &'static str = include_str!("../edn/sequencer.edn");
    //fn toolbar_view (&self) -> impl Content<TuiOut> + use<'_> {
        //Fill::x(Fixed::y(2, Align::x(ClockView::new(true, &self.player.clock))))
    //}
    //fn status_view (&self) -> impl Content<TuiOut> + use<'_> {
        //Bsp::e(
            //When(self.selectors, Bsp::e(
                //self.player.play_status(),
                //self.player.next_status(),
            //)),
            //Bsp::e(
                //self.editor.clip_status(),
                //self.editor.edit_status(),
            //)
        //)
    //}
    //fn pool_view (&self) -> impl Content<TuiOut> + use<'_> {
        //let w = self.size.w();
        //let clip_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        //let pool_w = if self.pool.visible { clip_w } else { 0 };
        //let pool = Pull::y(1, Fill::y(Align::e(PoolView(self.pool.visible, &self.pool))));
        //Fixed::x(pool_w, Align::e(Fill::y(PoolView(self.compact, &self.pool))))
    //}
    //fn help () -> impl Content<TuiOut> {
        //let single = |binding, command|row!(" ", col!(
            //Tui::fg(TuiTheme::yellow(), binding),
            //command
        //));
        //let double = |(b1, c1), (b2, c2)|col!(
            //row!("  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,),
            //row!("  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,),
        //);
        //Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!(
            //single("SPACE", "play/pause"),
            //double(("▲▼▶◀", "cursor"),  ("Ctrl", "scroll"),  ),
            //double(("a",    "append"),  ("s",    "set note"),),
            //double((",.",   "length"),  ("<>",   "triplet"), ),
            //double(("[]",   "clip"),  ("{}",   "order"),   ),
            //double(("q",    "enqueue"), ("e",    "edit"),    ),
            //double(("c",    "color"),   ("",     ""),),
        //))
    //}
//}
/////////////////////////////////////////////////////////////////////////////////////////////////////
//render!(TuiOut: (self: Groovebox) => self.size.of(EdnView::from_source(self, Self::EDN)));
//impl EdnViewData<TuiOut> for &Groovebox {
    //fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        //use EdnItem::*;
        //match item {
            //Nil             => Box::new(()),
            //Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            //Sym(":editor")  => (&self.editor).boxed(),
            //Sym(":pool")    => self.pool().boxed(),
            //Sym(":status")  => self.status().boxed(),
            //Sym(":toolbar") => self.toolbar().boxed(),
            //Sym(":sampler") => self.sampler().boxed(),
            //Sym(":sample")  => self.sample().boxed(),
            //_ => panic!("no content for {item:?}")
        //}
    //}
    //fn get_unit (&self, item: EdnItem<&str>) -> u16 {
        //use EdnItem::*;
        //match item.to_str() {
            //":sample-h"  => if self.compact { 0 } else { 5 },
            //":samples-w" => if self.compact { 4 } else { 11 },
            //":samples-y" => if self.compact { 1 } else { 0 },
            //":pool-w"    => if self.compact { 5 } else {
                //let w = self.size.w();
                //if w > 60 { 20 } else if w > 40 { 15 } else { 10 }
            //},
            //_ => 0
        //}
    //}
//}
//impl Groovebox {
    //const EDN: &'static str = include_str!("../edn/groovebox.edn");
    //fn toolbar (&self) -> impl Content<TuiOut> + use<'_> {
        //Fill::x(Fixed::y(2, lay!(
            //Fill::x(Align::w(Meter("L/", self.sampler.input_meter[0]))),
            //Fill::x(Align::e(Meter("R/", self.sampler.input_meter[1]))),
            //Align::x(ClockView::new(true, &self.player.clock)),
        //)))
    //}
    //fn status (&self) -> impl Content<TuiOut> + use<'_> {
        //row!(
            //self.player.play_status(),
            //self.player.next_status(),
            //self.editor.clip_status(),
            //self.editor.edit_status(),
        //)
    //}
    //fn sample (&self) -> impl Content<TuiOut> + use<'_> {
        //let note_pt = self.editor.note_point();
        //let sample_h = if self.compact { 0 } else { 5 };
        //Max::y(sample_h, Fill::xy(
            //Bsp::a(
                //Fill::x(Align::w(Fixed::y(1, self.sampler.status(note_pt)))),
                //self.sampler.viewer(note_pt))))
    //}
    //fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        //let w = self.size.w();
        //let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        //Fixed::x(if self.compact { 5 } else { pool_w },
            //PoolView(self.compact, &self.pool))
    //}
    //fn sampler (&self) -> impl Content<TuiOut> + use<'_> {
        //let note_pt = self.editor.note_point();
        //let sampler_w = if self.compact { 4 } else { 40 };
        //let sampler_y = if self.compact { 1 } else { 0 };
        //Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(self.sampler.list(self.compact, &self.editor))))
    //}
//}

///// Status bar for sequencer app
//#[derive(Clone)]
//pub struct GrooveboxStatus {
    //pub(crate) width:   usize,
    //pub(crate) cpu:     Option<String>,
    //pub(crate) size:    String,
    //pub(crate) playing: bool,
//}
//from!(|state: &Groovebox|GrooveboxStatus = {
    //let samples = state.clock().chunk.load(Relaxed);
    //let rate    = state.clock().timebase.sr.get();
    //let buffer  = samples as f64 / rate;
    //let width   = state.size.w();
    //Self {
        //width,
        //playing: state.clock().is_rolling(),
        //cpu:     state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
        //size:    format!("{}x{}│", width, state.size.h()),
    //}
//});
//render!(TuiOut: (self: GrooveboxStatus) => Fixed::y(2, lay!(
    //Self::help(),
    //Fill::xy(Align::se(Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats()))),
//)));
//impl GrooveboxStatus {
    //fn help () -> impl Content<TuiOut> {
        //let single = |binding, command|row!(" ", col!(
            //Tui::fg(TuiTheme::yellow(), binding),
            //command
        //));
        //let double = |(b1, c1), (b2, c2)|col!(
            //row!("  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,),
            //row!("  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,),
        //);
        //Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!(
            //single("SPACE", "play/pause"),
            //double(("▲▼▶◀", "cursor"),  ("Ctrl", "scroll"),  ),
            //double(("a",    "append"),  ("s",    "set note"),),
            //double((",.",   "length"),  ("<>",   "triplet"), ),
            //double(("[]",   "phrase"),  ("{}",   "order"),   ),
            //double(("q",    "enqueue"), ("e",    "edit"),    ),
            //double(("c",    "color"),   ("",     ""),),
        //))
    //}
    //fn stats (&self) -> impl Content<TuiOut> + use<'_> {
        //row!(&self.cpu, &self.size)
    //}
//}
//macro_rules! edn_context {
    //($Struct:ident |$l:lifetime, $state:ident| {
        //$($key:literal = $field:ident: $Type:ty => $expr:expr,)*
    //}) => {

        //#[derive(Default)]
        //pub struct EdnView<$l> { $($field: Option<$Type>),* }

        //impl<$l> EdnView<$l> {
            //pub fn parse <'e> (edn: &[Edn<'e>]) -> impl Fn(&$Struct) + use<'e> {
                //let imports = Self::imports_all(edn);
                //move |state| {
                    //let mut context = EdnView::default();
                    //for import in imports.iter() {
                        //context.import(state, import)
                    //}
                //}
            //}
            //fn imports_all <'e> (edn: &[Edn<'e>]) -> Vec<&'e str> {
                //let mut imports = vec![];
                //for edn in edn.iter() {
                    //for import in Self::imports_one(edn) {
                        //imports.push(import);
                    //}
                //}
                //imports
            //}
            //fn imports_one <'e> (edn: &Edn<'e>) -> Vec<&'e str> {
                //match edn {
                    //Edn::Symbol(import) => vec![import],
                    //Edn::List(edn) => Self::imports_all(edn.as_slice()),
                    //_ => vec![],
                //}
            //}
            //pub fn import (&mut self, $state: &$l$Struct, key: &str) {
                //match key {
                    //$($key => self.$field = Some($expr),)*
                    //_ => {}
                //}
            //}
        //}
    //}
//}

////impl Groovebox {
    ////fn status (&self) -> impl Content<TuiOut> + use<'_> {
        ////let note_pt = self.editor.note_point();
        ////Align::w(Fixed::y(1, ))
    ////}
    ////fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        ////let w = self.size.w();
        ////let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        ////Fixed::x(if self.compact { 5 } else { pool_w },
            ////)
    ////}
    ////fn sampler (&self) -> impl Content<TuiOut> + use<'_> {
        ////let sampler_w = if self.compact { 4 } else { 11 };
        ////let sampler_y = if self.compact { 1 } else { 0 };
        ////Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(
            ////SampleList::new(self.compact, &self.sampler, &self.editor))))
    ////}
////}
///////////////////////////////////////////////////////////////////////////////////////////////////
//render!(TuiOut: (self: Arranger) => self.size.of(EdnView::from_source(self, Self::EDN)));
//impl EdnViewData<TuiOut> for &Arranger {
    //fn get_content <'a> (&'a self, item: EdnItem<&'a str>) -> RenderBox<'a, TuiOut> {
        //use EdnItem::*;
        //let tracks_w = self.tracks_with_sizes().last().unwrap().3 as u16;
        //match item {
            //Nil             => Box::new(()),
            //Exp(items)      => Box::new(EdnView::from_items(*self, items.as_slice())),
            //Sym(":editor")  => (&self.editor).boxed(),
            //Sym(":pool")    => self.pool().boxed(),
            //Sym(":status")  => self.status().boxed(),
            //Sym(":toolbar") => self.toolbar().boxed(),
            //Sym(":tracks")  => self.track_row(tracks_w).boxed(),
            //Sym(":scenes")  => self.scene_row(tracks_w).boxed(),
            //Sym(":inputs")  => self.input_row(tracks_w).boxed(),
            //Sym(":outputs") => self.output_row(tracks_w).boxed(),
            //_ => panic!("no content for {item:?}")
        //}
    //}
//}
//impl Arranger {
    //const EDN: &'static str = include_str!("../edn/arranger.edn");
    //pub const LEFT_SEP: char = '▎';
    //pub const TRACK_MIN_WIDTH: usize = 9;

    //fn toolbar (&self) -> impl Content<TuiOut> + use<'_> {
        //Fill::x(Fixed::y(2, Align::x(ClockView::new(true, &self.clock))))
    //}
    //fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        //Align::e(Fixed::x(self.sidebar_w(), PoolView(self.compact, &self.pool)))
    //}
    //fn status (&self) -> impl Content<TuiOut> + use<'_> {
        //Bsp::e(self.editor.clip_status(), self.editor.edit_status())
    //}
    //fn is_editing (&self) -> bool {
        // !self.pool.visible
    //}
    //fn sidebar_w (&self) -> u16 {
        //let w = self.size.w();
        //let w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        //let w = if self.pool.visible { w } else { 8 };
        //w
    //}
    //fn editor_w (&self) -> usize {
        ////self.editor.note_len() / self.editor.note_zoom().get()
        //(5 + (self.editor.time_len().get() / self.editor.time_zoom().get()))
            //.min(self.size.w().saturating_sub(20))
            //.max(16)
        ////self.editor.time_axis().get().max(16)
        ////50
    //}
    //pub fn scenes_with_sizes (&self, h: usize)
        //-> impl Iterator<Item = (usize, &ArrangerScene, usize, usize)>
    //{
        //let mut y = 0;
        //let editing = self.is_editing();
        //let (selected_track, selected_scene) = match self.selected {
            //ArrangerSelection::Clip(t, s) => (Some(t), Some(s)),
            //_ => (None, None)
        //};
        //self.scenes.iter().enumerate().map(move|(s, scene)|{
            //let active = editing && selected_track.is_some() && selected_scene == Some(s);
            //let height = if active { 15 } else { h };
            //let data   = (s, scene, y, y + height);
            //y += height;
            //data
        //})
    //}
    //pub fn tracks_with_sizes (&self)
        //-> impl Iterator<Item = (usize, &ArrangerTrack, usize, usize)>
    //{
        //tracks_with_sizes(self.tracks.iter(), match self.selected {
            //ArrangerSelection::Track(t)   if self.is_editing() => Some(t),
            //ArrangerSelection::Clip(t, _) if self.is_editing() => Some(t),
            //_ => None
        //}, self.editor_w())
    //}

    //fn play_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        //let h = 2;
        //Fixed::y(h, Bsp::e(
            //Fixed::xy(self.sidebar_w() as u16, h, self.play_header()),
            //Fill::x(Align::c(Fixed::xy(tracks_w, h, self.play_cells())))
        //))
    //}
    //fn play_header (&self) -> BoxThunk<TuiOut> {
        //(||Tui::bold(true, Tui::fg(TuiTheme::g(128), "Playing")).boxed()).into()
    //}
    //fn play_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            ////let color = track.color;
            //let color: ItemPalette = track.color.dark.into();
            //let timebase = self.clock().timebase();
            //let value = Tui::fg_bg(color.lightest.rgb, color.base.rgb,
                //if let Some((_, Some(clip))) = track.player.play_clip().as_ref() {
                    //let length  = clip.read().unwrap().length;
                    //let elapsed = track.player.pulses_since_start().unwrap() as usize;
                    //format!("+{:>}", timebase.format_beats_1_short((elapsed % length) as f64))
                //} else {
                    //String::new()
                //});
            //let cell = Bsp::s(value, phat_hi(color.dark.rgb, color.darker.rgb));
            //Tui::bg(color.base.rgb, map_east(x1 as u16, (x2 - x1) as u16, cell))
        //})).boxed()).into()
    //}

    //fn next_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        //let h = 2;
        //Fixed::y(h, Bsp::e(
            //Fixed::xy(self.sidebar_w() as u16, h, self.next_header()),
            //Fill::x(Align::c(Fixed::xy(tracks_w, h, self.next_cells())))
        //))
    //}
    //fn next_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(||Tui::bold(true, Tui::fg(TuiTheme::g(128), "Next")).boxed()).into()
    //}
    //fn next_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            //let color: ItemPalette = track.color;
            //let color: ItemPalette = track.color.dark.into();
            //let current  = &self.clock().playhead;
            //let timebase = &current.timebase;
            //let cell = Self::cell(color, Tui::bold(true, {
                //let mut result = String::new();
                //if let Some((t, _)) = track.player.next_clip().as_ref() {
                    //let target  = t.pulse.get();
                    //let current = current.pulse.get();
                    //if target > current {
                        //result = format!("-{:>}", timebase.format_beats_0_short(target - current))
                    //}
                //}
                //result
            //}));
            //let cell = Tui::fg_bg(color.lightest.rgb, color.base.rgb, cell);
            //let cell = Bsp::s(cell, phat_hi(color.dark.rgb, color.darker.rgb));
            //Tui::bg(color.base.rgb, map_east(x1 as u16, (x2 - x1) as u16, cell))
        //})).boxed()).into()
    //}
    ///// beats until switchover
    //fn cell_until_next (track: &ArrangerTrack, current: &Arc<Moment>)
        //-> Option<impl Content<TuiOut>>
    //{
        //let timebase = &current.timebase;
        //let mut result = String::new();
        //if let Some((t, _)) = track.player.next_clip().as_ref() {
            //let target  = t.pulse.get();
            //let current = current.pulse.get();
            //if target > current {
                //result = format!("-{:>}", timebase.format_beats_0_short(target - current))
            //}
        //}
        //Some(result)
    //}

    //fn track_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        //let h = 3;
        //let border = |x|x;//Rugged(Style::default().fg(Color::Rgb(0,0,0)).bg(Color::Reset)).enclose2(x);
        //Fixed::y(h, Bsp::e(
            //Fixed::xy(self.sidebar_w() as u16, h, self.track_header()),
            //Fill::x(Align::c(Fixed::xy(tracks_w, h, border(self.track_cells()))))
        //))
    //}
    //fn track_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(||Tui::bold(true, Bsp::s(
            //row!(
                //Tui::fg(TuiTheme::g(128), "add "),
                //Tui::fg(TuiTheme::orange(), "t"),
                //Tui::fg(TuiTheme::g(128), "rack"),
            //),
            //row!(
                //Tui::fg(TuiTheme::orange(), "a"),
                //Tui::fg(TuiTheme::g(128), "dd scene"),
            //),
        //).boxed())).into()
    //}
    //fn track_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //let iter = ||self.tracks_with_sizes();
        //(move||Align::x(Map::new(iter, move|(_, track, x1, x2), i| {
            //let name   = Push::x(1, &track.name);
            //let color  = track.color;
            //let fg     = color.lightest.rgb;
            //let bg     = color.base.rgb;
            //let active = self.selected.track() == Some(i);
            //let bfg    = if active { Color::Rgb(255,255,255) } else { Color::Rgb(0,0,0) };
            //let border = Style::default().fg(bfg).bg(bg);
            //Tui::bg(bg, map_east(x1 as u16, (x2 - x1) as u16,
                //Outer(border).enclose(Tui::fg_bg(fg, bg, Tui::bold(true, Fill::x(Align::x(name)))))
            //))
        //})).boxed()).into()
    //}

    //fn input_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        //let h = 2 + self.midi_ins[0].connect.len() as u16;
        //Fixed::y(h, Bsp::e(
            //Fixed::xy(self.sidebar_w() as u16, h, self.input_header()),
            //Fill::x(Align::c(Fixed::xy(tracks_w, h, self.input_cells())))
        //))
    //}
    //fn input_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(||Bsp::s(
            //Tui::bold(true, row!(
                //Tui::fg(TuiTheme::g(128), "midi "),
                //Tui::fg(TuiTheme::orange(), "I"),
                //Tui::fg(TuiTheme::g(128), "ns"),
            //)),
            //Bsp::s(
                //Fill::x(Tui::bold(true,  Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64),
                    //Align::w(&self.midi_ins[0].name)))),
                //self.midi_ins.get(0)
                    //.and_then(|midi_in|midi_in.connect.get(0))
                    //.map(|connect|Fill::x(Align::w(
                        //Tui::bold(false, Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64), connect.info())))))
            //)
        //).boxed()).into()
    //}
    //fn input_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            //let w = (x2 - x1) as u16;
            //let color: ItemPalette = track.color.dark.into();
            //map_east(x1 as u16, w, Fixed::x(w, Self::cell(color, Bsp::n(
                //Self::rec_mon(color.base.rgb, false, false),
                //phat_hi(color.base.rgb, color.dark.rgb)
            //))))
        //})).boxed()).into()
    //}
    //fn rec_mon (bg: Color, rec: bool, mon: bool) -> impl Content<TuiOut> {
        //row!(
          //Tui::fg_bg(if rec { Color::Red   } else { bg }, bg, "▐"),
          //Tui::fg_bg(if rec { Color::White } else { Color::Rgb(0,0,0) }, bg, "REC"),
          //Tui::fg_bg(if rec { Color::White } else { bg }, bg, "▐"),
          //Tui::fg_bg(if mon { Color::White } else { Color::Rgb(0,0,0) }, bg, "MON"),
          //Tui::fg_bg(if mon { Color::White } else { bg }, bg, "▌"),
        //)
    //}

    //fn output_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        //let h = 2 + self.midi_outs[0].connect.len() as u16;
        //Fixed::y(h, Bsp::e(
            //Fixed::xy(self.sidebar_w() as u16, h, self.output_header()),
            //Fill::x(Align::c(Fixed::xy(tracks_w, h, self.output_cells())))
        //))
    //}
    //fn output_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(||Bsp::s(
            //Tui::bold(true, row!(
                //Tui::fg(TuiTheme::g(128), "midi "),
                //Tui::fg(TuiTheme::orange(), "O"),
                //Tui::fg(TuiTheme::g(128), "uts"),
            //)),
            //Bsp::s(
                //Fill::x(Tui::bold(true,  Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64),
                    //Align::w(&self.midi_outs[0].name)))),
                //self.midi_outs.get(0)
                    //.and_then(|midi_out|midi_out.connect.get(0))
                    //.map(|connect|Fill::x(Align::w(
                        //Tui::bold(false, Tui::fg_bg(TuiTheme::g(224), TuiTheme::g(64), connect.info())))))
            //),
        //).boxed()).into()
    //}
    //fn output_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(move||Align::x(Map::new(||self.tracks_with_sizes(), move|(_, track, x1, x2), i| {
            //let w = (x2 - x1) as u16;
            //let color: ItemPalette = track.color.dark.into();
            //map_east(x1 as u16, w, Fixed::x(w, Self::cell(color, Bsp::n(
                //Self::mute_solo(color.base.rgb, false, false),
                //phat_hi(color.dark.rgb, color.darker.rgb)
            //))))
        //})).boxed()).into()
    //}
    //fn mute_solo (bg: Color, mute: bool, solo: bool) -> impl Content<TuiOut> {
        //row!(
          //Tui::fg_bg(if mute { Color::White } else { Color::Rgb(0,0,0) }, bg, "MUTE"),
          //Tui::fg_bg(if mute { Color::White } else { bg }, bg, "▐"),
          //Tui::fg_bg(if solo { Color::White } else { Color::Rgb(0,0,0) }, bg, "SOLO"),
        //)
    //}

    //fn scene_row (&self, tracks_w: u16) -> impl Content<TuiOut> + '_ {
        //let h = (self.size.h() as u16).saturating_sub(8).max(8);
        //let border = |x|x;//Skinny(Style::default().fg(Color::Rgb(0,0,0)).bg(Color::Reset)).enclose2(x);
        //Bsp::e(
            //Tui::bg(Color::Reset, Fixed::xy(self.sidebar_w() as u16, h, self.scene_headers())),
            //Tui::bg(Color::Reset, Fill::x(Align::c(Fixed::xy(tracks_w, h, border(self.scene_cells())))))
        //)
    //}
    //fn scene_headers <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //(||{
            //let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
            //let selected = self.selected.scene();
            //Fill::y(Align::c(Map::new(||self.scenes_with_sizes(2), move|(_, scene, y1, y2), i| {
                //let h      = (y2 - y1) as u16;
                //let name   = format!("🭬{}", &scene.name);
                //let color  = scene.color;
                //let active = selected == Some(i);
                //let mid    = if active { color.light } else { color.base };
                //let top    = Some(last_color.read().unwrap().base.rgb);
                //let cell   = phat_sel_3(
                    //active,
                    //Tui::bold(true, name.clone()),
                    //Tui::bold(true, name),
                    //top,
                    //mid.rgb,
                    //Color::Rgb(0, 0, 0)
                //);
                //*last_color.write().unwrap() = color;
                //map_south(y1 as u16, h + 1, Fixed::y(h + 1, cell))
            //}))).boxed()
        //}).into()
    //}
    //fn scene_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        //let editing = self.is_editing();
        //let tracks  = move||self.tracks_with_sizes();
        //let scenes  = ||self.scenes_with_sizes(2);
        //let selected_track = self.selected.track();
        //let selected_scene = self.selected.scene();
        //(move||Fill::y(Align::c(Map::new(tracks, move|(_, track, x1, x2), t| {
            //let w = (x2 - x1) as u16;
            //let color: ItemPalette = track.color.dark.into();
            //let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
            //let cells = Map::new(scenes, move|(_, scene, y1, y2), s| {
                //let h = (y2 - y1) as u16;
                //let color = scene.color;
                //let (name, fg, bg) = if let Some(c) = &scene.clips[t] {
                    //let c = c.read().unwrap();
                    //(c.name.to_string(), c.color.lightest.rgb, c.color.base.rgb)
                //} else {
                    //("⏹ ".to_string(), TuiTheme::g(64), TuiTheme::g(32))
                //};
                //let last   = last_color.read().unwrap().clone();
                //let active = editing && selected_scene == Some(s) && selected_track == Some(t);
                //let editor = Thunk::new(||&self.editor);
                //let cell   = Thunk::new(move||phat_sel_3(
                    //selected_track == Some(t) && selected_scene == Some(s),
                    //Tui::fg(fg, Push::x(1, Tui::bold(true, name.to_string()))),
                    //Tui::fg(fg, Push::x(1, Tui::bold(true, name.to_string()))),
                    //if selected_track == Some(t) && selected_scene.map(|s|s+1) == Some(s) {
                        //None
                    //} else {
                        //Some(bg.into())
                    //},
                    //bg.into(),
                    //bg.into(),
                //));
                //let cell = Either(active, editor, cell);
                //*last_color.write().unwrap() = bg.into();
                //map_south(
                    //y1 as u16,
                    //h + 1,
                    //Fill::x(Fixed::y(h + 1, cell))
                //)
            //});
            //let column = Fixed::x(w, Tui::bg(Color::Reset, Align::y(cells)).boxed());
            //Fixed::x(w, map_east(x1 as u16, w, column))
        //}))).boxed()).into()
    //}
    //fn cell_clip <'a> (
        //scene: &'a ArrangerScene, index: usize, track: &'a ArrangerTrack, w: u16, h: u16
    //) -> impl Content<TuiOut> + use<'a> {
        //scene.clips.get(index).map(|clip|clip.as_ref().map(|clip|{
            //let clip = clip.read().unwrap();
            //let mut bg = TuiTheme::border_bg();
            //let name   = clip.name.to_string();
            //let max_w  = name.len().min((w as usize).saturating_sub(2));
            //let color  = clip.color;
            //bg = color.dark.rgb;
            //if let Some((_, Some(ref playing))) = track.player.play_clip() {
                //if *playing.read().unwrap() == *clip {
                    //bg = color.light.rgb
                //}
            //};
            //Fixed::xy(w, h, &Tui::bg(bg, Push::x(1, Fixed::x(w, &name.as_str()[0..max_w]))));
        //}))
    //}

    //fn track_column_separators <'a> (&'a self) -> impl Content<TuiOut> + 'a {
        //let scenes_w = 16;//.max(SCENES_W_OFFSET + ArrangerScene::longest_name(&self.scenes) as u16);
        //let fg = Color::Rgb(64,64,64);
        //Map::new(move||self.tracks_with_sizes(), move|(_n, _track, x1, x2), _i|{
            //Push::x(scenes_w, map_east(x1 as u16, (x2 - x1) as u16,
                //Fixed::x((x2 - x1) as u16, Tui::fg(fg, RepeatV(&"·")))))
        //})
    //}

    //pub fn track_widths (tracks: &[ArrangerTrack]) -> Vec<(usize, usize)> {
        //let mut widths = vec![];
        //let mut total = 0;
        //for track in tracks.iter() {
            //let width = track.width;
            //widths.push((width, total));
            //total += width;
        //}
        //widths.push((0, total));
        //widths
    //}

    //fn scene_row_sep <'a> (&'a self) -> impl Content<TuiOut> + 'a {
        //let fg = Color::Rgb(255,255,255);
        //Map::new(move||self.scenes_with_sizes(1), |_, _|"")
        ////Map(||rows.iter(), |(_n, _scene, y1, _y2), _i| {
            ////let y = to.area().y() + (y / PPQ) as u16 + 1;
            ////if y >= to.buffer.area.height { break }
            ////for x in to.area().x()..to.area().x2().saturating_sub(2) {
                //////if x < to.buffer.area.x && y < to.buffer.area.y {
                    ////if let Some(cell) = to.buffer.cell_mut(ratatui::prelude::Position::from((x, y))) {
                        ////cell.modifier = Modifier::UNDERLINED;
                        ////cell.underline_color = fg;
                    ////}
                //////}
            ////}
        ////})
    //}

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

    ///// A 1-row cell.
    //fn cell <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
        //Tui::fg_bg(color.lightest.rgb, color.base.rgb, Fixed::y(1, field))
    //}
//}
