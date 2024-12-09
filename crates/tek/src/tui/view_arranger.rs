use crate::*;

// Layout for standalone arranger app.
render!(|self: ArrangerTui|{
    let arranger_focused = self.arranger_focused();
    let border = Lozenge(Style::default().bg(TuiTheme::border_bg()).fg(TuiTheme::border_fg(arranger_focused)));
    col_up!([
        TransportView::from(self),
        col!([
            Tui::fixed_y(self.splits[0], lay!([
                border.wrap(Tui::grow_y(1, Layers::new(move |add|{
                    match self.mode {
                        ArrangerMode::Horizontal =>
                            add(&arranger_content_horizontal(self))?,
                        ArrangerMode::Vertical(factor) =>
                            add(&arranger_content_vertical(self, factor))?
                    };
                    add(&self.size)
                }))),
                self.size,
                Tui::push_x(1, Tui::fg(
                    TuiTheme::title_fg(arranger_focused),
                    format!("[{}] Arranger", if self.entered {
                        "■"
                    } else {
                        " "
                    })
                ))
            ])),
            Split::right(
                self.splits[1],
                PhraseListView::from(self),
                PhraseView::from(self),
            )
        ])
    ])
});

/// Display mode of arranger
#[derive(Clone, PartialEq)]
pub enum ArrangerMode {
    /// Tracks are rows
    Horizontal,
    /// Tracks are columns
    Vertical(usize),
}

/// Arranger display mode can be cycled
impl ArrangerMode {
    /// Cycle arranger display mode
    pub fn to_next (&mut self) {
        *self = match self {
            Self::Horizontal  => Self::Vertical(1),
            Self::Vertical(1) => Self::Vertical(2),
            Self::Vertical(2) => Self::Vertical(2),
            Self::Vertical(0) => Self::Horizontal,
            Self::Vertical(_) => Self::Vertical(0),
        }
    }
}

pub trait ArrangerViewState {
    fn arranger_focused (&self) -> bool;
}
impl ArrangerViewState for ArrangerTui {
    fn arranger_focused (&self) -> bool {
        self.focused() == ArrangerFocus::Arranger
    }
}

fn track_widths (tracks: &[ArrangerTrack]) -> Vec<(usize, usize)> {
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

fn any_size <E: Engine> (_: E::Size) -> Perhaps<E::Size>{
    Ok(Some([0.into(),0.into()].into()))
}

fn custom_render <F: Fn(&mut TuiOutput)->Usually<()>+Send+Sync> (render: F) -> impl Render<Tui> {
    Widget::new(|_|Ok(Some([0u16,0u16].into())), render)
}

pub fn arranger_content_vertical (
    view: &ArrangerTui,
    factor: usize
) -> impl Render<Tui> + use<'_> {
    lay!([
        Tui::at_se(Tui::fill_xy(Tui::pull_x(1, Tui::fg(TuiTheme::title_fg(view.arranger_focused()),
            format!("{}x{}", view.size.w(), view.size.h()))
        ))),
        Tui::bg(view.color.rgb, lay!(![
            ArrangerVerticalColumnSeparator::from(view),
            ArrangerVerticalRowSeparator::from((view, factor)),
            col!(![
                ArrangerVerticalHeader::from(view),
                ArrangerVerticalContent::from((view, factor)),
            ]),
            ArrangerVerticalCursor::from((view, factor)),
        ])),
    ])
}

struct ArrangerVerticalColumnSeparator {
    cols: Vec<(usize, usize)>,
    scenes_w: u16,
    sep_fg: Color,
}
impl From<&ArrangerTui> for ArrangerVerticalColumnSeparator {
    fn from (state: &ArrangerTui) -> Self {
        Self {
            cols:     track_widths(state.tracks()),
            scenes_w: 3 + ArrangerScene::longest_name(state.scenes()) as u16,
            sep_fg:   TuiTheme::separator_fg(false),
        }
    }
}
render!(|self: ArrangerVerticalColumnSeparator|custom_render(move|to: &mut TuiOutput|{
    let style = Some(Style::default().fg(self.sep_fg));
    Ok(for x in self.cols.iter().map(|col|col.1) {
        let x = self.scenes_w + to.area().x() + x as u16;
        for y in to.area().y()..to.area().y2() {
            to.blit(&"▎", x, y, style);
        }
    })
}));

