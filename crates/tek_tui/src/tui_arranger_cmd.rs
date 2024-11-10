use crate::*;

#[derive(Clone)]
pub enum ArrangerViewCommand {
    Focus(FocusCommand),
    Arrangement(ArrangementEditorCommand),
    Transport(TransportViewCommand),
    Phrases(PhrasePoolViewCommand),
    Editor(PhraseEditorCommand),
    EditPhrase(Option<Arc<RwLock<Phrase>>>),
}

/// Handle top-level events in standalone arranger.
impl Handle<Tui> for ArrangerView<Tui> {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        ArrangerViewCommand::execute_with_state(self, i)
    }
}

impl InputToCommand<Tui, ArrangerView<Tui>> for ArrangerViewCommand {
    fn input_to_command (view: &ArrangerView<Tui>, input: &TuiInput) -> Option<Self> {
        use FocusCommand::*;
        use ArrangerViewCommand::*;
        Some(match input.event() {
            key!(KeyCode::Tab)           => Focus(Next),
            key!(Shift-KeyCode::Tab)     => Focus(Prev),
            key!(KeyCode::BackTab)       => Focus(Prev),
            key!(Shift-KeyCode::BackTab) => Focus(Prev),
            key!(KeyCode::Up)            => Focus(Up),
            key!(KeyCode::Down)          => Focus(Down),
            key!(KeyCode::Left)          => Focus(Left),
            key!(KeyCode::Right)         => Focus(Right),
            key!(KeyCode::Enter)         => Focus(Enter),
            key!(KeyCode::Esc)           => Focus(Exit),
            key!(KeyCode::Char(' '))     => {
                Transport(TransportViewCommand::Transport(TransportCommand::Play(None)))
            },
            _ => match view.focused() {
                ArrangerViewFocus::Transport => Transport(
                    TransportViewCommand::input_to_command(&view.sequencer.transport, input)?
                ),
                ArrangerViewFocus::PhraseEditor => Editor(
                    PhraseEditorCommand::input_to_command(&view.sequencer.editor, input)?
                ),
                ArrangerViewFocus::PhrasePool => match input.event() {
                    key!(KeyCode::Char('e')) => EditPhrase(
                        Some(view.sequencer.phrases.phrase().clone())
                    ),
                    _ => Phrases(
                        PhrasePoolViewCommand::input_to_command(&view.sequencer.phrases, input)?
                    )
                },
                ArrangerViewFocus::Arrangement => match input.event() {
                    key!(KeyCode::Char('e')) => EditPhrase(
                        view.arrangement.phrase()
                    ),
                    _ => Arrangement(
                        ArrangementEditorCommand::input_to_command(&view.arrangement, &input)?
                    )
                }
            }
        })
    }
}

impl<E: Engine> Command<ArrangerView<E>> for ArrangerViewCommand {
    fn execute (self, view: &mut ArrangerView<E>) -> Perhaps<Self> {
        let undo = match self {
            Self::Focus(cmd) =>
                delegate(cmd, Self::Focus,       view),
            Self::Phrases(cmd) =>
                delegate(cmd, Self::Phrases,     &mut view.sequencer.phrases),
            Self::Editor(cmd) =>
                delegate(cmd, Self::Editor,      &mut view.sequencer.editor),
            Self::Transport(cmd) =>
                delegate(cmd, Self::Transport,   &mut view.sequencer.transport),
            Self::Arrangement(cmd) =>
                delegate(cmd, Self::Arrangement, &mut view.arrangement),
            Self::EditPhrase(phrase) => {
                view.sequencer.editor.phrase = phrase.clone();
                view.focus(ArrangerViewFocus::PhraseEditor);
                view.focus_enter();
                Ok(None)
            }
        }?;
        view.show_phrase();
        view.update_status();
        return Ok(undo);
    }
}
