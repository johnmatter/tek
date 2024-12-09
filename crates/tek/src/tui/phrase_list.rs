use super::*;
use crate::{
    *,
    api::PhrasePoolCommand as Pool,
    tui::{
        phrase_rename::PhraseRenameCommand as Rename,
        phrase_length::PhraseLengthCommand as Length,
        file_browser::FileBrowserCommand as Browse,
    }
};

#[derive(Debug)]
pub struct PhraseListModel {
    /// Collection of phrases
    pub(crate) phrases: Vec<Arc<RwLock<Phrase>>>,
    /// Selected phrase
    pub(crate) phrase:  AtomicUsize,
    /// Scroll offset
    pub(crate) scroll:  usize,
    /// Mode switch
    pub(crate) mode:    Option<PhrasesMode>,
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

impl PhraseListModel {
    pub(crate) fn phrase_index (&self) -> usize {
        self.phrase.load(Ordering::Relaxed)
    }
    pub(crate) fn set_phrase_index (&self, value: usize) {
        self.phrase.store(value, Ordering::Relaxed);
    }
    pub(crate) fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.mode
    }
    pub(crate) fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode> {
        &mut self.mode
    }
}

/// Modes for phrase pool
#[derive(Debug, Clone)]
pub enum PhrasesMode {
    /// Renaming a pattern
    Rename(usize, String),
    /// Editing the length of a pattern
    Length(usize, usize, PhraseLengthFocus),
    /// Load phrase from disk
    Import(usize, FileBrowser),
    /// Save phrase to disk
    Export(usize, FileBrowser),
}

pub trait HasPhraseList: HasPhrases {
    fn phrases_focused (&self) -> bool;
    fn phrases_entered (&self) -> bool;
    fn phrases_mode (&self) -> &Option<PhrasesMode>;
    fn phrase_index (&self) -> usize;
}

impl HasPhraseList for SequencerTui {
    fn phrases_focused (&self) -> bool {
        self.focused() == SequencerFocus::PhraseList
    }
    fn phrases_entered (&self) -> bool {
        self.entered() && self.phrases_focused()
    }
    fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.phrases.mode
    }
    fn phrase_index (&self) -> usize {
        self.phrases.phrase.load(Ordering::Relaxed)
    }
}

impl HasPhraseList for ArrangerTui {
    fn phrases_focused (&self) -> bool {
        self.focused() == ArrangerFocus::Phrases
    }
    fn phrases_entered (&self) -> bool {
        self.entered() && self.phrases_focused()
    }
    fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.phrases.mode
    }
    fn phrase_index (&self) -> usize {
        self.phrases.phrase.load(Ordering::Relaxed)
    }
}

pub struct PhraseListView<'a> {
    pub(crate) title:   &'static str,
    pub(crate) focused: bool,
    pub(crate) entered: bool,
    pub(crate) phrases: &'a Vec<Arc<RwLock<Phrase>>>,
    pub(crate) index:   usize,
    pub(crate) mode:    &'a Option<PhrasesMode>
}