struct ArrangerVerticalRowSeparator {
    rows: Vec<(usize, usize)>,
    sep_fg: Color,
}
impl From<(&ArrangerTui, usize)> for ArrangerVerticalRowSeparator {
    fn from ((state, factor): (&ArrangerTui, usize)) -> Self {
        Self {
            rows:    ArrangerScene::ppqs(state.scenes(), factor),
            sep_fg:  TuiTheme::separator_fg(false),
        }
    }
}

render!(|self: ArrangerVerticalRowSeparator|custom_render(move|to: &mut TuiOutput|{
    Ok(for y in self.rows.iter().map(|row|row.1) {
        let y = to.area().y() + (y / PPQ) as u16 + 1;
        if y >= to.buffer.area.height { break }
        for x in to.area().x()..to.area().x2().saturating_sub(2) {
            if x < to.buffer.area.x && y < to.buffer.area.y {
                let cell = to.buffer.get_mut(x, y);
                cell.modifier = Modifier::UNDERLINED;
                cell.underline_color = self.sep_fg;
            }
        }
    })
}));

struct ArrangerVerticalCursor {
    cols:     Vec<(usize, usize)>,
    rows:     Vec<(usize, usize)>,
    focused:  bool,
    selected: ArrangerSelection,
    scenes_w: u16,
    header_h: u16,
}
impl From<(&ArrangerTui, usize)> for ArrangerVerticalCursor {
    fn from ((state, factor): (&ArrangerTui, usize)) -> Self {
        Self {
            cols:     track_widths(state.tracks()),
            rows:     ArrangerScene::ppqs(state.scenes(), factor),
            focused:  state.arranger_focused(),
            selected: state.selected,
            scenes_w: 3 + ArrangerScene::longest_name(state.scenes()) as u16,
            header_h: 3,
        }
    }
}
render!(|self: ArrangerVerticalCursor|custom_render(move|to: &mut TuiOutput|{
    let area     = to.area();
    let focused  = self.focused;
    let selected = self.selected;
    let get_track_area = |t: usize| [
        self.scenes_w + area.x() + self.cols[t].1 as u16, area.y(),
        self.cols[t].0 as u16, area.h(),
    ];
    let get_scene_area = |s: usize| [
        area.x(), self.header_h + area.y() + (self.rows[s].1 / PPQ) as u16,
        area.w(), (self.rows[s].0 / PPQ) as u16
    ];
    let get_clip_area = |t: usize, s: usize| [
        self.scenes_w + area.x() + self.cols[t].1 as u16,
        self.header_h + area.y() + (self.rows[s].1/PPQ) as u16,
        self.cols[t].0 as u16,
        (self.rows[s].0 / PPQ) as u16
    ];
    let mut track_area: Option<[u16;4]> = None;
    let mut scene_area: Option<[u16;4]> = None;
    let mut clip_area:  Option<[u16;4]> = None;
    let area = match selected {
        ArrangerSelection::Mix => area,
        ArrangerSelection::Track(t) => {
            track_area = Some(get_track_area(t));
            area
        },
        ArrangerSelection::Scene(s) => {
            scene_area = Some(get_scene_area(s));
            area
        },
        ArrangerSelection::Clip(t, s) => {
            track_area = Some(get_track_area(t));
            scene_area = Some(get_scene_area(s));
            clip_area  = Some(get_clip_area(t, s));
            area
        },
    };
    let bg = TuiTheme::border_bg();
    if let Some([x, y, width, height]) = track_area {
        to.fill_fg([x,         y, 1, height], bg);
        to.fill_fg([x + width, y, 1, height], bg);
    }
    if let Some([_, y, _, height]) = scene_area {
        to.fill_ul([area.x(), y - 1,          area.w(), 1], bg);
        to.fill_ul([area.x(), y + height - 1, area.w(), 1], bg);
    }
    Ok(if focused {
        to.render_in(if let Some(clip_area) = clip_area { clip_area }
        else if let Some(track_area) = track_area { track_area.clip_h(self.header_h) }
        else if let Some(scene_area) = scene_area { scene_area.clip_w(self.scenes_w) }
        else { area.clip_w(self.scenes_w).clip_h(self.header_h) }, &CORNERS)?
    })
}));

