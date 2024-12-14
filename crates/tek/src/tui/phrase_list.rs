use super::*;
use crate::{
    tui::phrase_rename::PhraseRenameCommand as Rename,
    tui::phrase_length::PhraseLengthCommand as Length,
    tui::file_browser::FileBrowserCommand as Browse,
    api::PhrasePoolCommand as Pool,
};

#[derive(Debug)]
pub struct PhraseListModel {
    /// Collection of phrases
    pub(crate) phrases: Vec<Arc<RwLock<Phrase>>>,
    /// Selected phrase
    pub(crate) phrase:  AtomicUsize,
    /// Scroll offset
    pub scroll:         usize,
    /// Mode switch
    pub(crate) mode:    Option<PhraseListMode>,
}

/// Modes for phrase pool
#[derive(Debug, Clone)]
pub enum PhraseListMode {
    /// Renaming a pattern
    Rename(usize, String),
    /// Editing the length of a pattern
    Length(usize, usize, PhraseLengthFocus),
    /// Load phrase from disk
    Import(usize, FileBrowser),
    /// Save phrase to disk
    Export(usize, FileBrowser),
}

#[derive(Clone, PartialEq, Debug)]
pub enum PhrasesCommand {
    /// Update the contents of the phrase pool
    Phrase(Pool),
    /// Select a phrase from the phrase pool
    Select(usize),
    /// Rename a phrase
    Rename(Rename),
    /// Change the length of a phrase
    Length(Length),
    /// Import from file
    Import(Browse),
    /// Export to file
    Export(Browse),
}

