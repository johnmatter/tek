use crate::*;

pub trait HasEditor {
    fn editor (&self) -> &PhraseEditorModel;
    fn editor_focused (&self) -> bool;
    fn editor_entered (&self) -> bool;
}

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Phrase being played
    pub(crate) phrase:     Arc<RwLock<Option<Arc<RwLock<Phrase>>>>>,
    /// Renders the phrase
    pub(crate) view_mode:  Box<dyn PhraseViewMode>,
    // Lowest note displayed
    pub(crate) note_lo:    AtomicUsize,
    /// Note coordinate of cursor
    pub(crate) note_point: AtomicUsize,
    /// Length of note that will be inserted, in pulses
    pub(crate) note_len:   Arc<AtomicUsize>,
    /// Notes currently held at input
    pub(crate) notes_in:   Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out:  Arc<RwLock<[bool; 128]>>,
    /// Earliest time displayed
    pub(crate) time_start: AtomicUsize,
    /// Time coordinate of cursor
    pub(crate) time_point: AtomicUsize,
    /// Current position of global playhead
    pub(crate) now:        Arc<Pulse>,
    /// Width and height of notes area at last render
    pub(crate) size:       Measure<Tui>,
}

impl From<&Arc<RwLock<Phrase>>> for PhraseEditorModel {
    fn from (phrase: &Arc<RwLock<Phrase>>) -> Self {
        Self::from(Some(phrase.clone()))
    }
}

impl From<Option<Arc<RwLock<Phrase>>>> for PhraseEditorModel {
    fn from (phrase: Option<Arc<RwLock<Phrase>>>) -> Self {
        let model = Self::default();
        *model.phrase.write().unwrap() = phrase;
        model
    }
}

impl std::fmt::Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PhraseEditorModel")
            .field("note_axis", &format!("{} {}",
                self.note_lo.load(Ordering::Relaxed),
                self.note_point.load(Ordering::Relaxed),
            ))
            .field("time_axis", &format!("{} {}",
                self.time_start.load(Ordering::Relaxed),
                self.time_point.load(Ordering::Relaxed),
            ))
            .finish()
    }
}

impl Default for PhraseEditorModel {
    fn default () -> Self {
        let phrase   = Arc::new(RwLock::new(None));
        let note_len = Arc::from(AtomicUsize::from(24));
        Self {
            size:       Measure::new(),
            phrase:     phrase.clone(),
            now:        Pulse::default().into(),
            time_start: 0.into(),
            time_point: 0.into(),
            note_lo:    0.into(),
            note_point: 0.into(),
            note_len:   note_len.clone(),
            notes_in:   RwLock::new([false;128]).into(),
            notes_out:  RwLock::new([false;128]).into(),
            view_mode:  Box::new(PianoHorizontal {
                phrase:    Arc::new(RwLock::new(None)),
                buffer:    Default::default(),
                time_zoom: 24,
                time_lock: true,
                note_zoom: PhraseViewNoteZoom::N(1),
                focused:   true,
                note_len
            }),
        }
    }
}

impl PhraseEditorModel {
    /// Select which pattern to display. This pre-renders it to the buffer at full resolution.
    pub fn show_phrase (&mut self, phrase: Option<Arc<RwLock<Phrase>>>) {
        *self.view_mode.phrase().write().unwrap() = if phrase.is_some() {
            phrase.clone()
        } else {
            None
        };
        self.view_mode.redraw();
    }
    /// Put note at current position
    pub fn put_note (&mut self, advance: bool) {
        if let Some(phrase) = &*self.phrase.read().unwrap() {
            let note_len = self.note_len.load(Ordering::Relaxed);
            let time = self.time_point.load(Ordering::Relaxed);
            let note = self.note_point.load(Ordering::Relaxed);
            let mut phrase = phrase.write().unwrap();
            let key: u7 = u7::from(note as u8);
            let vel: u7 = 100.into();
            let start = time;
            let end   = (start + note_len) % phrase.length;
            phrase.notes[time].push(MidiMessage::NoteOn { key, vel });
            phrase.notes[end].push(MidiMessage::NoteOff { key, vel });
            self.view_mode.redraw();
            if advance {
                let point   = self.time_point.load(Ordering::Relaxed);
                let length  = phrase.length;
                let forward = |time|(time + note_len) % length;
                self.time_point.store(forward(point), Ordering::Relaxed);
            }
        }
    }
}

render!(|self: PhraseEditorModel|self.view_mode);

pub trait PhraseViewMode: Render<Tui> + Debug + Send + Sync {
    fn time_zoom (&self) -> usize;
    fn set_time_zoom (&mut self, time_zoom: usize);
    fn time_zoom_lock (&self) -> bool;
    fn set_time_zoom_lock (&mut self, time_zoom: bool);
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize);
    fn redraw (&mut self);
    fn phrase (&self) -> &Arc<RwLock<Option<Arc<RwLock<Phrase>>>>>;
}

impl PhraseViewMode for PhraseEditorModel {
    fn time_zoom (&self) -> usize {
        self.view_mode.time_zoom()
    }
    fn set_time_zoom (&mut self, time_zoom: usize) {
        self.view_mode.set_time_zoom(time_zoom)
    }
    fn time_zoom_lock (&self) -> bool {
        self.view_mode.time_zoom_lock()
    }
    fn set_time_zoom_lock (&mut self, time_lock: bool) {
        self.view_mode.set_time_zoom_lock(time_lock);
    }
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize) {
        self.view_mode.buffer_size(phrase)
    }
    fn redraw (&mut self) {
        self.view_mode.redraw()
    }
    fn phrase (&self) -> &Arc<RwLock<Option<Arc<RwLock<Phrase>>>>> {
        self.view_mode.phrase()
    }
}

