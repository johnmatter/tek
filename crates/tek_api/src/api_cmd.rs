use crate::*;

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
