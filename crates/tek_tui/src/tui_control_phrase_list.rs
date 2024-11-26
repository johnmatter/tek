use crate::*;

#[derive(Clone, PartialEq, Debug)]
pub enum PhrasesCommand {
    Select(usize),
    Phrase(PhrasePoolCommand),
    Rename(PhraseRenameCommand),
    Length(PhraseLengthCommand),
    Import(FileBrowserCommand),
    Export(FileBrowserCommand),
}

impl<T: PhrasesControl> Command<T> for PhrasesCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use PhrasesCommand::*;
        Ok(match self {
            Phrase(command) => command.execute(state)?.map(Phrase),
            Rename(command) => match command {
                PhraseRenameCommand::Begin => {
                    let length = state.phrases()[state.phrase_index()].read().unwrap().length;
                    *state.phrases_mode_mut() = Some(
                        PhrasesMode::Length(state.phrase_index(), length, PhraseLengthFocus::Bar)
                    );
                    None
                },
                _ => command.execute(state)?.map(Rename)
            },
            Length(command) => match command {
                PhraseLengthCommand::Begin => {
                    let name = state.phrases()[state.phrase_index()].read().unwrap().name.clone();
                    *state.phrases_mode_mut() = Some(
                        PhrasesMode::Rename(state.phrase_index(), name)
                    );
                    None
                },
                _ => command.execute(state)?.map(Length)
            },
            Import(command) => match command {
                FileBrowserCommand::Begin => {
                    *state.phrases_mode_mut() = Some(
                        PhrasesMode::Import(state.phrase_index(), FileBrowser::new(None)?)
                    );
                    None
                },
                _ => command.execute(state)?.map(Import)
            },
            Export(command) => match command {
                FileBrowserCommand::Begin => {
                    *state.phrases_mode_mut() = Some(
                        PhrasesMode::Export(state.phrase_index(), FileBrowser::new(None)?)
                    );
                    None
                },
                _ => command.execute(state)?.map(Export)
            },
            Select(phrase) => {
                state.set_phrase_index(phrase);
                None
            },
        })
    }
}

pub trait PhrasesControl: HasPhrases {
    fn phrase_index (&self) -> usize;
    fn set_phrase_index (&self, index: usize);
    fn phrases_mode (&self) -> &Option<PhrasesMode>;
    fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode>;
    fn index_of (&self, phrase: &Phrase) -> Option<usize> {
        for i in 0..self.phrases().len() {
            if *self.phrases()[i].read().unwrap() == *phrase { return Some(i) }
        }
        return None
    }
}
macro_rules! impl_phrases_control {
    ($Struct:ident $(:: $field:ident)*) => {
        impl PhrasesControl for $Struct {
            fn phrase_index (&self) -> usize {
                self.phrases.phrase.load(Ordering::Relaxed)
            }
            fn set_phrase_index (&self, value: usize) {
                self.phrases.phrase.store(value, Ordering::Relaxed);
            }
            fn phrases_mode (&self) -> &Option<PhrasesMode> {
                &self.phrases.mode
            }
            fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode> {
                &mut self.phrases.mode
            }
        }
    }
}

impl_phrases_control!(SequencerTui);
impl_phrases_control!(ArrangerTui);

macro_rules! impl_has_phrases {
    ($Struct:ident $(:: $field:ident)*) => {
        impl HasPhrases for $Struct {
            fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
                &self$(.$field)*.phrases
            }
            fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
                &mut self$(.$field)*.phrases
            }
        }
    }
}
impl_has_phrases!(PhraseListModel);
impl_has_phrases!(SequencerTui::phrases);
impl_has_phrases!(ArrangerTui::phrases);

impl<T: PhrasesControl> InputToCommand<Tui, T> for PhrasesCommand {
    fn input_to_command (state: &T, input: &TuiInput) -> Option<Self> {
        use PhraseRenameCommand as Rename;
        use PhraseLengthCommand as Length;
        use FileBrowserCommand  as Browse;
        Some(match state.phrases_mode() {
            Some(PhrasesMode::Rename(..)) => Self::Rename(Rename::input_to_command(state, input)?),
            Some(PhrasesMode::Length(..)) => Self::Length(Length::input_to_command(state, input)?),
            Some(PhrasesMode::Import(..)) => Self::Import(Browse::input_to_command(state, input)?),
            Some(PhrasesMode::Export(..)) => Self::Export(Browse::input_to_command(state, input)?),
            _ => to_phrases_command(state, input)?
        })
    }
}

fn to_phrases_command <T: PhrasesControl> (state: &T, input: &TuiInput) -> Option<PhrasesCommand> {
    use KeyCode::{Up, Down, Delete, Char};
    use PhrasesCommand      as Cmd;
    use PhrasePoolCommand   as Pool;
    use PhraseRenameCommand as Rename;
    use PhraseLengthCommand as Length;
    use FileBrowserCommand  as Browse;
    let index = state.phrase_index();
    let count = state.phrases().len();
    Some(match input.event() {
        key!(Char('n')) => Cmd::Rename(Rename::Begin),
        key!(Char('t')) => Cmd::Length(Length::Begin),
        key!(Char('m')) => Cmd::Import(Browse::Begin),
        key!(Char('x')) => Cmd::Export(Browse::Begin),
        key!(Up)   => Cmd::Select(index.overflowing_sub(1).0.min(state.phrases().len() - 1)),
        key!(Down) => Cmd::Select(index.saturating_add(1) % state.phrases().len()),
        key!(Char('c')) => Cmd::Phrase(Pool::SetColor(index, ItemColor::random())),
        key!(Char(',')) => if index > 1 {
            state.set_phrase_index(state.phrase_index().saturating_sub(1));
            Cmd::Phrase(Pool::Swap(index - 1, index))
        } else {
            return None
        },
        key!(Char('.')) => if index < count.saturating_sub(1) {
            state.set_phrase_index(state.phrase_index() + 1);
            Cmd::Phrase(Pool::Swap(index + 1, index))
        } else {
            return None
        },
        key!(Delete) => if index > 0 {
            state.set_phrase_index(index.min(count.saturating_sub(1)));
            Cmd::Phrase(Pool::Delete(index))
        } else {
            return None
        },
        key!(Char('a')) => Cmd::Phrase(Pool::Add(
            count, Phrase::new(
                String::from("(new)"), true, 4 * PPQ, None, Some(ItemColorTriplet::random())
            )
        )),
        key!(Char('i')) => Cmd::Phrase(Pool::Add(
            index + 1, Phrase::new(
                String::from("(new)"), true, 4 * PPQ, None, Some(ItemColorTriplet::random())
            )
        )),
        key!(Char('d')) => {
            let mut phrase = state.phrases()[index].read().unwrap().duplicate();
            phrase.color = ItemColorTriplet::random_near(phrase.color, 0.25);
            Cmd::Phrase(Pool::Add(index + 1, phrase))
        },
        _ => return None
    })
}