impl Command<PhraseListModel> for PhrasesCommand {
    fn execute (self, state: &mut PhraseListModel) -> Perhaps<Self> {
        use PhrasesCommand::*;
        Ok(match self {
            Phrase(command) => command.execute(state)?.map(Phrase),
            Rename(command) => match command {
                PhraseRenameCommand::Begin => {
                    let length = state.phrases()[state.phrase_index()].read().unwrap().length;
                    *state.phrases_mode_mut() = Some(
                        PhraseListMode::Length(state.phrase_index(), length, PhraseLengthFocus::Bar)
                    );
                    None
                },
                _ => command.execute(state)?.map(Rename)
            },
            Length(command) => match command {
                PhraseLengthCommand::Begin => {
                    let name = state.phrases()[state.phrase_index()].read().unwrap().name.clone();
                    *state.phrases_mode_mut() = Some(
                        PhraseListMode::Rename(state.phrase_index(), name)
                    );
                    None
                },
                _ => command.execute(state)?.map(Length)
            },
            Import(command) => match command {
                FileBrowserCommand::Begin => {
                    *state.phrases_mode_mut() = Some(
                        PhraseListMode::Import(state.phrase_index(), FileBrowser::new(None)?)
                    );
                    None
                },
                _ => command.execute(state)?.map(Import)
            },
            Export(command) => match command {
                FileBrowserCommand::Begin => {
                    *state.phrases_mode_mut() = Some(
                        PhraseListMode::Export(state.phrase_index(), FileBrowser::new(None)?)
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

impl InputToCommand<Tui, PhraseListModel> for PhrasesCommand {
    fn input_to_command (state: &PhraseListModel, input: &TuiInput) -> Option<Self> {
        Some(match state.phrases_mode() {
            Some(PhraseListMode::Rename(..)) => Self::Rename(Rename::input_to_command(state, input)?),
            Some(PhraseListMode::Length(..)) => Self::Length(Length::input_to_command(state, input)?),
            Some(PhraseListMode::Import(..)) => Self::Import(Browse::input_to_command(state, input)?),
            Some(PhraseListMode::Export(..)) => Self::Export(Browse::input_to_command(state, input)?),
            _ => to_phrases_command(state, input)?
        })
    }
}

fn to_phrases_command (state: &PhraseListModel, input: &TuiInput) -> Option<PhrasesCommand> {
    use KeyCode::{Up, Down, Delete, Char};
    use PhrasesCommand as Cmd;
    let index = state.phrase_index();
    let count = state.phrases().len();
    Some(match input.event() {
        key_pat!(Char('n')) => Cmd::Rename(Rename::Begin),
        key_pat!(Char('t')) => Cmd::Length(Length::Begin),
        key_pat!(Char('m')) => Cmd::Import(Browse::Begin),
        key_pat!(Char('x')) => Cmd::Export(Browse::Begin),
        key_pat!(Char('c')) => Cmd::Phrase(Pool::SetColor(index, ItemColor::random())),
        key_pat!(Char('[')) | key_pat!(Up) => Cmd::Select(
            index.overflowing_sub(1).0.min(state.phrases().len() - 1)
        ),
        key_pat!(Char(']')) | key_pat!(Down) => Cmd::Select(
            index.saturating_add(1) % state.phrases().len()
        ),
        key_pat!(Char('<')) => if index > 1 {
            state.set_phrase_index(state.phrase_index().saturating_sub(1));
            Cmd::Phrase(Pool::Swap(index - 1, index))
        } else {
            return None
        },
        key_pat!(Char('>')) => if index < count.saturating_sub(1) {
            state.set_phrase_index(state.phrase_index() + 1);
            Cmd::Phrase(Pool::Swap(index + 1, index))
        } else {
            return None
        },
        key_pat!(Delete) => if index > 0 {
            state.set_phrase_index(index.min(count.saturating_sub(1)));
            Cmd::Phrase(Pool::Delete(index))
        } else {
            return None
        },
        key_pat!(Char('a')) | key_pat!(Shift-Char('A')) => Cmd::Phrase(Pool::Add(count, Phrase::new(
            String::from("(new)"), true, 4 * PPQ, None, Some(ItemPalette::random())
        ))),
        key_pat!(Char('i')) => Cmd::Phrase(Pool::Add(index + 1, Phrase::new(
            String::from("(new)"), true, 4 * PPQ, None, Some(ItemPalette::random())
        ))),
        key_pat!(Char('d')) | key_pat!(Shift-Char('D')) => {
            let mut phrase = state.phrases()[index].read().unwrap().duplicate();
            phrase.color = ItemPalette::random_near(phrase.color, 0.25);
            Cmd::Phrase(Pool::Add(index + 1, phrase))
        },
        _ => return None
    })
}

impl Default for PhraseListModel {
    fn default () -> Self {
        Self {
            phrases: vec![RwLock::new(Phrase::default()).into()],
            phrase:  0.into(),
            scroll:  0,
            mode:    None,
        }
    }
}

impl From<&Arc<RwLock<Phrase>>> for PhraseListModel {
    fn from (phrase: &Arc<RwLock<Phrase>>) -> Self {
        let mut model = Self::default();
        model.phrases.push(phrase.clone());
        model.phrase.store(1, Ordering::Relaxed);
        model
    }
}

impl HasPhrases for PhraseListModel {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl HasPhrase for PhraseListModel {
    fn phrase (&self) -> &Arc<RwLock<Phrase>> {
        &self.phrases[self.phrase_index()]
    }
}

impl PhraseListModel {
    pub(crate) fn phrase_index (&self) -> usize {
        self.phrase.load(Ordering::Relaxed)
    }
    pub(crate) fn set_phrase_index (&self, value: usize) {
        self.phrase.store(value, Ordering::Relaxed);
    }
    pub(crate) fn phrases_mode (&self) -> &Option<PhraseListMode> {
        &self.mode
    }
    pub(crate) fn phrases_mode_mut (&mut self) -> &mut Option<PhraseListMode> {
        &mut self.mode
    }
}

pub trait HasPhraseList: HasPhrases {
    fn phrases_focused (&self) -> bool;
    fn phrases_entered (&self) -> bool;
    fn phrases_mode (&self) -> &Option<PhraseListMode>;
    fn phrase_index (&self) -> usize;
}

pub struct PhraseListView<'a> {
    pub(crate) title:   &'static str,
    pub(crate) focused: bool,
    pub(crate) entered: bool,
    pub(crate) phrases: &'a Vec<Arc<RwLock<Phrase>>>,
    pub(crate) index:   usize,
    pub(crate) mode:    &'a Option<PhraseListMode>
}

impl<'a, T: HasPhraseList> From<&'a T> for PhraseListView<'a> {
    fn from (state: &'a T) -> Self {
        Self {
            title:     "Pool:",
            focused:   state.phrases_focused(),
            entered:   state.phrases_entered(),
            phrases:   state.phrases(),
            index:     state.phrase_index(),
            mode:      state.phrases_mode(),
        }
    }
}

// TODO: Display phrases always in order of appearance
render!(|self: PhraseListView<'a>|{
    let Self { title, focused, entered, phrases, index, mode } = self;
    let bg           = TuiTheme::g(32);
    let title_color  = TuiTheme::ti1();
    let upper_left   = format!("{title}");
    let upper_right  = format!("({})", phrases.len());
    Tui::bg(bg, lay!(move|add|{
        //add(&Lozenge(Style::default().bg(border_bg).fg(border_color)))?;
        add(&Tui::inset_xy(0, 1, Tui::fill_xy(col!(move|add|match mode {
            Some(PhraseListMode::Import(_, ref file_picker)) => add(file_picker),
            Some(PhraseListMode::Export(_, ref file_picker)) => add(file_picker),
            _ => Ok(for (i, phrase) in phrases.iter().enumerate() {
                add(&lay!(|add|{
                    let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                    let mut length = PhraseLength::new(length, None);
                    if let Some(PhraseListMode::Length(phrase, new_length, focus)) = mode {
                        if *focused && i == *phrase {
                            length.pulses = *new_length;
                            length.focus  = Some(*focus);
                        }
                    }
                    add(&Tui::bg(color.base.rgb, Tui::fill_x(col!([
                        Tui::fill_x(lay!(|add|{
                            add(&Tui::fill_x(Tui::at_w(format!(" {i}"))))?;
                            add(&Tui::fill_x(Tui::at_e(Tui::pull_x(1, length.clone()))))
                        })),
                        Tui::bold(true, {
                            let mut row2 = format!(" {name}");
                            if let Some(PhraseListMode::Rename(phrase, _)) = mode {
                                if *focused && i == *phrase {
                                    row2 = format!("{row2}▄"); 
                                }
                            };
                            row2
                        }),
                    ]))))?;
                    if *entered && i == *index {
                        add(&CORNERS)?;
                    }
                    Ok(())
                }))?;
            })
        }))))?;
        add(&Tui::fill_xy(Tui::at_nw(Tui::push_x(1, Tui::fg(title_color, upper_left.to_string())))))?;
        add(&Tui::fill_xy(Tui::at_ne(Tui::pull_x(1, Tui::fg(title_color, upper_right.to_string())))))
    }))
});
