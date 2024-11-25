use crate::*;

#[derive(Clone, Debug)]
pub enum PhraseCommand {
    // TODO: 1-9 seek markers that by default start every 8th of the phrase
    ToggleDirection,
    EnterEditMode,
    ExitEditMode,
    NoteAppend,
    NoteSet,
    NoteCursorSet(Option<usize>),
    NoteLengthSet(usize),
    NoteScrollSet(usize),
    TimeCursorSet(Option<usize>),
    TimeScrollSet(usize),
    TimeZoomSet(usize),
    Show(Option<Arc<RwLock<Phrase>>>),
}

impl<T: PhraseEditorControl + HasEnter> InputToCommand<Tui, T> for PhraseCommand {
    fn input_to_command (state: &T, from: &TuiInput) -> Option<Self> {
        use PhraseCommand::*;
        use KeyCode::{Char, Enter, Esc, Up, Down, PageUp, PageDown, Left, Right};
        Some(match from.event() {
            key!(Char('`')) => ToggleDirection,
            key!(Enter)     => EnterEditMode,
            key!(Esc)       => ExitEditMode,
            key!(Char('a')) => NoteAppend,
            key!(Char('s')) => NoteSet,
            key!(Char('[')) => NoteLengthSet(prev_note_length(state.note_len())),
            key!(Char(']')) => NoteLengthSet(next_note_length(state.note_len())),
            key!(Char('-')) => TimeZoomSet(next_note_length(state.time_axis().read().unwrap().scale)),
            key!(Char('_')) => TimeZoomSet(next_note_length(state.time_axis().read().unwrap().scale)),
            key!(Char('=')) => TimeZoomSet(prev_note_length(state.time_axis().read().unwrap().scale)),
            key!(Char('+')) => TimeZoomSet(prev_note_length(state.time_axis().read().unwrap().scale)),
            key!(Up)        => match state.phrase_editor_entered() {
                true  => NoteCursorSet(state.note_axis().write().unwrap().point_plus(1)),
                false => NoteScrollSet(state.note_axis().write().unwrap().start_plus(1)),
            },
            key!(Down)      => match state.phrase_editor_entered() {
                true  => NoteCursorSet(state.note_axis().write().unwrap().point_minus(1)),
                false => NoteScrollSet(state.note_axis().write().unwrap().start_minus(1)),
            },
            key!(PageUp)    => match state.phrase_editor_entered() {
                true  => NoteCursorSet(state.note_axis().write().unwrap().point_plus(3)),
                false => NoteScrollSet(state.note_axis().write().unwrap().start_plus(3)),
            },
            key!(PageDown)  => match state.phrase_editor_entered() {
                true  => NoteCursorSet(state.note_axis().write().unwrap().point_minus(3)),
                false => NoteScrollSet(state.note_axis().write().unwrap().start_minus(3)),
            },
            key!(Left)      => match state.phrase_editor_entered() {
                true  => TimeCursorSet(state.note_axis().write().unwrap().point_minus(1)),
                false => TimeScrollSet(state.note_axis().write().unwrap().start_minus(1)),
            },
            key!(Right)     => match state.phrase_editor_entered() {
                true  => TimeCursorSet(state.note_axis().write().unwrap().point_plus(1)),
                false => TimeScrollSet(state.note_axis().write().unwrap().start_plus(1)),
            },
            _ => return None
        })
    }
}

