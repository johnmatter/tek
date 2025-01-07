use crate::*;
use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum PhraseRenameCommand {
    Begin,
    Cancel,
    Confirm,
    Set(Arc<str>),
}

impl Command<PoolModel> for PhraseRenameCommand {
    fn execute (self, state: &mut PoolModel) -> Perhaps<Self> {
        use PhraseRenameCommand::*;
        match state.phrases_mode_mut().clone() {
            Some(PoolMode::Rename(phrase, ref mut old_name)) => match self {
                Set(s) => {
                    state.phrases()[phrase].write().unwrap().name = s;
                    return Ok(Some(Self::Set(old_name.clone().into())))
                },
                Confirm => {
                    let old_name = old_name.clone();
                    *state.phrases_mode_mut() = None;
                    return Ok(Some(Self::Set(old_name)))
                },
                Cancel => {
                    state.phrases()[phrase].write().unwrap().name = old_name.clone().into();
                },
                _ => unreachable!()
            },
            _ => unreachable!()
        };
        Ok(None)
    }
}

impl InputToCommand<Event, PoolModel> for PhraseRenameCommand {
    fn input_to_command (state: &PoolModel, input: &Event) -> Option<Self> {
        use KeyCode::{Char, Backspace, Enter, Esc};
        if let Some(PoolMode::Rename(_, ref old_name)) = state.phrases_mode() {
            Some(match input {
                kpat!(Char(c)) => {
                    let mut new_name = old_name.clone().to_string();
                    new_name.push(*c);
                    Self::Set(new_name.into())
                },
                kpat!(Backspace) => {
                    let mut new_name = old_name.clone().to_string();
                    new_name.pop();
                    Self::Set(new_name.into())
                },
                kpat!(Enter) => Self::Confirm,
                kpat!(Esc) => Self::Cancel,
                _ => return None
            })
        } else {
            unreachable!()
        }
    }
}
