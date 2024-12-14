use crate::*;

#[derive(Clone, Debug, PartialEq)]
pub enum PhraseRenameCommand {
    Begin,
    Cancel,
    Confirm,
    Set(String),
}

impl Command<PhraseListModel> for PhraseRenameCommand {
    fn execute (self, state: &mut PhraseListModel) -> Perhaps<Self> {
        use PhraseRenameCommand::*;
        match state.phrases_mode_mut().clone() {
            Some(PhraseListMode::Rename(phrase, ref mut old_name)) => match self {
                Set(s) => {
                    state.phrases()[phrase].write().unwrap().name = s.into();
                    return Ok(Some(Self::Set(old_name.clone())))
                },
                Confirm => {
                    let old_name = old_name.clone();
                    *state.phrases_mode_mut() = None;
                    return Ok(Some(Self::Set(old_name)))
                },
                Cancel => {
                    state.phrases()[phrase].write().unwrap().name = old_name.clone();
                },
                _ => unreachable!()
            },
            _ => unreachable!()
        };
        Ok(None)
    }
}

impl InputToCommand<Tui, PhraseListModel> for PhraseRenameCommand {
    fn input_to_command (state: &PhraseListModel, from: &TuiInput) -> Option<Self> {
        use KeyCode::{Char, Backspace, Enter, Esc};
        if let Some(PhraseListMode::Rename(_, ref old_name)) = state.phrases_mode() {
            Some(match from.event() {
                key_pat!(Char(c)) => {
                    let mut new_name = old_name.clone();
                    new_name.push(*c);
                    Self::Set(new_name)
                },
                key_pat!(Backspace) => {
                    let mut new_name = old_name.clone();
                    new_name.pop();
                    Self::Set(new_name)
                },
                key_pat!(Enter) => Self::Confirm,
                key_pat!(Esc) => Self::Cancel,
                _ => return None
            })
        } else {
            unreachable!()
        }
    }
}

