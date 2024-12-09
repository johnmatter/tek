use crate::*;
use super::model_phrase_list::{PhraseListModel, PhrasesMode};
use super::model_phrase_length::PhraseLengthFocus::*;
use PhraseLengthCommand::*;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PhraseLengthCommand {
    Begin,
    Cancel,
    Set(usize),
    Next,
    Prev,
    Inc,
    Dec,
}

impl Command<PhraseListModel> for PhraseLengthCommand {
    fn execute (self, state: &mut PhraseListModel) -> Perhaps<Self> {
        match state.phrases_mode_mut().clone() {
            Some(PhrasesMode::Length(phrase, ref mut length, ref mut focus)) => match self {
                Cancel => { *state.phrases_mode_mut() = None; },
                Prev => { focus.prev() },
                Next => { focus.next() },
                Inc => match focus {
                    Bar  => { *length += 4 * PPQ },
                    Beat => { *length += PPQ },
                    Tick => { *length += 1 },
                },
                Dec => match focus {
                    Bar  => { *length = length.saturating_sub(4 * PPQ) },
                    Beat => { *length = length.saturating_sub(PPQ) },
                    Tick => { *length = length.saturating_sub(1) },
                },
                Set(length) => {
                    let mut phrase = state.phrases()[phrase].write().unwrap();
                    let old_length = phrase.length;
                    phrase.length = length;
                    std::mem::drop(phrase);
                    *state.phrases_mode_mut() = None;
                    return Ok(Some(Self::Set(old_length)))
                },
                _ => unreachable!()
            },
            _ => unreachable!()
        };
        Ok(None)
    }
}
