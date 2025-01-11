mod clip_length; pub use self::clip_length::*;
mod clip_rename; pub use self::clip_rename::*;

use super::*;

#[derive(Debug)]
pub struct PoolModel {
    pub(crate) visible: bool,
    /// Collection of clips
    pub(crate) clips: Vec<Arc<RwLock<MidiClip>>>,
    /// Selected clip
    pub(crate) clip: AtomicUsize,
    /// Mode switch
    pub(crate) mode: Option<PoolMode>,
    /// Rendered size
    size: Measure<TuiOut>,
    /// Scroll offset
    scroll: usize,
}

pub struct PoolView<'a>(pub bool, pub &'a PoolModel);
render!(TuiOut: (self: PoolView<'a>) => {
    let Self(compact, model) = self;
    let PoolModel { clips, mode, .. } = self.1;
    let color  = self.1.clip().read().unwrap().color;
    let on_bg  = |x|x;//Bsp::b(Repeat(" "), Tui::bg(color.darkest.rgb, x));
    let border = |x|x;//Outer(Style::default().fg(color.dark.rgb).bg(color.darkest.rgb)).enclose(x);
    Tui::bg(Color::Green, Fixed::y(clips.len() as u16, on_bg(border(Map::new(||model.clips().iter(), move|clip, i|{
        let item_height = 1;
        let item_offset = i as u16 * item_height;
        let selected    = i == model.clip_index();
        let MidiClip { ref name, color, length, .. } = *clip.read().unwrap();
        let bg     = if selected { color.light.rgb } else { color.base.rgb };
        let fg     = color.lightest.rgb;
        let name   = if *compact { format!(" {i:>3}") } else { format!(" {i:>3} {name}") };
        let length = if *compact { String::default()  } else { format!("{length}  ") };
        Fixed::y(1, map_south(item_offset, item_height, Tui::bg(bg, lay!(
            Fill::x(Align::w(Tui::fg(fg, Tui::bold(selected, name)))),
            Fill::x(Align::e(Tui::fg(fg, Tui::bold(selected, length)))),
            Fill::x(Align::w(When(selected, Tui::bold(true, Tui::fg(TuiTheme::g(255), "▶"))))),
            Fill::x(Align::e(When(selected, Tui::bold(true, Tui::fg(TuiTheme::g(255), "◀"))))),
        ))))
    })))))
});

/// Modes for clip pool
#[derive(Debug, Clone)]
pub enum PoolMode {
    /// Renaming a pattern
    Rename(usize, Arc<str>),
    /// Editing the length of a pattern
    Length(usize, usize, PhraseLengthFocus),
    /// Load clip from disk
    Import(usize, FileBrowser),
    /// Save clip to disk
    Export(usize, FileBrowser),
}

#[derive(Clone, PartialEq, Debug)]
pub enum PoolCommand {
    Show(bool),
    /// Update the contents of the clip pool
    Phrase(MidiPoolCommand),
    /// Select a clip from the clip pool
    Select(usize),
    /// Rename a clip
    Rename(PhraseRenameCommand),
    /// Change the length of a clip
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
                let length = state.clips()[state.clip_index()].read().unwrap().length;
                *state.clips_mode_mut() = Some(
                    PoolMode::Length(state.clip_index(), length, PhraseLengthFocus::Bar)
                );
                None
            },
            _ => command.execute(state)?.map(Rename)
        },
        Length(command) => match command {
            PhraseLengthCommand::Begin => {
                let name = state.clips()[state.clip_index()].read().unwrap().name.clone();
                *state.clips_mode_mut() = Some(
                    PoolMode::Rename(state.clip_index(), name)
                );
                None
            },
            _ => command.execute(state)?.map(Length)
        },
        Import(command) => match command {
            FileBrowserCommand::Begin => {
                *state.clips_mode_mut() = Some(
                    PoolMode::Import(state.clip_index(), FileBrowser::new(None)?)
                );
                None
            },
            _ => command.execute(state)?.map(Import)
        },
        Export(command) => match command {
            FileBrowserCommand::Begin => {
                *state.clips_mode_mut() = Some(
                    PoolMode::Export(state.clip_index(), FileBrowser::new(None)?)
                );
                None
            },
            _ => command.execute(state)?.map(Export)
        },
        Select(clip) => {
            state.set_clip_index(clip);
            None
        },
        Phrase(command) => command.execute(state)?.map(Phrase),
    }
});