impl<'a, T: HasPhraseList> From<&'a T> for PhraseListView<'a> {
    fn from (state: &'a T) -> Self {
        Self {
            title:     "Phrases",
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
    let border_color = if *focused {Color::Rgb(100, 110, 40)} else {Color::Rgb(70, 80, 50)};
    let title_color  = if *focused {Color::Rgb(150, 160, 90)} else {Color::Rgb(120, 130, 100)};
    let upper_left   = format!("[{}] {title}", if *entered {"■"} else {" "});
    let upper_right  = format!("({})", phrases.len());
    lay!([
        Lozenge(Style::default().bg(Color::Rgb(40, 50, 30)).fg(border_color))
            .wrap(Tui::bg(Color::Rgb(28, 35, 25), Tui::fill_xy(col!(move|add|match mode {
                Some(PhrasesMode::Import(_, ref browser)) => {
                    add(browser)
                },
                Some(PhrasesMode::Export(_, ref browser)) => {
                    add(browser)
                },
                _ => {
                    for (i, phrase) in phrases.iter().enumerate() {
                        add(&lay!(|add|{
                            let Phrase { ref name, color, length, .. } = *phrase.read().unwrap();
                            let mut length = PhraseLength::new(length, None);
                            if let Some(PhrasesMode::Length(phrase, new_length, focus)) = mode {
                                if *focused && i == *phrase {
                                    length.pulses = *new_length;
                                    length.focus  = Some(*focus);
                                }
                            }
                            let length = Tui::fill_x(Tui::at_e(length));
                            let row1   = Tui::fill_x(lay!([Tui::fill_x(Tui::at_w(format!(" {i}"))), length]));
                            let mut row2 = format!(" {name}");
                            if let Some(PhrasesMode::Rename(phrase, _)) = mode {
                                if *focused && i == *phrase {
                                    row2 = format!("{row2}▄"); 
                                }
                            };
                            let row2 = Tui::bold(true, row2);
                            add(&Tui::bg(color.base.rgb, Tui::fill_x(col!([row1, row2]))))?;
                            if *entered && i == *index {
                                add(&CORNERS)?;
                            }
                            Ok(())
                        }))?;
                    }
                    Ok(())
                }
            })))),
        Tui::fill_xy(Tui::at_nw(Tui::push_x(1, Tui::fg(title_color, upper_left.to_string())))),
        Tui::fill_xy(Tui::at_ne(Tui::pull_x(1, Tui::fg(title_color, upper_right.to_string())))),
    ])
});

#[derive(Clone, PartialEq, Debug)]
pub enum PhrasesCommand {
    Select(usize),
    Phrase(Pool),
    Rename(Rename),
    Length(Length),
    Import(Browse),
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

impl HasPhrases for PhraseListModel {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl InputToCommand<Tui, PhraseListModel> for PhrasesCommand {
    fn input_to_command (state: &PhraseListModel, input: &TuiInput) -> Option<Self> {
        Some(match state.phrases_mode() {
            Some(PhrasesMode::Rename(..)) => Self::Rename(Rename::input_to_command(state, input)?),
            Some(PhrasesMode::Length(..)) => Self::Length(Length::input_to_command(state, input)?),
            Some(PhrasesMode::Import(..)) => Self::Import(Browse::input_to_command(state, input)?),
            Some(PhrasesMode::Export(..)) => Self::Export(Browse::input_to_command(state, input)?),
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
        key!(Char('n')) => Cmd::Rename(Rename::Begin),
        key!(Char('t')) => Cmd::Length(Length::Begin),
        key!(Char('m')) => Cmd::Import(Browse::Begin),
        key!(Char('x')) => Cmd::Export(Browse::Begin),
        key!(Char('c')) => Cmd::Phrase(Pool::SetColor(index, ItemColor::random())),
        key!(Up)        => Cmd::Select(
            index.overflowing_sub(1).0.min(state.phrases().len() - 1)
        ),
        key!(Down)      => Cmd::Select(
            index.saturating_add(1) % state.phrases().len()
        ),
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
        key!(Char('a')) => Cmd::Phrase(Pool::Add(count, Phrase::new(
            String::from("(new)"), true, 4 * PPQ, None, Some(ItemColorTriplet::random())
        ))),
        key!(Char('i')) => Cmd::Phrase(Pool::Add(index + 1, Phrase::new(
            String::from("(new)"), true, 4 * PPQ, None, Some(ItemColorTriplet::random())
        ))),
        key!(Char('d')) => {
            let mut phrase = state.phrases()[index].read().unwrap().duplicate();
            phrase.color = ItemColorTriplet::random_near(phrase.color, 0.25);
            Cmd::Phrase(Pool::Add(index + 1, phrase))
        },
        _ => return None
    })
}