struct ArrangerVerticalHeader<'a> {
    tracks:   &'a Vec<ArrangerTrack>,
    cols:     Vec<(usize, usize)>,
    focused:  bool,
    selected: ArrangerSelection,
    scenes_w: u16,
    header_h: u16,
    timebase: &'a Arc<Timebase>,
    current:  &'a Arc<Moment>,
}
impl<'a> From<&'a ArrangerTui> for ArrangerVerticalHeader<'a> {
    fn from (state: &'a ArrangerTui) -> Self {
        Self {
            tracks:   &state.tracks,
            cols:     track_widths(state.tracks()),
            focused:  state.arranger_focused(),
            selected: state.selected,
            scenes_w: 3 + ArrangerScene::longest_name(state.scenes()) as u16,
            header_h: 3,
            timebase: state.clock().timebase(),
            current:  &state.clock().playhead,
        }
    }
}
render!(|self: ArrangerVerticalHeader<'a>|row!(
    (track, w) in self.tracks.iter().zip(self.cols.iter().map(|col|col.0)) => {
        // name and width of track
        let name   = track.name().read().unwrap();
        let max_w  = w.saturating_sub(1).min(name.len()).max(2);
        let name   = format!("▎{}", &name[0..max_w]);
        let name   = Tui::bold(true, name);
        // beats elapsed
        let elapsed = if let Some((_, Some(phrase))) = track.player.play_phrase().as_ref() {
            let length  = phrase.read().unwrap().length;
            let elapsed = track.player.pulses_since_start().unwrap();
            let elapsed = self.timebase.format_beats_1_short(
                (elapsed as usize % length) as f64
            );
            format!("▎+{elapsed:>}")
        } else {
            String::from("▎")
        };
        // beats until switchover
        let until_next = track.player.next_phrase().as_ref().map(|(t, _)|{
            let target  = t.pulse.get();
            let current = self.current.pulse.get();
            if target > current {
                let remaining = target - current;
                format!("▎-{:>}", self.timebase.format_beats_0_short(remaining))
            } else {
                String::new()
            }
        }).unwrap_or(String::from("▎"));
        let timer = Tui::to_south(until_next, elapsed);
        // name of active MIDI input
        let _input = format!("▎>{}", track.player.midi_ins().get(0)
            .map(|port|port.short_name())
            .transpose()?
            .unwrap_or("(none)".into()));
        // name of active MIDI output
        let _output = format!("▎<{}", track.player.midi_outs().get(0)
            .map(|port|port.short_name())
            .transpose()?
            .unwrap_or("(none)".into()));
        Tui::push_x(self.scenes_w,
            Tui::bg(track.color().rgb,
            Tui::min_xy(w as u16, self.header_h,
            Tui::to_south(name, timer))))
    }
));