pub struct PhraseView<'a> {
    note_point: usize,
    note_range: (usize, usize),
    time_start: usize,
    time_point: usize,
    note_len:   usize,
    phrase:     Arc<RwLock<Option<Arc<RwLock<Phrase>>>>>,
    view_mode:  &'a Box<dyn PhraseViewMode>,
    now:        &'a Arc<Pulse>,
    size:       &'a Measure<Tui>,
    focused:    bool,
    entered:    bool,
}

impl<'a, T: HasEditor> From<&'a T> for PhraseView<'a> {
    fn from (state: &'a T) -> Self {
        let editor = state.editor();
        let height = editor.size.h();
        let note_point = editor.note_point.load(Ordering::Relaxed);
        let mut note_lo = editor.note_lo.load(Ordering::Relaxed);
        let mut note_hi = 127.min((note_lo + height).saturating_sub(2));
        if note_point > note_hi {
            note_lo += note_point - note_hi;
            note_hi = note_point;
            editor.note_lo.store(note_lo, Ordering::Relaxed);
        }
        Self {
            note_point,
            note_range: (note_lo, note_hi),
            time_start: editor.time_start.load(Ordering::Relaxed),
            time_point: editor.time_point.load(Ordering::Relaxed),
            note_len:   editor.note_len.load(Ordering::Relaxed),
            phrase:     editor.phrase.clone(),
            view_mode:  &editor.view_mode,
            size:       &editor.size,
            now:        &editor.now,
            focused:    state.editor_focused(),
            entered:    state.editor_entered(),
        }
    }
}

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
    SetTimeZoomLock(bool),
    Show(Option<Arc<RwLock<Phrase>>>),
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
        let length     = state.phrase().read().unwrap().as_ref()
            .map(|p|p.read().unwrap().length).unwrap_or(1);
        let note_len   = state.note_len.load(Ordering::Relaxed);
        Some(match from.event() {
            key!(Char('`')) => ToggleDirection,
            key!(Char('z')) => SetTimeZoomLock(!state.view_mode.time_zoom_lock()),
            key!(Char('-')) => SetTimeZoom(next_note_length(time_zoom)),
            key!(Char('_')) => SetTimeZoom(next_note_length(time_zoom)),
            key!(Char('=')) => SetTimeZoom(prev_note_length(time_zoom)),
            key!(Char('+')) => SetTimeZoom(prev_note_length(time_zoom)),
            key!(Char('a')) => AppendNote,
            key!(Char('s')) => PutNote,
            // TODO: no triplet/dotted
            key!(Char(',')) => SetNoteLength(prev_note_length(note_len)),
            key!(Char('.')) => SetNoteLength(next_note_length(note_len)),
            // TODO: with triplet/dotted
            key!(Char('<')) => SetNoteLength(prev_note_length(note_len)),
            key!(Char('>')) => SetNoteLength(next_note_length(note_len)),
            // TODO: '/' set triplet, '?' set dotted
            _ => match from.event() {
                key!(Up)          => SetNoteCursor(note_point + 1),
                key!(Down)        => SetNoteCursor(note_point.saturating_sub(1)),
                key!(PageUp)      => SetNoteCursor(note_point + 3),
                key!(PageDown)    => SetNoteCursor(note_point.saturating_sub(3)),
                key!(Left)        => SetTimeCursor(time_point.saturating_sub(note_len)),
                key!(Right)       => SetTimeCursor((time_point + note_len) % length),
                key!(Shift-Left)  => SetTimeCursor(time_point.saturating_sub(time_zoom)),
                key!(Shift-Right) => SetTimeCursor((time_point + time_zoom) % length),

                key!(Ctrl-Up)       => SetNoteScroll(note_lo + 1),
                key!(Ctrl-Down)     => SetNoteScroll(note_lo.saturating_sub(1)),
                key!(Ctrl-PageUp)   => SetNoteScroll(note_point + 3),
                key!(Ctrl-PageDown) => SetNoteScroll(note_point.saturating_sub(3)),
                key!(Ctrl-Left)     => SetTimeScroll(time_start.saturating_sub(note_len)),
                key!(Ctrl-Right)    => SetTimeScroll(time_start + note_len),
                _ => return None
            },
        })
    }
}

impl Command<PhraseEditorModel> for PhraseCommand {
    fn execute (self, state: &mut PhraseEditorModel) -> Perhaps<Self> {
        use PhraseCommand::*;
        match self {
            Show(phrase)          => { state.show_phrase(phrase); },
            PutNote               => { state.put_note(false); },
            AppendNote            => { state.put_note(true); },
            SetTimeZoom(zoom)     => { state.view_mode.set_time_zoom(zoom); },
            SetTimeZoomLock(lock) => { state.view_mode.set_time_zoom_lock(lock); },
            SetTimeScroll(time)   => { state.time_start.store(time, Ordering::Relaxed); },
            SetTimeCursor(time)   => { state.time_point.store(time, Ordering::Relaxed); },
            SetNoteLength(time)   => { state.note_len.store(time, Ordering::Relaxed); },
            SetNoteScroll(note)   => { state.note_lo.store(note, Ordering::Relaxed); },
            SetNoteCursor(note)   => {
                let note  = 127.min(note);
                let start = state.note_lo.load(Ordering::Relaxed);
                state.note_point.store(note, Ordering::Relaxed);
                if note < start {
                    state.note_lo.store(note, Ordering::Relaxed);
                }
            },

            _ => todo!("{:?}", self)
        }
        Ok(None)
    }
}
