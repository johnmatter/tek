use crate::*;

#[derive(Clone)]
pub enum ArrangerCommand {
    Focus(FocusCommand),
    Transport(TransportCommand),
    Phrases(PhrasePoolCommand),
    Editor(PhraseEditorCommand),
    Arrangement(ArrangementCommand),
    EditPhrase(Option<Arc<RwLock<Phrase>>>),
}

#[derive(Clone)]
pub enum ArrangementCommand {
    New,
    Load,
    Save,
    ToggleViewMode,
    Delete,
    Activate,
    Increment,
    Decrement,
    ZoomIn,
    ZoomOut,
    Go(Direction),
    Edit(Option<Arc<RwLock<Phrase>>>),
    Scene(SceneCommand),
    Track(TrackCommand),
    Clip(ClipCommand),
}

#[derive(Clone)]
pub enum SceneCommand {
    Next,
    Prev,
    Add,
    Delete,
    MoveForward,
    MoveBack,
    RandomColor,
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum TrackCommand {
    Next,
    Prev,
    Add,
    Delete,
    MoveForward,
    MoveBack,
    RandomColor,
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum ClipCommand {
    SetLoop(bool),
    Get(usize, usize),
    Put(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
}

#[derive(Clone, PartialEq)]
pub enum SequencerCommand {
    Focus(FocusCommand),
    Transport(TransportCommand),
    Phrases(PhrasePoolCommand),
    Editor(PhraseEditorCommand),
}

#[derive(Clone, PartialEq)]
pub enum PhrasePoolCommand {
    Prev,
    Next,
    MoveUp,
    MoveDown,
    Delete,
    Append,
    Insert,
    Duplicate,
    RandomColor,
    Edit,
    Import,
    Export,
    Rename(PhraseRenameCommand),
    Length(PhraseLengthCommand),
}

#[derive(Clone, PartialEq)]
pub enum PhraseRenameCommand {
    Begin,
    Backspace,
    Append(char),
    Set(String),
    Confirm,
    Cancel,
}

#[derive(Clone, PartialEq)]
pub enum PhraseLengthCommand {
    Begin,
    Next,
    Prev,
    Inc,
    Dec,
    Set(usize),
    Confirm,
    Cancel,
}

#[derive(Clone, PartialEq)]
pub enum PhraseEditorCommand {
    // TODO: 1-9 seek markers that by default start every 8th of the phrase
    ToggleDirection,
    EnterEditMode,
    ExitEditMode,
    NoteAppend,
    NoteSet,
    NoteCursorSet(usize),
    NoteLengthSet(usize),
    NoteScrollSet(usize),
    TimeCursorSet(usize),
    TimeScrollSet(usize),
    TimeZoomSet(usize),
    Go(Direction),
}

#[derive(Copy, Clone, PartialEq)]
pub enum TransportCommand {
    FocusNext,
    FocusPrev,
    Play(Option<usize>),
    Pause(Option<usize>),
    SeekUsec(f64),
    SeekSample(f64),
    SeekPulse(f64),
    SetBpm(f64),
    SetQuant(f64),
    SetSync(f64),
}
