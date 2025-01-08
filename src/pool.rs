mod pool_tui;    pub use self::pool_tui::*;
mod clip_length; pub use self::clip_length::*;
mod clip_rename; pub use self::clip_rename::*;
mod clip_select; pub use self::clip_select::*;

use super::*;

#[derive(Debug)]
pub struct PoolModel {
    pub(crate) visible: bool,
    /// Collection of phrases
    pub(crate) phrases: Vec<Arc<RwLock<MidiClip>>>,
    /// Selected phrase
    pub(crate) phrase: AtomicUsize,
    /// Mode switch
    pub(crate) mode: Option<PoolMode>,
    /// Rendered size
    size: Measure<TuiOut>,
    /// Scroll offset
    scroll: usize,
}

/// Modes for phrase pool
#[derive(Debug, Clone)]
pub enum PoolMode {
    /// Renaming a pattern
    Rename(usize, Arc<str>),
    /// Editing the length of a pattern
    Length(usize, usize, PhraseLengthFocus),
    /// Load phrase from disk
    Import(usize, FileBrowser),
    /// Save phrase to disk
    Export(usize, FileBrowser),
}

#[derive(Clone, PartialEq, Debug)]
pub enum PoolCommand {
    Show(bool),
    /// Update the contents of the phrase pool
    Phrase(MidiPoolCommand),
    /// Select a phrase from the phrase pool
    Select(usize),
    /// Rename a phrase
    Rename(PhraseRenameCommand),
    /// Change the length of a phrase
    Length(PhraseLengthCommand),
    /// Import from file
    Import(FileBrowserCommand),
    /// Export to file
    Export(FileBrowserCommand),
}

command!(|self:PoolCommand, state: PoolModel|{
    use PoolCommand::*;
    match self {
        Show(visible) => {
            state.visible = visible;
            Some(Self::Show(!visible))
        }
        Rename(command) => match command {
            PhraseRenameCommand::Begin => {
                let length = state.phrases()[state.phrase_index()].read().unwrap().length;
                *state.phrases_mode_mut() = Some(
                    PoolMode::Length(state.phrase_index(), length, PhraseLengthFocus::Bar)
                );
                None
            },
            _ => command.execute(state)?.map(Rename)
        },
        Length(command) => match command {
            PhraseLengthCommand::Begin => {
                let name = state.phrases()[state.phrase_index()].read().unwrap().name.clone();
                *state.phrases_mode_mut() = Some(
                    PoolMode::Rename(state.phrase_index(), name)
                );
                None
            },
            _ => command.execute(state)?.map(Length)
        },
        Import(command) => match command {
            FileBrowserCommand::Begin => {
                *state.phrases_mode_mut() = Some(
                    PoolMode::Import(state.phrase_index(), FileBrowser::new(None)?)
                );
                None
            },
            _ => command.execute(state)?.map(Import)
        },
        Export(command) => match command {
            FileBrowserCommand::Begin => {
                *state.phrases_mode_mut() = Some(
                    PoolMode::Export(state.phrase_index(), FileBrowser::new(None)?)
                );
                None
            },
            _ => command.execute(state)?.map(Export)
        },
        Select(phrase) => {
            state.set_phrase_index(phrase);
            None
        },
        Phrase(command) => command.execute(state)?.map(Phrase),
    }
});

input_to_command!(PoolCommand: |state: PoolModel, input: Event|match state.phrases_mode() {
    Some(PoolMode::Rename(..)) => Self::Rename(PhraseRenameCommand::input_to_command(state, input)?),
    Some(PoolMode::Length(..)) => Self::Length(PhraseLengthCommand::input_to_command(state, input)?),
    Some(PoolMode::Import(..)) => Self::Import(FileBrowserCommand::input_to_command(state, input)?),
    Some(PoolMode::Export(..)) => Self::Export(FileBrowserCommand::input_to_command(state, input)?),
    _ => to_phrases_command(state, input)?
});