impl<T: PhraseEditorControl + HasEnter> Command<T> for PhraseCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use PhraseCommand::*;
        Ok(match self {
            Show(phrase) => {
                state.edit_phrase(phrase);
                None
            },
            ToggleDirection => { todo!() },
            EnterEditMode => {
                state.focus_enter();
                None
            },
            ExitEditMode  => {
                state.focus_exit();
                None
            },
            NoteAppend => {
                if state.phrase_editor_entered() {
                    state.put_note();
                    state.time_cursor_advance();
                }
                None
            },
            NoteSet => { if state.phrase_editor_entered() { state.put_note(); } None },
            TimeCursorSet(time) => { state.time_axis().write().unwrap().point_set(time); None },
            TimeScrollSet(time) => { state.time_axis().write().unwrap().start_set(time); None },
            TimeZoomSet(zoom)   => { state.time_axis().write().unwrap().scale_set(zoom); None },
            NoteScrollSet(note) => { state.note_axis().write().unwrap().start_set(note); None },
            NoteLengthSet(time) => { *state.note_len_mut() = time; None },
            NoteCursorSet(note) => {
                let mut axis = state.note_axis().write().unwrap();
                axis.point_set(note);
                if let Some(point) = axis.point {
                    if point > 73 {
                        axis.point = Some(73);
                    }
                    if point < axis.start {
                        axis.start = (point / 2) * 2;
                    }
                }
                None
            },
            _ => unreachable!()
        })
    }
}

pub trait PhraseEditorControl: HasFocus {
    fn edit_phrase (&mut self, phrase: Option<Arc<RwLock<Phrase>>>);
    fn phrase_to_edit (&self) -> Option<Arc<RwLock<Phrase>>>;
    fn phrase_editing (&self) -> &Option<Arc<RwLock<Phrase>>>;
    fn phrase_editor_entered (&self) -> bool;
    fn time_axis (&self) -> &RwLock<ScaledAxis<usize>>;
    fn note_axis (&self) -> &RwLock<FixedAxis<usize>>;
    fn note_len (&self) -> usize;
    fn note_len_mut (&mut self) -> &mut usize;
    fn put_note (&mut self);
    fn time_cursor_advance (&self) {
        let point   = self.time_axis().read().unwrap().point;
        let length  = self.phrase_editing().as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let forward = |time|(time + self.note_len()) % length;
        self.time_axis().write().unwrap().point = point.map(forward);
    }
}

macro_rules! impl_phrase_editor_control {
    (
        $Struct:ident $(:: $field:ident)*
        [$Focus:expr]
        [$self1:ident: $phrase_to_edit:expr]
        [$self2:ident, $phrase:ident: $edit_phrase:expr]
    ) => {
        impl PhraseEditorControl for $Struct {
            fn phrase_to_edit (&$self1) -> Option<Arc<RwLock<Phrase>>> {
                $phrase_to_edit
            }
            fn edit_phrase (&mut $self2, $phrase: Option<Arc<RwLock<Phrase>>>) {
                $edit_phrase
                //self.editor.show(self.selected_phrase().as_ref());
                //state.editor.phrase = phrase.clone();
                //state.focus(ArrangerFocus::PhraseEditor);
                //state.focus_enter();
                //todo!("edit_phrase")
            }
            fn phrase_editing (&self) -> &Option<Arc<RwLock<Phrase>>> {
                todo!("phrase_editing")
            }
            fn phrase_editor_entered (&self) -> bool {
                self.entered && self.focused() == $Focus
            }
            fn time_axis (&self) -> &RwLock<ScaledAxis<usize>> {
                &self.editor.time_axis
            }
            fn note_axis (&self) -> &RwLock<FixedAxis<usize>> {
                &self.editor.note_axis
            }
            fn note_len (&self) -> usize {
                self.editor.note_len
            }
            fn note_len_mut (&mut self) -> &mut usize {
                &mut self.editor.note_len
            }
            fn put_note (&mut self) {
                todo!("put_note")
            }
        }
    }
}
impl_phrase_editor_control!(SequencerTui
    [AppFocus::Content(SequencerFocus::PhraseEditor)]
    [self: Some(self.phrases.phrases[self.phrases.phrase.load(Ordering::Relaxed)].clone())]
    [self, phrase: self.editor.show(phrase)]
);
impl_phrase_editor_control!(ArrangerTui
    [AppFocus::Content(ArrangerFocus::PhraseEditor)]
    [self: todo!()]
    [self, phrase: todo!()]
);
