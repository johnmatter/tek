use crate::*;

#[derive(Clone, PartialEq)]
pub enum PhrasePoolViewCommand {
    Edit(PhrasePoolCommand),
    Rename(PhraseRenameCommand),
    Length(PhraseLengthCommand),
}

impl Handle<Tui> for PhrasePoolView<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        PhrasePoolViewCommand::execute_with_state(self, from)
    }
}

impl InputToCommand<Tui, PhrasePoolView<Tui>> for PhrasePoolViewCommand {
    fn input_to_command (state: &PhrasePoolView<Tui>, input: &TuiInput) -> Option<Self> {
        use PhrasePoolViewCommand as Cmd;
        use PhrasePoolCommand     as Edit;
        use PhraseRenameCommand   as Rename;
        use PhraseLengthCommand   as Length;
        match input.event() {
            key!(KeyCode::Up)        => Some(Cmd::Edit(Edit::Select(0))),
            key!(KeyCode::Down)      => Some(Cmd::Edit(Edit::Select(0))),
            key!(KeyCode::Char(',')) => Some(Cmd::Edit(Edit::Swap(0))),
            key!(KeyCode::Char('.')) => Some(Cmd::Edit(Edit::Swap(0))),
            key!(KeyCode::Delete)    => Some(Cmd::Edit(Edit::Delete(0))),
            key!(KeyCode::Char('a')) => Some(Cmd::Edit(Edit::Add(0))),
            key!(KeyCode::Char('i')) => Some(Cmd::Edit(Edit::Add(0))),
            key!(KeyCode::Char('d')) => Some(Cmd::Edit(Edit::Duplicate(0))),
            key!(KeyCode::Char('c')) => Some(Cmd::Edit(Edit::RandomColor(0))),
            key!(KeyCode::Char('n')) => Some(Cmd::Rename(Rename::Begin)),
            key!(KeyCode::Char('t')) => Some(Cmd::Length(Length::Begin)),
            _ => match state.mode {
                Some(PhrasePoolMode::Rename(..)) => {
                    Rename::input_to_command(state, input).map(Cmd::Rename)
                },
                Some(PhrasePoolMode::Length(..)) => {
                    Length::input_to_command(state, input).map(Cmd::Length)
                },
                _ => None
            }
        }
    }
}

impl<E: Engine> Command<PhrasePoolView<E>> for PhrasePoolViewCommand {
    fn execute (self, state: &mut PhrasePoolView<E>) -> Perhaps<Self> {
        use PhrasePoolViewCommand::*;
        use PhraseRenameCommand as Rename;
        use PhraseLengthCommand as Length;
        match self {
            Rename(Rename::Begin) => { state.begin_rename() },
            Length(Length::Begin) => { state.begin_length() },
            Prev        => { state.select_prev() },
            Next        => { state.select_next() },
            Delete      => { state.delete_selected() },
            Append      => { state.append_new(None, None) },
            Insert      => { state.insert_new(None, None) },
            Duplicate   => { state.insert_dup() },
            RandomColor => { state.randomize_color() },
            MoveUp      => { state.move_up() },
            MoveDown    => { state.move_down() },
            _           => unreachable!(),
        }
        Ok(None)
    }
}