struct ArrangerVerticalContent<'a> {
    size:     &'a Measure<Tui>,
    scenes:   &'a Vec<ArrangerScene>,
    tracks:   &'a Vec<ArrangerTrack>,
    rows:     Vec<(usize, usize)>,
    cols:     Vec<(usize, usize)>,
    header_h: u16,
}
impl<'a> From<(&'a ArrangerTui, usize)> for ArrangerVerticalContent<'a> {
    fn from ((state, factor): (&'a ArrangerTui, usize)) -> Self {
        Self {
            size:     &state.size,
            scenes:   &state.scenes,
            tracks:   &state.tracks,
            rows:     ArrangerScene::ppqs(state.scenes(), factor),
            cols:     track_widths(state.tracks()),
            header_h: 3,
        }
    }
}
render!(|self: ArrangerVerticalContent<'a>|Tui::fixed_y(
    (self.size.h() as u16).saturating_sub(self.header_h),
    col!((scene, pulses) in self.scenes.iter().zip(self.rows.iter().map(|row|row.0)) => {
        let height = 1.max((pulses / PPQ) as u16);
        let playing = scene.is_playing(self.tracks);
        Tui::fixed_y(
            height,
            Tui::to_east(
                Tui::to_east(
                    if playing { "▶ " } else { "  " },
                    Tui::bold(true, scene.name.read().unwrap().as_str())
                ),
                row!((track, w) in self.cols.iter().map(|col|col.0).enumerate() => {
                    Tui::fixed_xy(w as u16, height, Layers::new(move |add|{
                        let mut bg = TuiTheme::border_bg();
                        match (self.tracks.get(track), scene.clips.get(track)) {
                            (Some(track), Some(Some(phrase))) => {
                                let name = &(phrase as &Arc<RwLock<Phrase>>).read().unwrap().name;
                                let name = format!("{}", name);
                                let max_w = name.len().min((w as usize).saturating_sub(2));
                                let color = phrase.read().unwrap().color;
                                bg = color.dark.rgb;
                                if let Some((_, Some(ref playing))) = track.player.play_phrase() {
                                    if *playing.read().unwrap() == *phrase.read().unwrap() {
                                        bg = color.light.rgb
                                    }
                                };
                                add(&Tui::fixed_x(w as u16, Tui::push_x(1, &name.as_str()[0..max_w])))?;
                            },
                            _ => {}
                        };
                        //add(&Background(bg))
                        Ok(())
                    }))
                })
            )
        )
    })
));

