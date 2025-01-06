use crate::*;

mod arranger_command; pub(crate) use self::arranger_command::*;
mod arranger_scene;   pub(crate) use self::arranger_scene::*;
mod arranger_select;  pub(crate) use self::arranger_select::*;
mod arranger_track;   pub(crate) use self::arranger_track::*;
mod arranger_mode;    pub(crate) use self::arranger_mode::*;
mod arranger_h;
mod arranger_v_clips;  pub(crate) use self::arranger_v_clips::*;
mod arranger_v_cursor; pub(crate) use self::arranger_v_cursor::*;
mod arranger_v_sep;    pub(crate) use self::arranger_v_sep::*;

pub(crate) const HEADER_H:        u16 = 5;
pub(crate) const SCENES_W_OFFSET: u16 = 3;

/// Root view for standalone `tek_arranger`
pub struct Arranger {
    jack:         Arc<RwLock<JackConnection>>,
    pub clock:    Clock,
    pub pool:     PoolModel,
    pub tracks:   Vec<ArrangerTrack>,
    pub scenes:   Vec<ArrangerScene>,
    pub splits:   [u16;2],
    pub selected: ArrangerSelection,
    pub mode:     ArrangerMode,
    pub color:    ItemPalette,
    pub size:     Measure<TuiOut>,
    pub note_buf: Vec<u8>,
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    pub editor:   MidiEditor,
    pub perf:     PerfModel,
    pub compact:  bool,
}
impl Arranger {
    pub fn selected (&self) -> ArrangerSelection {
        self.selected
    }
    pub fn selected_mut (&mut self) -> &mut ArrangerSelection {
        &mut self.selected
    }
    pub fn activate (&mut self) -> Usually<()> {
        if let ArrangerSelection::Scene(s) = self.selected {
            for (t, track) in self.tracks.iter_mut().enumerate() {
                let phrase = self.scenes[s].clips[t].clone();
                if track.player.play_phrase.is_some() || phrase.is_some() {
                    track.player.enqueue_next(phrase.as_ref());
                }
            }
            if self.clock().is_stopped() {
                self.clock().play_from(Some(0))?;
            }
        } else if let ArrangerSelection::Clip(t, s) = self.selected {
            let phrase = self.scenes[s].clips[t].clone();
            self.tracks[t].player.enqueue_next(phrase.as_ref());
        };
        Ok(())
    }
    pub fn selected_phrase (&self) -> Option<Arc<RwLock<MidiClip>>> {
        self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    }
    pub fn toggle_loop (&mut self) {
        if let Some(phrase) = self.selected_phrase() {
            phrase.write().unwrap().toggle_loop()
        }
    }
    pub fn randomize_color (&mut self) {
        match self.selected {
            ArrangerSelection::Mix        => { self.color = ItemPalette::random() },
            ArrangerSelection::Track(t)   => { self.tracks[t].color = ItemPalette::random() },
            ArrangerSelection::Scene(s)   => { self.scenes[s].color = ItemPalette::random() },
            ArrangerSelection::Clip(t, s) => if let Some(phrase) = &self.scenes[s].clips[t] {
                phrase.write().unwrap().color = ItemPalette::random();
            }
        }
    }
}
from_jack!(|jack| Arranger {
    let clock = Clock::from(jack);
    let phrase = Arc::new(RwLock::new(MidiClip::new(
        "Clip", true, 4 * clock.timebase.ppq.get() as usize,
        None, Some(ItemColor::random().into())
    )));
    Self {
        clock,
        pool:      (&phrase).into(),
        editor:    (&phrase).into(),
        selected:  ArrangerSelection::Clip(0, 0),
        scenes:    vec![],
        tracks:    vec![],
        color:     TuiTheme::bg().into(),
        mode:      ArrangerMode::V(1),
        size:      Measure::new(),
        splits:    [12, 20],
        midi_buf:  vec![vec![];65536],
        note_buf:  vec![],
        perf:      PerfModel::default(),
        jack:      jack.clone(),
        compact:   false,
    }
});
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
render!(TuiOut: (self: Arranger) => self.size.of(
    Bsp::s(self.toolbar_view(),
    Bsp::n(self.status_view(),
    Bsp::n(self.selector_view(),
    Bsp::s(Align::nw(Fill::x(Fixed::y(3, self.header()))),
    Bsp::s(Align::nw(Fill::x(Fixed::y(1, self.ins()))),
    Bsp::n(Align::nw(Fill::x(Fixed::y(1, self.outs()))),
    Bsp::w(self.pool_view(), Fill::xy(lay!(
        Align::nw(Fill::xy(Tui::bg(self.color.darkest.rgb, " "))),
        Align::nw(Fill::xy(ArrangerVColSep::from(self))),
        Align::nw(Fill::xy(ArrangerVRowSep::from((self, 1)))),
        Align::nw(Fill::xy(ArrangerVCursor::from((self, 1)))),
        Align::nw(Fill::xy(":")))))))))))));
        //"todo:"))))))));
        //Bsp::s(
            //Align::nw(Fixed::y(1, Fill::x(ArrangerVIns::from(self)))),
            //Bsp::s(
                //Fixed::y(20, Align::nw(ArrangerVClips::new(self, 1))),
                //Fill::x(Fixed::y(1, ArrangerVOuts::from(self)))))))))))));
        //Bsp::s(
            //Bsp::s(
                //Bsp::s(
                    //Fill::xy(ArrangerVClips::new(self, 1)),
                    //Fill::x(ArrangerVOuts::from(self)))))

