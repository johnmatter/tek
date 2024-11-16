use crate::*;

pub type SequencerCommand = AppViewCommand<SequencerViewCommand>;

#[derive(Clone, Debug, PartialEq)]
pub enum SequencerViewCommand {
    Transport(TransportCommand),
    Phrases(PhrasePoolViewCommand),
    Editor(PhraseEditorCommand),
}

impl InputToCommand<Tui, SequencerApp<Tui>> for SequencerCommand {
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
                    TransportCommand::input_to_command(&state, input)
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

impl Command<SequencerApp<Tui>> for SequencerCommand {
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

impl TransportControl for SequencerApp<Tui> {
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
