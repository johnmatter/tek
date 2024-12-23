use crate::*;
use ClockCommand::{Play, Pause};
use KeyCode::{Char, Delete, Tab};
/// Root view for standalone `tek_arranger`
pub struct ArrangerTui {
    jack:          Arc<RwLock<JackClient>>,
    pub clock:     ClockModel,
    pub phrases:   PhraseListModel,
    pub tracks:    Vec<ArrangerTrack>,
    pub scenes:    Vec<ArrangerScene>,
    pub splits:    [u16;2],
    pub selected:  ArrangerSelection,
    pub mode:      ArrangerMode,
    pub color:     ItemPalette,
    pub size:      Measure<Tui>,
    pub note_buf:  Vec<u8>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub editor:    PhraseEditorModel,
    pub perf:      PerfModel,
    pub show_pool: bool,
}
impl ArrangerTui {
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
            let phrase = self.scenes()[s].clips[t].clone();
            self.tracks_mut()[t].player.enqueue_next(phrase.as_ref());
        };
        Ok(())
    }
    pub fn selected_phrase (&self) -> Option<Arc<RwLock<Phrase>>> {
        self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    }
    pub fn toggle_loop (&mut self) {
        if let Some(phrase) = self.selected_phrase() {
            phrase.write().unwrap().toggle_loop()
        }
    }
    pub fn randomize_color (&mut self) {
        match self.selected {
            ArrangerSelection::Mix        => {
                self.color = ItemPalette::random()
            },
            ArrangerSelection::Track(t)   => {
                self.tracks_mut()[t].color = ItemPalette::random()
            },
            ArrangerSelection::Scene(s)   => {
                self.scenes_mut()[s].color = ItemPalette::random()
            },
            ArrangerSelection::Clip(t, s) => {
                if let Some(phrase) = &self.scenes_mut()[s].clips[t] {
                    phrase.write().unwrap().color = ItemPalette::random();
                }
            }
        }
    }
}
from_jack!(|jack| ArrangerTui {
    let clock = ClockModel::from(jack);
    let phrase = Arc::new(RwLock::new(Phrase::new(
        "New", true, 4 * clock.timebase.ppq.get() as usize,
        None, Some(ItemColor::random().into())
    )));
    Self {
        clock,
        phrases:   (&phrase).into(),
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
        show_pool: false,
        jack:      jack.clone(),
    }
});
impl ArrangerTui {
    fn render_mode (state: &Self) -> impl Render<Tui> + use<'_> {
        match state.mode {
            ArrangerMode::H => todo!("horizontal arranger"),
            ArrangerMode::V(factor) => Self::render_mode_v(state, factor),
        }
    }
}
render!(<Tui>|self: ArrangerTui|{
    let play           = Fixed::wh(5, 2, PlayPause(self.clock.is_rolling()));
    let transport      = TransportView::from((self, Some(ItemPalette::from(TuiTheme::g(96))), true));
    let with_transport = |x|col!([row!(![&play, &transport]), &x]);
    let pool_size      = if self.show_pool { self.splits[1] } else { 0 };
    let with_pool      = |x|Split::left(false, pool_size, PhraseListView(&self.phrases), x);
    let status         = ArrangerStatus::from(self);
    let with_editbar   = |x|Tui::split_n(false, 3, PhraseEditStatus(&self.editor), x);
    let with_status    = |x|Tui::split_n(false, 2, status, x);
    let with_size      = |x|lay!([&self.size, x]);
    let arranger       = ||lay!(|add|{
        let color = self.color;
        add(&Fill::wh(Tui::bg(color.darkest.rgb, ())))?;
        add(&Fill::wh(Outer(Style::default().fg(color.dark.rgb).bg(color.darkest.rgb))))?;
        add(&Self::render_mode(self))
    });
    with_size(with_status(with_editbar(with_pool(with_transport(col!([
        Fill::w(Fixed::h(20, arranger())),
        Fill::wh(&self.editor),
    ]))))))
});
audio!(|self: ArrangerTui, client, scope|{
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
        //let phrase = self.scenes().get(s).map(|scene|scene.clips.get(t));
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
has_clock!(|self: ArrangerTui|&self.clock);
has_phrases!(|self: ArrangerTui|self.phrases.phrases);
has_editor!(|self: ArrangerTui|self.editor);
handle!(<Tui>|self: ArrangerTui, input|ArrangerCommand::execute_with_state(self, input));
#[derive(Clone, Debug)] pub enum ArrangerCommand {
    Undo,
    Redo,
    Clear,
    StopAll,
    Color(ItemPalette),
    Clock(ClockCommand),
    Scene(ArrangerSceneCommand),
    Track(ArrangerTrackCommand),
    Clip(ArrangerClipCommand),
    Select(ArrangerSelection),
    Zoom(usize),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
    ShowPool(bool)
}
input_to_command!(ArrangerCommand: <Tui>|state: ArrangerTui, input|{
    use ArrangerSelection as Selected;
    use ArrangerCommand::*;
    // WSAD navigation, Q launches, E edits, PgUp/Down pool, Arrows editor
    match input.event() {
        // TODO: u: undo
        key_pat!(Char('u')) => { todo!("undo") },
        // TODO: Shift-U: redo
        key_pat!(Char('U')) => { todo!("redo") },
        // TODO: k: toggle on-screen keyboard
        key_pat!(Ctrl-Char('k')) => { todo!("keyboard") },
        // Transport: Play/pause
        key_pat!(Char(' ')) =>
            Self::Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),
        // Transport: Play from start or rewind to start
        key_pat!(Shift-Char(' ')) =>
            Self::Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),
        key_pat!(Char('e')) =>
            Self::Editor(PhraseCommand::Show(Some(state.phrases.phrase().clone()))),
        key_pat!(Char('l')) =>
            Self::Clip(ArrangerClipCommand::SetLoop(false)),
        key_pat!(Ctrl-Char('a')) =>
            Self::Scene(ArrangerSceneCommand::Add),
        key_pat!(Ctrl-Char('t')) =>
            Self::Track(ArrangerTrackCommand::Add),
        key_pat!(Char('0')) => match state.selected() {
            Selected::Mix        => StopAll,
            Selected::Track(t)   => return None,
            Selected::Scene(s)   => return None,
            Selected::Clip(t, s) => return None,
        },
        key_pat!(Char('g')) => if let Selected::Clip(t, s) = state.selected() {
            Self::Phrases(PhrasesCommand::Select(0))
        } else {
            return None
        },
        key_pat!(Char('p')) => if let Selected::Clip(t, s) = state.selected() {
            Self::Clip(ArrangerClipCommand::Select(0))
        } else {
            return None
        },
        key_pat!(Char('q')) => if let Selected::Clip(t, s) = state.selected() {
            todo!("enqueue clip")
        } else {
            return None
        },
        // Tab: Toggle visibility of phrase pool column
        key_pat!(Tab) =>
            Self::ShowPool(!state.show_pool),
        _ => {
            let t_len = state.tracks.len();
            let s_len = state.scenes.len();
            match state.selected() {
                Selected::Mix        => to_arranger_mix_command(input),
                Selected::Track(t)   => to_arranger_track_command(input, t, t_len),
                Selected::Scene(s)   => to_arranger_scene_command(input, s, s_len),
                Selected::Clip(t, s) => to_arranger_clip_command(input, t, t_len, s, s_len),
            }
        }.or_else(||if let Some(command) = PhraseCommand::input_to_command(&state.editor, input) {
            Some(Self::Editor(command))
        } else if let Some(command) = PhrasesCommand::input_to_command(&state.phrases, input) {
            Some(Self::Phrases(command))
        } else {
            None
        })?
    }
});
fn to_arranger_mix_command (input: &TuiInput) -> Option<ArrangerCommand> {
    use ArrangerCommand   as Cmd;
    use ArrangerSelection as Select;
    Some(match input.event() {
        // 0: Enqueue phrase 0 (stop all)
        key_pat!(Char('0')) => Cmd::StopAll,
        key_pat!(Char('s')) => Cmd::Select(Select::Scene(0)),
        key_pat!(Char('d')) => Cmd::Select(Select::Track(0)),
        key_pat!(Char(',')) => Cmd::Zoom(0),
        key_pat!(Char('.')) => Cmd::Zoom(0),
        key_pat!(Char('<')) => Cmd::Zoom(0),
        key_pat!(Char('>')) => Cmd::Zoom(0),
        key_pat!(Delete)    => Cmd::Clear,
        key_pat!(Char('c')) => Cmd::Color(ItemPalette::random()),
        _ => return None
    })
}
command!(|self:ArrangerCommand,state:ArrangerTui|{
    use ArrangerCommand::*;
    match self {
        Scene(cmd)  => cmd.execute(state)?.map(Scene),
        Track(cmd)  => cmd.execute(state)?.map(Track),
        Clip(cmd)   => cmd.execute(state)?.map(Clip),
        Editor(cmd) => cmd.execute(&mut state.editor)?.map(Editor),
        Clock(cmd)  => cmd.execute(state)?.map(Clock),
        Zoom(_)     => { todo!(); },
        Select(selected) => {
            *state.selected_mut() = selected;
            None
        },
        Color(palette) => {
            let old = state.color;
            state.color = palette;
            Some(Color(old))
        },
        ShowPool(show) => {
            state.show_pool = show;
            None
        },
        Phrases(cmd) => {
            let mut default = |cmd: PhrasesCommand|cmd
                .execute(&mut state.phrases)
                .map(|x|x.map(Phrases));
            match cmd {
                // autoselect: automatically load selected phrase in editor
                PhrasesCommand::Select(_) => {
                    let undo = default(cmd)?;
                    state.editor.set_phrase(Some(state.phrases.phrase()));
                    undo
                },
                // update color in all places simultaneously
                PhrasesCommand::Phrase(PhrasePoolCommand::SetColor(index, _)) => {
                    let undo = default(cmd)?;
                    state.editor.set_phrase(Some(state.phrases.phrase()));
                    undo
                },
                _ => default(cmd)?
            }
        },
        _ => { todo!() }
    }
});
command!(|self:ArrangerSceneCommand,state:ArrangerTui|match self {
    //Self::Delete(index) => { state.scene_del(index); },
    Self::SetColor(index, color) => {
        let old = state.scenes[index].color;
        state.scenes[index].color = color;
        Some(Self::SetColor(index, old))
    },
    _ => None
});
command!(|self: ArrangerTrackCommand, state: ArrangerTui|match self {
    Self::SetColor(index, color) => {
        let old = state.tracks[index].color;
        state.tracks[index].color = color;
        Some(Self::SetColor(index, old))
    },
    _ => None
});
command!(|self:ArrangerClipCommand, _state:ArrangerTui|match self {
    _ => None
});
#[derive(Clone, Debug)]
pub enum ArrangerClipCommand {
    Play,
    Get(usize, usize),
    Set(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
    SetLoop(bool),
    RandomColor,
}

/// Display mode of arranger
#[derive(Clone, PartialEq)]
pub enum ArrangerMode {
    /// Tracks are columns
    V(usize),
    /// Tracks are rows
    H,
}
render!(<Tui>|self: ArrangerMode|{});

/// Arranger display mode can be cycled
impl ArrangerMode {
    /// Cycle arranger display mode
    pub fn to_next (&mut self) {
        *self = match self {
            Self::H    => Self::V(1),
            Self::V(1) => Self::V(2),
            Self::V(2) => Self::V(2),
            Self::V(0) => Self::H,
            Self::V(_) => Self::V(0),
        }
    }
}

fn any_size <E: Engine> (_: E::Size) -> Perhaps<E::Size>{
    Ok(Some([0.into(),0.into()].into()))
}