impl Arranger {
    fn toolbar_view (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(2, Align::x(TransportView::new(true, &self.clock))))
    }
    fn status_view (&self) -> impl Content<TuiOut> + use<'_> {
        ArrangerStatus::from(self)
        //let edit_clip = MidiEditClip(&self.editor);
        ////let selectors = When(false, Bsp::e(ClipSelected::play_phrase(&self.player), ClipSelected::next_phrase(&self.player)));
        //row!([>selectors,<] edit_clip, MidiEditStatus(&self.editor))
    }
    fn selector_view (&self) -> impl Content<TuiOut> + use<'_> {
        row!(
            //ClipSelected::play_phrase(&self.player),
            //ClipSelected::next_phrase(&self.player),
            MidiEditClip(&self.editor),
            MidiEditStatus(&self.editor),
        )
    }
    fn pool_view (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.size.w();
        let phrase_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        let pool_w = if self.pool.visible { phrase_w } else { 0 };
        let pool = Pull::y(1, Fill::y(Align::e(PoolView(self.pool.visible, &self.pool))));
        Fixed::x(pool_w, Align::e(Fill::y(PoolView(self.compact, &self.pool))))
    }
    fn header (&self) -> impl Content<TuiOut> + use<'_> {
        let scenes_w = SCENES_W_OFFSET + ArrangerScene::longest_name(&self.scenes) as u16;
        fn row <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
            row!(Tui::fg(color.light.rgb, "▎"), Tui::fg(color.lightest.rgb, field))
        }
        Push::x(scenes_w, Map(||ArrangerTrack::with_widths(self.tracks.as_slice()), |(_, track, x1, x2), i| {
            let (w, h) = (ArrangerTrack::MIN_WIDTH.max(x2 - x1), HEADER_H);
            let color  = track.color();
            Push::x(x1 as u16, Tui::bg(color.base.rgb, Min::xy(w as u16, h, Fixed::xy(w as u16, 5, col!(
                row(color, Self::format_name(track, w)),
                row(color, Self::format_elapsed(track, self.clock().timebase())),
                row(color, Self::format_until_next(track, &self.clock().playhead)),
            )))))
        }))
    }
    /// name and width of track
    fn format_name (track: &ArrangerTrack, _w: usize) -> impl Content<TuiOut> {
        let name = track.name().read().unwrap().clone();
        Tui::bold(true, Tui::fg(track.color.lightest.rgb, name))
    }
    /// beats elapsed
    fn format_elapsed (track: &ArrangerTrack, timebase: &Arc<Timebase>) -> impl Content<TuiOut> {
        let mut result = String::new();
        if let Some((_, Some(phrase))) = track.player.play_phrase().as_ref() {
            let length  = phrase.read().unwrap().length;
            let elapsed = track.player.pulses_since_start().unwrap();
            let elapsed = timebase.format_beats_1_short(
                (elapsed as usize % length) as f64
            );
            result = format!("+{elapsed:>}")
        }
        result
    }
    /// beats until switchover
    fn format_until_next (track: &ArrangerTrack, current: &Arc<Moment>)
        -> Option<impl Content<TuiOut>>
    {
        let timebase = &current.timebase;
        let mut result = String::new();
        if let Some((t, _)) = track.player.next_phrase().as_ref() {
            let target  = t.pulse.get();
            let current = current.pulse.get();
            if target > current {
                let remaining = target - current;
                result = format!("-{:>}", timebase.format_beats_0_short(remaining))
            }
        }
        Some(result)
    }
    fn ins (&self) -> impl Content<TuiOut> + use<'_> {
        let scenes_w = SCENES_W_OFFSET + ArrangerScene::longest_name(&self.scenes) as u16;
        fn row <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
            row!(Tui::fg(color.light.rgb, "▎"), Tui::fg(color.lightest.rgb, field))
        }
        Push::x(scenes_w, Map(||ArrangerTrack::with_widths(self.tracks.as_slice()), |(_, track, x1, x2), i| {
            let (w, h) = (ArrangerTrack::MIN_WIDTH.max(x2 - x1), HEADER_H);
            let color  = track.color();
            let input  = Self::format_input(track);
            Push::x(x1 as u16, Tui::bg(color.base.rgb, Min::xy(w as u16, h, Fixed::xy(w as u16, 5, row(color, Self::format_input(track).ok())))))
        }))
    }
    fn format_input (track: &ArrangerTrack) -> Usually<impl Content<TuiOut>> {
        Ok(format!(">{}", track.player.midi_ins().first().map(|port|port.short_name())
            .transpose()?.unwrap_or("?".into())))
    }
    fn outs (&self) -> impl Content<TuiOut> + use<'_> {
        let scenes_w = SCENES_W_OFFSET + ArrangerScene::longest_name(&self.scenes) as u16;
        fn row <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
            row!(Tui::fg(color.light.rgb, "▎"), Tui::fg(color.lightest.rgb, field))
        }
        Push::x(scenes_w, Map(||ArrangerTrack::with_widths(self.tracks.as_slice()), |(_, track, x1, x2), i| {
            let (w, h) = (ArrangerTrack::MIN_WIDTH.max(x2 - x1), HEADER_H);
            let color  = track.color();
            Push::x(x2 as u16, Tui::bg(color.base.rgb, Min::xy(w as u16, h, Fixed::xy(w as u16, 5, row(color, Self::format_output(track).ok())))))
        }))
    }
    /// output port
    fn format_output (track: &ArrangerTrack) -> Usually<impl Content<TuiOut>> {
        Ok(format!("<{}", track.player.midi_outs().first().map(|port|port.short_name())
            .transpose()?.unwrap_or("?".into())))
    }
}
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
audio!(|self: Arranger, client, scope|{
    // Start profiling cycle
    let t0 = self.perf.get_t0();
    // Update transport clock
    if Control::Quit == ClockAudio(self).process(client, scope) {
        return Control::Quit
    }
    // Update MIDI sequencers
    let tracks   = &mut self.tracks;
    let note_buf = &mut self.note_buf;
    let midi_buf = &mut self.midi_buf;
    if Control::Quit == TracksAudio(tracks, note_buf, midi_buf).process(client, scope) {
        return Control::Quit
    }
    // FIXME: one of these per playing track
    //self.now.set(0.);
    //if let ArrangerSelection::Clip(t, s) = self.selected {
        //let phrase = self.scenes.get(s).map(|scene|scene.clips.get(t));
        //if let Some(Some(Some(phrase))) = phrase {
            //if let Some(track) = self.tracks().get(t) {
                //if let Some((ref started_at, Some(ref playing))) = track.player.play_phrase {
                    //let phrase = phrase.read().unwrap();
                    //if *playing.read().unwrap() == *phrase {
                        //let pulse = self.current().pulse.get();
                        //let start = started_at.pulse.get();
                        //let now   = (pulse - start) % phrase.length as f64;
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
has_phrases!(|self: Arranger|self.pool.phrases);
has_editor!(|self: Arranger|self.editor);
handle!(TuiIn: |self: Arranger, input|ArrangerCommand::execute_with_state(self, input.event()));

/// Status bar for arranger app
#[derive(Clone)]
pub struct ArrangerStatus {
    pub(crate) width:   usize,
    pub(crate) cpu:     Option<String>,
    pub(crate) size:    String,
    pub(crate) playing: bool,
}
from!(|state:&Arranger|ArrangerStatus = {
    let samples = state.clock.chunk.load(Relaxed);
    let rate    = state.clock.timebase.sr.get();
    let buffer  = samples as f64 / rate;
    let width   = state.size.w();
    Self {
        width,
        playing: state.clock.is_rolling(),
        cpu:  state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
        size: format!("{}x{}│", width, state.size.h()),
    }
});
render!(TuiOut: (self: ArrangerStatus) => Fixed::y(2, lay!(
    Self::help(),
    Fill::xy(Align::se(Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats()))),
)));
impl ArrangerStatus {
    fn help () -> impl Content<TuiOut> {
        let single = |binding, command|row!(" ", col!(
            Tui::fg(TuiTheme::yellow(), binding),
            command
        ));
        let double = |(b1, c1), (b2, c2)|col!(
            row!("  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,),
            row!("  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,),
        );
        Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!(
            single("SPACE", "play/pause"),
            single(" Ctrl", " scroll"),
            single(" ▲▼▶◀", " cell"),
            double(("p", "put"), ("g", "get")),
            double(("q", "enqueue"), ("e", "edit")),
            single(" wsad", " note"),
            double(("a", "append"), ("s", "set"),),
            double((",.", "length"), ("<>", "triplet"),),
            double(("[]", "phrase"), ("{}", "order"),),
        ))
    }
    fn stats (&self) -> impl Content<TuiOut> + use<'_> {
        row!(&self.cpu, &self.size)
    }
}
