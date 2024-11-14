use crate::*;

pub type SequencerApp<E: Engine> = AppView<
    E,
    SequencerView<E>,
    SequencerViewCommand,
    SequencerStatusBar,
>;

#[derive(Clone, PartialEq)]
pub enum SequencerViewCommand {
    Transport(TransportCommand),
    Phrases(PhrasePoolViewCommand),
    Editor(PhraseEditorCommand),
}

/// Root view for standalone `tek_sequencer`.
pub struct SequencerView<E: Engine> {
    pub model:     SequencerModel,
    /// Displays the JACK transport.
    pub transport: TransportView<E>,
    /// Displays the phrase pool
    pub phrases:   PhrasePoolView<E>,
    /// Displays the phrase editor
    pub editor:    PhraseEditor<E>,
    /// Width of phrase pool
    pub split:     u16,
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

impl Audio for SequencerView<Tui> {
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

impl Handle<Tui> for SequencerApp<Tui> {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerViewCommand::execute_with_state(self, i)
    }
}

impl<E: Engine> Command<SequencerApp<E>> for SequencerViewCommand {
    fn execute (self, state: &mut SequencerApp<E>) -> Perhaps<Self> {
        match self {
            Self::Focus(cmd)     => delegate(cmd, Self::Focus,     state),
            Self::Phrases(cmd)   => delegate(cmd, Self::Phrases,   &mut state.phrases),
            Self::Editor(cmd)    => delegate(cmd, Self::Editor,    &mut state.editor),
            Self::Transport(cmd) => delegate(cmd, Self::Transport, &mut state.transport)
        }
    }
}

impl InputToCommand<Tui, SequencerApp<Tui>> for SequencerViewCommand {
    fn input_to_command (state: &SequencerApp<Tui>, input: &TuiInput) -> Option<Self> {
        use AppViewFocus::*;
        use FocusCommand::*;
        match input.event() {
            key!(KeyCode::Tab)           => Some(Self::Focus(Next)),
            key!(Shift-KeyCode::Tab)     => Some(Self::Focus(Prev)),
            key!(KeyCode::BackTab)       => Some(Self::Focus(Prev)),
            key!(Shift-KeyCode::BackTab) => Some(Self::Focus(Prev)),
            key!(KeyCode::Up)            => Some(Self::Focus(Up)),
            key!(KeyCode::Down)          => Some(Self::Focus(Down)),
            key!(KeyCode::Left)          => Some(Self::Focus(Left)),
            key!(KeyCode::Right)         => Some(Self::Focus(Right)),
            _ => match state.focused() {
                Content(SequencerFocus::Transport) =>
                    TransportViewCommand::input_to_command(&state.transport, input)
                        .map(Self::Transport),
                Content(SequencerFocus::PhrasePool) =>
                    PhrasePoolViewCommand::input_to_command(&state.phrases, input)
                        .map(Self::Phrases),
                Content(SequencerFocus::PhraseEditor) =>
                    PhraseEditorCommand::input_to_command(&state.editor, input)
                        .map(Self::Editor),
                _ => None,
            }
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