fn to_phrases_command (state: &PoolModel, input: &Event) -> Option<PoolCommand> {
    use KeyCode::{Up, Down, Delete, Char};
    use PoolCommand as Cmd;
    let index = state.phrase_index();
    let count = state.phrases().len();
    Some(match input {
        kpat!(Char('n')) => Cmd::Rename(PhraseRenameCommand::Begin),
        kpat!(Char('t')) => Cmd::Length(PhraseLengthCommand::Begin),
        kpat!(Char('m')) => Cmd::Import(FileBrowserCommand::Begin),
        kpat!(Char('x')) => Cmd::Export(FileBrowserCommand::Begin),
        kpat!(Char('c')) => Cmd::Phrase(MidiPoolCommand::SetColor(index, ItemColor::random())),
        kpat!(Char('[')) | kpat!(Up) => Cmd::Select(
            index.overflowing_sub(1).0.min(state.phrases().len() - 1)
        ),
        kpat!(Char(']')) | kpat!(Down) => Cmd::Select(
            index.saturating_add(1) % state.phrases().len()
        ),
        kpat!(Char('<')) => if index > 1 {
            state.set_phrase_index(state.phrase_index().saturating_sub(1));
            Cmd::Phrase(MidiPoolCommand::Swap(index - 1, index))
        } else {
            return None
        },
        kpat!(Char('>')) => if index < count.saturating_sub(1) {
            state.set_phrase_index(state.phrase_index() + 1);
            Cmd::Phrase(MidiPoolCommand::Swap(index + 1, index))
        } else {
            return None
        },
        kpat!(Delete) => if index > 0 {
            state.set_phrase_index(index.min(count.saturating_sub(1)));
            Cmd::Phrase(MidiPoolCommand::Delete(index))
        } else {
            return None
        },
        kpat!(Char('a')) | kpat!(Shift-Char('A')) => Cmd::Phrase(MidiPoolCommand::Add(count, MidiClip::new(
            "Clip", true, 4 * PPQ, None, Some(ItemPalette::random())
        ))),
        kpat!(Char('i')) => Cmd::Phrase(MidiPoolCommand::Add(index + 1, MidiClip::new(
            "Clip", true, 4 * PPQ, None, Some(ItemPalette::random())
        ))),
        kpat!(Char('d')) | kpat!(Shift-Char('D')) => {
            let mut phrase = state.phrases()[index].read().unwrap().duplicate();
            phrase.color = ItemPalette::random_near(phrase.color, 0.25);
            Cmd::Phrase(MidiPoolCommand::Add(index + 1, phrase))
        },
        _ => return None
    })
}
impl Default for PoolModel {
    fn default () -> Self {
        Self {
            visible: true,
            phrases: vec![RwLock::new(MidiClip::default()).into()],
            phrase:  0.into(),
            scroll:  0,
            mode:    None,
            size:    Measure::new(),
        }
    }
}
from!(|phrase:&Arc<RwLock<MidiClip>>|PoolModel = {
    let mut model = Self::default();
    model.phrases.push(phrase.clone());
    model.phrase.store(1, Relaxed);
    model
});
has_phrases!(|self: PoolModel|self.phrases);
has_phrase!(|self: PoolModel|self.phrases[self.phrase_index()]);
impl PoolModel {
    pub(crate) fn phrase_index (&self) -> usize {
        self.phrase.load(Relaxed)
    }
    pub(crate) fn set_phrase_index (&self, value: usize) {
        self.phrase.store(value, Relaxed);
    }
    pub(crate) fn phrases_mode (&self) -> &Option<PoolMode> {
        &self.mode
    }
    pub(crate) fn phrases_mode_mut (&mut self) -> &mut Option<PoolMode> {
        &mut self.mode
    }
    pub fn file_picker (&self) -> Option<&FileBrowser> {
        match self.mode {
            Some(PoolMode::Import(_, ref file_picker)) => Some(file_picker),
            Some(PoolMode::Export(_, ref file_picker)) => Some(file_picker),
            _ => None
        }
    }
}
command!(|self: FileBrowserCommand, state: PoolModel|{
    use PoolMode::*;
    use FileBrowserCommand::*;
    let mode = &mut state.mode;
    match mode {
        Some(Import(index, ref mut browser)) => match self {
            Cancel => { *mode = None; },
            Chdir(cwd) => { *mode = Some(Import(*index, FileBrowser::new(Some(cwd))?)); },
            Select(index) => { browser.index = index; },
            Confirm => if browser.is_file() {
                let index = *index;
                let path  = browser.path();
                *mode = None;
                MidiPoolCommand::Import(index, path).execute(state)?;
            } else if browser.is_dir() {
                *mode = Some(Import(*index, browser.chdir()?));
            },
            _ => todo!(),
        },
        Some(Export(index, ref mut browser)) => match self {
            Cancel => { *mode = None; },
            Chdir(cwd) => { *mode = Some(Export(*index, FileBrowser::new(Some(cwd))?)); },
            Select(index) => { browser.index = index; },
            _ => unreachable!()
        },
        _ => unreachable!(),
    };
    None
});
input_to_command!(FileBrowserCommand: |state: PoolModel, input: Event|{
    use FileBrowserCommand::*;
    use KeyCode::{Up, Down, Left, Right, Enter, Esc, Backspace, Char};
    if let Some(PoolMode::Import(_index, browser)) = &state.mode {
        match input {
            kpat!(Up)        => Select(browser.index.overflowing_sub(1).0
                                    .min(browser.len().saturating_sub(1))),
            kpat!(Down)      => Select(browser.index.saturating_add(1)
                                    % browser.len()),
            kpat!(Right)     => Chdir(browser.cwd.clone()),
            kpat!(Left)      => Chdir(browser.cwd.clone()),
            kpat!(Enter)     => Confirm,
            kpat!(Char(_))   => { todo!() },
            kpat!(Backspace) => { todo!() },
            kpat!(Esc)       => Cancel,
            _ => return None
        }
    } else if let Some(PoolMode::Export(_index, browser)) = &state.mode {
        match input {
            kpat!(Up)        => Select(browser.index.overflowing_sub(1).0
                                    .min(browser.len())),
            kpat!(Down)      => Select(browser.index.saturating_add(1)
                                    % browser.len()),
            kpat!(Right)     => Chdir(browser.cwd.clone()),
            kpat!(Left)      => Chdir(browser.cwd.clone()),
            kpat!(Enter)     => Confirm,
            kpat!(Char(_))   => { todo!() },
            kpat!(Backspace) => { todo!() },
            kpat!(Esc)       => Cancel,
            _ => return None
        }
    } else {
        unreachable!()
    }
});