pub fn arranger_content_horizontal (
    view: &ArrangerTui,
) -> impl Render<Tui> + use<'_> {
    todo!()
}
    //let focused = view.arranger_focused();
    //let _tracks = view.tracks();
    //lay!(
        //focused.then_some(Background(TuiTheme::border_bg())),
        //row!(
            //// name
            //Widget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                //todo!()
                ////let Self(tracks, selected) = self;
                ////let yellow = Some(Style::default().yellow().bold().not_dim());
                ////let white  = Some(Style::default().white().bold().not_dim());
                ////let area = to.area();
                ////let area = [area.x(), area.y(), 3 + 5.max(track_name_max_len(tracks)) as u16, area.h()];
                ////let offset = 0; // track scroll offset
                ////for y in 0..area.h() {
                    ////if y == 0 {
                        ////to.blit(&"Mixer", area.x() + 1, area.y() + y, Some(DIM))?;
                    ////} else if y % 2 == 0 {
                        ////let index = (y as usize - 2) / 2 + offset;
                        ////if let Some(track) = tracks.get(index) {
                            ////let selected = selected.track() == Some(index);
                            ////let style = if selected { yellow } else { white };
                            ////to.blit(&format!(" {index:>02} "), area.x(), area.y() + y, style)?;
                            ////to.blit(&*track.name.read().unwrap(), area.x() + 4, area.y() + y, style)?;
                        ////}
                    ////}
                ////}
                ////Ok(Some(area))
            //}),
            //// monitor
            //Widget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                //todo!()
                ////let Self(tracks) = self;
                ////let mut area = to.area();
                ////let on  = Some(Style::default().not_dim().green().bold());
                ////let off = Some(DIM);
                ////area.x += 1;
                ////for y in 0..area.h() {
                    ////if y == 0 {
                        //////" MON ".blit(to.buffer, area.x, area.y + y, style2)?;
                    ////} else if y % 2 == 0 {
                        ////let index = (y as usize - 2) / 2;
                        ////if let Some(track) = tracks.get(index) {
                            ////let style = if track.monitoring { on } else { off };
                            ////to.blit(&" MON ", area.x(), area.y() + y, style)?;
                        ////} else {
                            ////area.height = y;
                            ////break
                        ////}
                    ////}
                ////}
                ////area.width = 4;
                ////Ok(Some(area))
            //}),
            //// record
            //Widget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                //todo!()
                ////let Self(tracks) = self;
                ////let mut area = to.area();
                ////let on  = Some(Style::default().not_dim().red().bold());
                ////let off = Some(Style::default().dim());
                ////area.x += 1;
                ////for y in 0..area.h() {
                    ////if y == 0 {
                        //////" REC ".blit(to.buffer, area.x, area.y + y, style2)?;
                    ////} else if y % 2 == 0 {
                        ////let index = (y as usize - 2) / 2;
                        ////if let Some(track) = tracks.get(index) {
                            ////let style = if track.recording { on } else { off };
                            ////to.blit(&" REC ", area.x(), area.y() + y, style)?;
                        ////} else {
                            ////area.height = y;
                            ////break
                        ////}
                    ////}
                ////}
                ////area.width = 4;
                ////Ok(Some(area))
            //}),
            //// overdub
            //Widget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                //todo!()
                ////let Self(tracks) = self;
                ////let mut area = to.area();
                ////let on  = Some(Style::default().not_dim().yellow().bold());
                ////let off = Some(Style::default().dim());
                ////area.x = area.x + 1;
                ////for y in 0..area.h() {
                    ////if y == 0 {
                        //////" OVR ".blit(to.buffer, area.x, area.y + y, style2)?;
                    ////} else if y % 2 == 0 {
                        ////let index = (y as usize - 2) / 2;
                        ////if let Some(track) = tracks.get(index) {
                            ////to.blit(&" OVR ", area.x(), area.y() + y, if track.overdub {
                                ////on
                            ////} else {
                                ////off
                            ////})?;
                        ////} else {
                            ////area.height = y;
                            ////break
                        ////}
                    ////}
                ////}
                ////area.width = 4;
                ////Ok(Some(area))
            //}),
            //// erase
            //Widget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                //todo!()
                ////let Self(tracks) = self;
                ////let mut area = to.area();
                ////let off = Some(Style::default().dim());
                ////area.x = area.x + 1;
                ////for y in 0..area.h() {
                    ////if y == 0 {
                        //////" DEL ".blit(to.buffer, area.x, area.y + y, style2)?;
                    ////} else if y % 2 == 0 {
                        ////let index = (y as usize - 2) / 2;
                        ////if let Some(_) = tracks.get(index) {
                            ////to.blit(&" DEL ", area.x(), area.y() + y, off)?;
                        ////} else {
                            ////area.height = y;
                            ////break
                        ////}
                    ////}
                ////}
                ////area.width = 4;
                ////Ok(Some(area))
            //}),
            //// gain
            //Widget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                //todo!()
                ////let Self(tracks) = self;
                ////let mut area = to.area();
                ////let off = Some(Style::default().dim());
                ////area.x = area.x() + 1;
                ////for y in 0..area.h() {
                    ////if y == 0 {
                        //////" GAIN ".blit(to.buffer, area.x, area.y + y, style2)?;
                    ////} else if y % 2 == 0 {
                        ////let index = (y as usize - 2) / 2;
                        ////if let Some(_) = tracks.get(index) {
                            ////to.blit(&" +0.0 ", area.x(), area.y() + y, off)?;
                        ////} else {
                            ////area.height = y;
                            ////break
                        ////}
                    ////}
                ////}
                ////area.width = 7;
                ////Ok(Some(area))
            //}),
            //// scenes
            //Widget::new(|_|{todo!()}, |to: &mut TuiOutput|{
                //let [x, y, _, height] = to.area();
                //let mut x2 = 0;
                //Ok(for (scene_index, scene) in view.scenes().iter().enumerate() {
                    //let active_scene = view.selected.scene() == Some(scene_index);
                    //let sep = Some(if active_scene {
                        //Style::default().yellow().not_dim()
                    //} else {
                        //Style::default().dim()
                    //});
                    //for y in y+1..y+height {
                        //to.blit(&"│", x + x2, y, sep);
                    //}
                    //let name = scene.name.read().unwrap();
                    //let mut x3 = name.len() as u16;
                    //to.blit(&*name, x + x2, y, sep);
                    //for (i, clip) in scene.clips.iter().enumerate() {
                        //let active_track = view.selected.track() == Some(i);
                        //if let Some(clip) = clip {
                            //let y2 = y + 2 + i as u16 * 2;
                            //let label = format!("{}", clip.read().unwrap().name);
                            //to.blit(&label, x + x2, y2, Some(if active_track && active_scene {
                                //Style::default().not_dim().yellow().bold()
                            //} else {
                                //Style::default().not_dim()
                            //}));
                            //x3 = x3.max(label.len() as u16)
                        //}
                    //}
                    //x2 = x2 + x3 + 1;
                //})
            //}),
        //)
    //)
//}
