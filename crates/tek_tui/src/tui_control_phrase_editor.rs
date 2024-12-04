use crate::*;

#[derive(Clone, Debug)]
pub enum PhraseCommand {
    // TODO: 1-9 seek markers that by default start every 8th of the phrase
    AppendNote,
    PutNote,
    SetNoteCursor(usize),
    SetNoteLength(usize),
    SetNoteScroll(usize),
    SetTimeCursor(usize),
    SetTimeScroll(usize),
    SetTimeZoom(usize),
    Show(Option<Arc<RwLock<Phrase>>>),
    SetEditMode(PhraseEditMode),
    ToggleDirection,
}

impl InputToCommand<Tui, PhraseEditorModel> for PhraseCommand {
    fn input_to_command (state: &PhraseEditorModel, from: &TuiInput) -> Option<Self> {
        use PhraseCommand::*;
        use KeyCode::{Char, Esc, Up, Down, PageUp, PageDown, Left, Right};
        let note_lo    = state.note_lo.load(Ordering::Relaxed);
        let note_point = state.note_point.load(Ordering::Relaxed);
        let time_start = state.time_start.load(Ordering::Relaxed);
        let time_point = state.time_point.load(Ordering::Relaxed);
        let time_zoom  = state.view_mode.time_zoom();
        let length     = state.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        Some(match from.event() {
            key!(Char('`')) => ToggleDirection,
            key!(Esc)       => SetEditMode(PhraseEditMode::Scroll),
            key!(Char('-')) => SetTimeZoom(next_note_length(time_zoom)),
            key!(Char('_')) => SetTimeZoom(next_note_length(time_zoom)),
            key!(Char('=')) => SetTimeZoom(prev_note_length(time_zoom)),
            key!(Char('+')) => SetTimeZoom(prev_note_length(time_zoom)),
            key!(Char('a')) => AppendNote,
            key!(Char('s')) => PutNote,
            key!(Char('[')) => SetNoteLength(prev_note_length(state.note_len)),
            key!(Char(']')) => SetNoteLength(next_note_length(state.note_len)),
            key!(Char('n')) => { todo!("toggle keys vs notes") },
            _ => match state.edit_mode {
                PhraseEditMode::Scroll => match from.event() {
                    key!(Char('e')) => SetEditMode(PhraseEditMode::Note),
                    key!(Up)        => SetNoteScroll(note_lo + 1),
                    key!(Down)      => SetNoteScroll(note_lo.saturating_sub(1)),
                    key!(PageUp)    => SetNoteScroll(note_lo + 3),
                    key!(PageDown)  => SetNoteScroll(note_lo.saturating_sub(3)),
                    key!(Left)      => SetTimeScroll(time_start.saturating_sub(1)),
                    key!(Right)     => SetTimeScroll(time_start + 1),
                    _ => return None
                },
                PhraseEditMode::Note => match from.event() {
                    key!(Char('e')) => SetEditMode(PhraseEditMode::Scroll),
                    key!(Up)        => SetNoteCursor(note_point + 1),
                    key!(Down)      => SetNoteCursor(note_point.saturating_sub(1)),
                    key!(PageUp)    => SetNoteCursor(note_point + 3),
                    key!(PageDown)  => SetNoteCursor(note_point.saturating_sub(3)),
                    key!(Left)      => SetTimeCursor(time_point.saturating_sub(time_zoom)),
                    key!(Right)     => SetTimeCursor((time_point + time_zoom) % length),
                    _ => return None
                },
            }
            _ => return None
        })
    }
}

impl Command<PhraseEditorModel> for PhraseCommand {
    fn execute (self, state: &mut PhraseEditorModel) -> Perhaps<Self> {
        use PhraseCommand::*;
        Ok(match self {
            Show(phrase) => {
                state.show_phrase(phrase);
                None
            },
            ToggleDirection => {
                todo!()
            },
            SetEditMode(mode) => {
                state.edit_mode = mode;
                None
            }
            AppendNote => {
                state.put_note();
                state.time_cursor_advance();
                None
            },
            PutNote => {
                state.put_note();
                None
            },
            SetTimeCursor(time) => {
                state.time_point.store(time, Ordering::Relaxed);
                None
            },
            SetTimeScroll(time) => {
                state.time_start.store(time, Ordering::Relaxed);
                None
            },
            SetTimeZoom(zoom)   => {
                state.view_mode.set_time_zoom(zoom);
                state.show_phrase(state.phrase.clone());
                None
            },
            SetNoteScroll(note) => {
                state.note_lo.store(note, Ordering::Relaxed);
                None
            },
            SetNoteLength(time) => {
                state.note_len = time;
                None
            },
            SetNoteCursor(note) => {
                let note = 127.min(note);
                let start = state.note_lo.load(Ordering::Relaxed);
                state.note_point.store(note, Ordering::Relaxed);
                if note < start {
                    state.note_lo.store((note / 2) * 2, Ordering::Relaxed);
                }
                None
            },
            _ => unreachable!()
        })
    }
}

#[derive(Copy, Clone, Debug)]
pub enum PhraseEditMode {
    Note,
    Scroll,
}
