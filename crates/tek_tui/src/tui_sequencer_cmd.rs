use crate::*;

impl Handle<Tui> for SequencerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerCommand::execute_with_state(self, i)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SequencerCommand {
    Focus(FocusCommand),
    Undo,
    Redo,
    Clear,
    Clock(ClockCommand),
    Playhead(PlayheadCommand),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
}

impl InputToCommand<Tui, SequencerTui> for SequencerCommand {
    fn input_to_command (state: &SequencerTui, input: &TuiInput) -> Option<Self> {
        use FocusCommand::*;
        use SequencerCommand::*;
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
                SequencerFocus::Transport =>
                    TransportCommand::input_to_command(&state, input).map(Transport),
                SequencerFocus::Phrases =>
                    PhrasesCommand::input_to_command(&state.phrases, input).map(Phrases),
                SequencerFocus::PhraseEditor =>
                    PhraseCommand::input_to_command(&state.editor, input).map(Editor),
                _ => return None,
            }))
        }
    }
}

impl Command<SequencerTui> for SequencerCommand {
    fn execute (self, state: &mut SequencerTui) -> Perhaps<Self> {
        use SequencerCommand::*;
        match self {
            Focus(cmd)     => delegate(cmd, Focus, state),
            Phrases(cmd)   => delegate(cmd, Phrases,  &mut state.phrases),
            Editor(cmd)    => delegate(cmd, Editor,   &mut state.editor),
            Clock(cmd)     => delegate(cmd, Clock,    &mut state.transport),
            Playhead(cmd)  => delegate(cmd, Playhead, &mut state.transport)
        }
    }
}

impl TransportControl for SequencerTui {
    fn bpm (&self) -> &BeatsPerMinute {
        self.app.bpm()
    }
    fn quant (&self) -> &Quantize {
        self.app.quant()
    }
    fn sync (&self) -> &LaunchSync {
        self.app.sync()
    }
}
