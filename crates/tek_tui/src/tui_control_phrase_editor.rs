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
        use KeyCode::{Char, Enter, Esc, Up, Down, PageUp, PageDown, Left, Right};
        Some(match from.event() {
            key!(Char('`')) => ToggleDirection,
            key!(Esc)       => SetEditMode(PhraseEditMode::Scroll),
            key!(Char('-')) => SetTimeZoom(
                next_note_length(state.time_scale.load(Ordering::Relaxed))
            ),
            key!(Char('_')) => SetTimeZoom(
                next_note_length(state.time_scale.load(Ordering::Relaxed))
            ),
            key!(Char('=')) => SetTimeZoom(
                prev_note_length(state.time_scale.load(Ordering::Relaxed))
            ),
            key!(Char('+')) => SetTimeZoom(
                prev_note_length(state.time_scale.load(Ordering::Relaxed))
            ),
            _ => match state.edit_mode {
                PhraseEditMode::Scroll => match from.event() {
                    key!(Char('e')) => SetEditMode(PhraseEditMode::Note),
                    key!(Up)       => SetNoteCursor(
                        state.note_point.load(Ordering::Relaxed) + 1
                    ),
                    key!(Down)     => SetNoteCursor(
                        state.note_point.load(Ordering::Relaxed).saturating_sub(1)
                    ),
                    key!(PageUp)   => SetNoteCursor(
                        state.note_point.load(Ordering::Relaxed) + 3
                    ),
                    key!(PageDown) => SetNoteCursor(
                        state.note_point.load(Ordering::Relaxed).saturating_sub(3)
                    ),
                    key!(Left)     => SetTimeCursor(
                        state.time_point.load(Ordering::Relaxed).saturating_sub(
                            state.time_scale.load(Ordering::Relaxed)
                        )
                    ),
                    key!(Right)    => SetTimeCursor(
                        state.time_point.load(Ordering::Relaxed) +
                            state.time_scale.load(Ordering::Relaxed)
                    ),
                    _ => return None
                },
                PhraseEditMode::Note => match from.event() {
                    key!(Char('e')) => SetEditMode(PhraseEditMode::Scroll),
                    key!(Up)       => SetNoteScroll(
                        state.note_lo.load(Ordering::Relaxed) + 1
                    ),
                    key!(Down)     => SetNoteScroll(
                        state.note_lo.load(Ordering::Relaxed).saturating_sub(1)
                    ),
                    key!(PageUp)   => SetNoteScroll(
                        state.note_lo.load(Ordering::Relaxed) + 3
                    ),
                    key!(PageDown) => SetNoteScroll(
                        state.note_lo.load(Ordering::Relaxed).saturating_sub(3)
                    ),
                    key!(Left)     => SetTimeScroll(
                        state.time_start.load(Ordering::Relaxed).saturating_sub(1)
                    ),
                    key!(Right)    => SetTimeScroll(
                        state.time_start.load(Ordering::Relaxed) + 1
                    ),
                    key!(Char('a')) => AppendNote,
                    key!(Char('s')) => PutNote,
                    key!(Char('[')) => SetNoteLength(prev_note_length(state.note_len)),
                    key!(Char(']')) => SetNoteLength(next_note_length(state.note_len)),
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
                state.phrase = phrase;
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
                state.time_scale.store(zoom, Ordering::Relaxed); 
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
