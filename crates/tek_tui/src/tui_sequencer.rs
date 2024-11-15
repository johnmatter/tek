use crate::*;

impl TryFrom<&Arc<RwLock<JackClient>>> for SequencerApp<Tui> {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        let clock = Arc::new(Clock::from(Instant::default()));
        Ok(Self::new(SequencerModel {
            phrases:   vec![],
            player:    MIDIPlayer::new(jack, &clock, "preview")?,
            transport: TransportModel {
                metronome: false,
                transport: jack.read().unwrap().transport(),
                jack:      jack.clone(),
                clock:     clock.clone()
            },
        }.into(), None, None))
    }
}

pub type SequencerApp<E: Engine> = AppView<
    E,
    SequencerView<E>,
    SequencerViewCommand,
    SequencerStatusBar,
>;

impl Handle<Tui> for SequencerApp<Tui> {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerAppCommand::execute_with_state(self, i)
    }
}

pub type SequencerAppCommand = AppViewCommand<SequencerViewCommand>;

#[derive(Clone, Debug, PartialEq)]
pub enum SequencerViewCommand {
    Transport(TransportCommand),
    Phrases(PhrasePoolViewCommand),
    Editor(PhraseEditorCommand),
}

impl InputToCommand<Tui, SequencerApp<Tui>> for SequencerAppCommand {
    fn input_to_command (state: &SequencerApp<Tui>, input: &TuiInput) -> Option<Self> {
        use AppViewFocus::*;
        use FocusCommand::*;
        use SequencerViewCommand::*;
        match input.event() {
            key!(KeyCode::Tab)           => Some(Self::Focus(Next)),
            key!(Shift-KeyCode::Tab)     => Some(Self::Focus(Prev)),
            key!(KeyCode::BackTab)       => Some(Self::Focus(Prev)),
            key!(Shift-KeyCode::BackTab) => Some(Self::Focus(Prev)),
            key!(KeyCode::Up)            => Some(Self::Focus(Up)),
            key!(KeyCode::Down)          => Some(Self::Focus(Down)),
            key!(KeyCode::Left)          => Some(Self::Focus(Left)),
            key!(KeyCode::Right)         => Some(Self::Focus(Right)),
            _ => Some(Self::App(match state.focused() {
                Content(SequencerFocus::Transport) =>
                    TransportCommand::input_to_command(&state.transport, input)
                        .map(Transport),
                Content(SequencerFocus::PhrasePool) =>
                    PhrasePoolViewCommand::input_to_command(&state.phrases, input)
                        .map(Phrases),
                Content(SequencerFocus::PhraseEditor) =>
                    PhraseEditorCommand::input_to_command(&state.editor, input)
                        .map(Editor),
                _ => return None,
            }))
        }
    }
}


/// Root view for standalone `tek_sequencer`.
pub struct SequencerView<E: Engine> {
    jack:         Arc<RwLock<JackClient>>,
    playing:      RwLock<Option<TransportState>>,
    started:      RwLock<Option<(usize, usize)>>,
    current:      Instant,
    quant:        Quantize,
    sync:         LaunchSync,
    clock:        Arc<Clock>,
    transport:    jack::Transport,
    metronome:    bool,
    phrases:      Vec<Arc<RwLock<Phrase>>>,
    view_phrase:  usize,
    editor:       PhraseEditor<E>,
    split:        u16,
    /// Start time and phrase being played
    play_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    next_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    monitoring:   bool,
    /// Write input to sequence.
    recording:    bool,
    /// Overdub input to sequence.
    overdub:      bool,
    /// Send all notes off
    reset:        bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    midi_inputs:  Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    midi_outputs: Vec<Port<MidiOut>>,
    /// MIDI output buffer
    midi_note:    Vec<u8>,
    /// MIDI output buffer
    midi_chunk:   Vec<Vec<Vec<u8>>>,
    /// Notes currently held at input
    notes_in:     Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    notes_out:    Arc<RwLock<[bool; 128]>>,
}

/// Sections in the sequencer app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SequencerFocus {
    /// The transport (toolbar) is focused
    Transport,
    /// The phrase list (pool) is focused
    PhrasePool,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

/// Status bar for sequencer app
#[derive(Copy, Clone)]
pub enum SequencerStatusBar {
    Transport,
    PhrasePool,
    PhraseEditor,
}

impl<E: Engine> From<SequencerModel> for SequencerView<E> {
    fn from (model: SequencerModel) -> Self {
        Self {
            split:     20,
            transport: TransportView::from(&model.transport()),
            phrases:   PhrasePoolView::from(&model.phrases()),
            editor:    PhraseEditor::new(),
            model,
        }
    }
}

impl Content for SequencerView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        col!(
            self.transport,
            Split::right(20,
                widget(&self.phrases),
                widget(&self.editor)
            ).min_y(20)
        )
    }
}

impl<E: Engine> Audio for SequencerView<E> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        self.model.process(client, scope)
    }
}

impl StatusBar for SequencerStatusBar {
    type State = ();
    fn hotkey_fg () -> Color {
        TuiTheme::hotkey_fg()
    }
    fn update (&mut self, state: &()) {
        todo!()
    }
}

impl Content for SequencerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        todo!();
        ""
    }
}

impl Command<SequencerApp<Tui>> for SequencerAppCommand {
    fn execute (self, state: &mut SequencerApp<Tui>) -> Perhaps<Self> {
        use AppViewCommand::*;
        match self {
            Focus(cmd)     => delegate(cmd, Focus, state),
            App(cmd)       => delegate(cmd, App,   state),
        }
    }
}

impl Command<SequencerApp<Tui>> for SequencerViewCommand {
    fn execute (self, state: &mut SequencerApp<Tui>) -> Perhaps<Self> {
        use SequencerViewCommand::*;
        match self {
            Phrases(cmd)   => delegate(cmd, Phrases,   &mut state.phrases),
            Editor(cmd)    => delegate(cmd, Editor,    &mut state.editor),
            Transport(cmd) => delegate(cmd, Transport, &mut state.transport)
        }
    }
}

impl FocusGrid for SequencerApp<Tui> {
    type Item = AppViewFocus<SequencerFocus>;
    fn cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_enter (&mut self) {
        let focused = self.focused();
        if !self.entered {
            self.entered = true;
            // TODO
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            // TODO
        }
    }
    fn entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
    fn layout (&self) -> &[&[Self::Item]] {
        use AppViewFocus::*;
        use SequencerFocus::*;
        &[
            &[Menu,                Menu                 ],
            &[Content(Transport),  Content(Transport)   ],
            &[Content(PhrasePool), Content(PhraseEditor)],
        ]
    }
    fn update_focus (&mut self) {
        // TODO
    }
}

impl HasJack for SequencerView {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        self.transport.jack()
    }
}

impl HasPhrases for SequencerView {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl HasPlayer for SequencerView {
    fn player (&self) -> &MIDIPlayer {
        &self.player
    }
    fn player_mut (&mut self) -> &mut MIDIPlayer {
        &mut self.player
    }
}