input_to_command!(PoolCommand: |state: PoolModel, input: Event|match state.clips_mode() {
    Some(PoolMode::Rename(..)) => Self::Rename(PhraseRenameCommand::input_to_command(state, input)?),
    Some(PoolMode::Length(..)) => Self::Length(PhraseLengthCommand::input_to_command(state, input)?),
    Some(PoolMode::Import(..)) => Self::Import(FileBrowserCommand::input_to_command(state, input)?),
    Some(PoolMode::Export(..)) => Self::Export(FileBrowserCommand::input_to_command(state, input)?),
    _ => to_clips_command(state, input)?
});

fn to_clips_command (state: &PoolModel, input: &Event) -> Option<PoolCommand> {
    use KeyCode::{Up, Down, Delete, Char};
    use PoolCommand as Cmd;
    let index = state.clip_index();
    let count = state.clips().len();
    Some(match input {
        kpat!(Char('n')) => Cmd::Rename(PhraseRenameCommand::Begin),
        kpat!(Char('t')) => Cmd::Length(PhraseLengthCommand::Begin),
        kpat!(Char('m')) => Cmd::Import(FileBrowserCommand::Begin),
        kpat!(Char('x')) => Cmd::Export(FileBrowserCommand::Begin),
        kpat!(Char('c')) => Cmd::Phrase(MidiPoolCommand::SetColor(index, ItemColor::random())),
        kpat!(Char('[')) | kpat!(Up) => Cmd::Select(
            index.overflowing_sub(1).0.min(state.clips().len() - 1)
        ),
        kpat!(Char(']')) | kpat!(Down) => Cmd::Select(
            index.saturating_add(1) % state.clips().len()
        ),
        kpat!(Char('<')) => if index > 1 {
            state.set_clip_index(state.clip_index().saturating_sub(1));
            Cmd::Phrase(MidiPoolCommand::Swap(index - 1, index))
        } else {
            return None
        },
        kpat!(Char('>')) => if index < count.saturating_sub(1) {
            state.set_clip_index(state.clip_index() + 1);
            Cmd::Phrase(MidiPoolCommand::Swap(index + 1, index))
        } else {
            return None
        },
        kpat!(Delete) => if index > 0 {
            state.set_clip_index(index.min(count.saturating_sub(1)));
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
            let mut clip = state.clips()[index].read().unwrap().duplicate();
            clip.color = ItemPalette::random_near(clip.color, 0.25);
            Cmd::Phrase(MidiPoolCommand::Add(index + 1, clip))
        },
        _ => return None
    })
}
impl Default for PoolModel {
    fn default () -> Self {
        Self {
            visible: true,
            clips: vec![RwLock::new(MidiClip::default()).into()],
            clip:  0.into(),
            scroll:  0,
            mode:    None,
            size:    Measure::new(),
        }
    }
}
from!(|clip:&Arc<RwLock<MidiClip>>|PoolModel = {
    let mut model = Self::default();
    model.clips.push(clip.clone());
    model.clip.store(1, Relaxed);
    model
});
has_clips!(|self: PoolModel|self.clips);
has_clip!(|self: PoolModel|self.clips[self.clip_index()]);
impl PoolModel {
    pub(crate) fn clip_index (&self) -> usize {
        self.clip.load(Relaxed)
    }
    pub(crate) fn set_clip_index (&self, value: usize) {
        self.clip.store(value, Relaxed);
    }
    pub(crate) fn clips_mode (&self) -> &Option<PoolMode> {
        &self.mode
    }
    pub(crate) fn clips_mode_mut (&mut self) -> &mut Option<PoolMode> {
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
