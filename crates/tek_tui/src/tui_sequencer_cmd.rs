use crate::*;

#[derive(Clone, PartialEq)]
pub enum SequencerViewCommand {
    Focus(FocusCommand),
    Transport(TransportViewCommand),
    Phrases(PhrasePoolViewCommand),
    Editor(PhraseEditorCommand),
}

impl Handle<Tui> for SequencerView<Tui> {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerViewCommand::execute_with_state(self, i)
    }
}

impl<E: Engine> Command<SequencerView<E>> for SequencerViewCommand {
    fn execute (self, state: &mut SequencerView<E>) -> Perhaps<Self> {
        match self {
            Self::Focus(cmd) =>
                delegate(cmd, Self::Focus,     state),
            Self::Phrases(cmd) =>
                delegate(cmd, Self::Phrases,   &mut state.phrases),
            Self::Editor(cmd) =>
                delegate(cmd, Self::Editor,    &mut state.editor),
            Self::Transport(cmd) =>
                delegate(cmd, Self::Transport, &mut state.transport)
        }
    }
}

impl InputToCommand<Tui, SequencerView<Tui>> for SequencerViewCommand {
    fn input_to_command (state: &SequencerView<Tui>, input: &TuiInput) -> Option<Self> {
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
                SequencerFocus::Transport =>  TransportViewCommand::input_to_command(
                    &state.transport, input
                ).map(Self::Transport),
                SequencerFocus::PhrasePool => PhrasePoolViewCommand::input_to_command(
                    &state.phrases, input
                ).map(Self::Phrases),
                SequencerFocus::PhraseEditor => PhraseEditorCommand::input_to_command(
                    &state.editor, input
                ).map(Self::Editor),

            }
        }
    }
}
