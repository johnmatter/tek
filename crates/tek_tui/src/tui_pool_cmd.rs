use crate::*;

impl Handle<Tui> for PhrasePoolView<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        PhrasePoolViewCommand::execute_with_state(self, from)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum PhrasePoolViewCommand {
    Select(usize),
    Edit(PhrasePoolCommand),
    Rename(PhraseRenameCommand),
    Length(PhraseLengthCommand),
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhraseRenameCommand {
    Begin,
    Set(String),
    Confirm,
    Cancel,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PhraseLengthCommand {
    Begin,
    Next,
    Prev,
    Inc,
    Dec,
    Set(usize),
    Cancel,
}

impl InputToCommand<Tui, PhrasePoolView<Tui>> for PhrasePoolViewCommand {
    fn input_to_command (state: &PhrasePoolView<Tui>, input: &TuiInput) -> Option<Self> {
        use PhrasePoolViewCommand as Cmd;
        use PhrasePoolCommand     as Edit;
        use PhraseRenameCommand   as Rename;
        use PhraseLengthCommand   as Length;
        match input.event() {
            key!(KeyCode::Up)        => Some(Cmd::Select(0)),
            key!(KeyCode::Down)      => Some(Cmd::Select(0)),
            key!(KeyCode::Char(',')) => Some(Cmd::Edit(Edit::Swap(0, 0))),
            key!(KeyCode::Char('.')) => Some(Cmd::Edit(Edit::Swap(0, 0))),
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
    fn execute (self, view: &mut PhrasePoolView<E>) -> Perhaps<Self> {
        use PhraseRenameCommand as Rename;
        use PhraseLengthCommand as Length;
        match self {
            Self::Select(phrase) => {
                view.phrase = phrase
            },
            Self::Edit(command) => {
                return Ok(command.execute(&mut view)?.map(Self::Edit))
            }
            Self::Rename(command) => match command {
                Rename::Begin => {
                    view.mode = Some(PhrasePoolMode::Rename(
                        view.phrase,
                        view.phrases[view.phrase].read().unwrap().name.clone()
                    ))
                },
                _ => {
                    return Ok(command.execute(view)?.map(Self::Rename))
                }
            },
            Self::Length(command) => match command {
                Length::Begin => {
                    view.mode = Some(PhrasePoolMode::Length(
                        view.phrase,
                        view.phrases[view.phrase].read().unwrap().length,
                        PhraseLengthFocus::Bar
                    ))
                },
                _ => {
                    return Ok(command.execute(view)?.map(Self::Length))
                }
            },
        }
        Ok(None)
    }
}

impl InputToCommand<Tui, PhrasePoolView<Tui>> for PhraseLengthCommand {
    fn input_to_command (view: &PhrasePoolView<Tui>, from: &TuiInput) -> Option<Self> {
        if let Some(PhrasePoolMode::Length(_, length, _)) = view.mode {
            Some(match from.event() {
                key!(KeyCode::Up)    => Self::Inc,
                key!(KeyCode::Down)  => Self::Dec,
                key!(KeyCode::Right) => Self::Next,
                key!(KeyCode::Left)  => Self::Prev,
                key!(KeyCode::Enter) => Self::Set(length),
                key!(KeyCode::Esc)   => Self::Cancel,
                _ => return None
            })
        } else {
            unreachable!()
        }
    }
}

impl<E: Engine> Command<PhrasePoolView<E>> for PhraseLengthCommand {
    fn execute (self, view: &mut PhrasePoolView<E>) -> Perhaps<Self> {
        use PhraseLengthFocus::*;
        use PhraseLengthCommand::*;
        if let Some(PhrasePoolMode::Length(phrase, ref mut length, ref mut focus)) = view.mode {
            match self {
                Self::Cancel => {
                    view.mode = None;
                },
                Self::Prev => {
                    focus.prev()
                },
                Self::Next => {
                    focus.next()
                },
                Self::Inc => match focus {
                    Bar  => { *length += 4 * PPQ },
                    Beat => { *length += PPQ },
                    Tick => { *length += 1 },
                },
                Self::Dec => match focus {
                    Bar  => { *length = length.saturating_sub(4 * PPQ) },
                    Beat => { *length = length.saturating_sub(PPQ) },
                    Tick => { *length = length.saturating_sub(1) },
                },
                Self::Set(length) => {
                    let mut phrase = view.phrases[phrase].write().unwrap();
                    let old_length = phrase.length;
                    phrase.length = length;
                    view.mode = None;
                    return Ok(Some(Self::Set(old_length)))
                },
                _ => unreachable!()
            }
            Ok(None)
        } else if self == Begin {
            view.mode = Some(PhrasePoolMode::Length(
                view.phrase,
                view.phrases[view.phrase].read().unwrap().length,
                PhraseLengthFocus::Bar
            ));
            Ok(None)
        } else {
            unreachable!()
        }
    }
}

impl InputToCommand<Tui, PhrasePoolView<Tui>> for PhraseRenameCommand {
    fn input_to_command (view: &PhrasePoolView<Tui>, from: &TuiInput) -> Option<Self> {
        if let Some(PhrasePoolMode::Rename(_, ref old_name)) = view.mode {
            Some(match from.event() {
                key!(KeyCode::Char(c))   => {
                    let mut new_name = old_name.clone();
                    new_name.push(*c);
                    Self::Set(new_name)
                },
                key!(KeyCode::Backspace) => {
                    let mut new_name = old_name.clone();
                    new_name.pop();
                    Self::Set(new_name)
                },
                key!(KeyCode::Enter)     => Self::Confirm,
                key!(KeyCode::Esc)       => Self::Cancel,
                _ => return None
            })
        } else {
            unreachable!()
        }
    }
}

impl<E: Engine> Command<PhrasePoolView<E>> for PhraseRenameCommand {
    fn execute (self, view: &mut PhrasePoolView<E>) -> Perhaps<Self> {
        use PhraseRenameCommand::*;
        if let Some(PhrasePoolMode::Rename(phrase, ref mut old_name)) = view.mode {
            match self {
                Set(s) => {
                    view.phrases[phrase].write().unwrap().name = s.into();
                    return Ok(Some(Self::Set(old_name.clone())))
                },
                Confirm => {
                    let old_name = old_name.clone();
                    view.mode = None;
                    return Ok(Some(Self::Set(old_name)))
                },
                Cancel => {
                    let mut phrase = view.phrases[phrase].write().unwrap();
                    phrase.name = old_name.clone();
                },
                _ => unreachable!()
            };
            Ok(None)
        } else if self == Begin {
            view.mode = Some(PhrasePoolMode::Rename(
                view.phrase,
                view.phrases[view.phrase].read().unwrap().name.clone()
            ));
            Ok(None)
        } else {
            unreachable!()
        }
    }
}
