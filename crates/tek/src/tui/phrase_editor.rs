use crate::*;

pub trait HasEditor {
    fn editor (&self) -> &PhraseEditorModel;
    fn editor_focused (&self) -> bool;
    fn editor_entered (&self) -> bool;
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
        use KeyCode::{Char, Up, Down, PageUp, PageDown, Left, Right};
        let note_lo    = state.range.note_lo.load(Ordering::Relaxed);
        let note_point = state.point.note_point.load(Ordering::Relaxed);
        let time_start = state.range.time_start.load(Ordering::Relaxed);
        let time_point = state.point.time_point.load(Ordering::Relaxed);
        let time_zoom  = state.mode.time_zoom();
        let length     = state.phrase().read().unwrap().as_ref()
            .map(|p|p.read().unwrap().length).unwrap_or(1);
        let note_len   = state.point.note_len.load(Ordering::Relaxed);
        Some(match from.event() {
            key!(Char('`')) => ToggleDirection,
            key!(Char('z')) => SetTimeZoomLock(!state.mode.time_zoom_lock()),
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
            Show(phrase)          => { state.set_phrase(phrase); },
            PutNote               => { state.put_note(false); },
            AppendNote            => { state.put_note(true); },
            SetTimeZoom(zoom)     => { state.mode.set_time_zoom(zoom); },
            SetTimeZoomLock(lock) => { state.mode.set_time_zoom_lock(lock); },
            SetTimeScroll(time)   => { state.range.time_start.store(time, Ordering::Relaxed); },
            SetTimeCursor(time)   => { state.point.time_point.store(time, Ordering::Relaxed); },
            SetNoteLength(time)   => { state.point.note_len.store(time, Ordering::Relaxed); },
            SetNoteScroll(note)   => { state.range.note_lo.store(note, Ordering::Relaxed); },
            SetNoteCursor(note)   => {
                let note  = 127.min(note);
                let start = state.range.note_lo.load(Ordering::Relaxed);
                state.point.note_point.store(note, Ordering::Relaxed);
                if note < start {
                    state.range.note_lo.store(note, Ordering::Relaxed);
                }
            },

            _ => todo!("{:?}", self)
        }
        Ok(None)
    }
}

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Phrase being played
    pub phrase: Arc<RwLock<Option<Arc<RwLock<Phrase>>>>>,
    /// Renders the phrase
    pub mode:   Box<dyn PhraseViewMode>,
    /// The display window
    pub range:  PhraseEditorRange,
    /// The note cursor
    pub point:  PhraseEditorPoint,
}

impl Default for PhraseEditorModel {
    fn default () -> Self {
        let phrase = Arc::new(RwLock::new(None));
        let range  = PhraseEditorRange::default();
        let point  = PhraseEditorPoint::default();
        let mode   = PianoHorizontal::new(&phrase, &range, &point);
        Self { phrase, mode: Box::new(mode), range, point }
    }
}

render!(|self: PhraseEditorModel|self.mode);

pub trait PhraseViewMode: Render<Tui> + Debug + Send + Sync {
    fn time_zoom (&self) -> usize;
    fn set_time_zoom (&mut self, time_zoom: usize);
    fn time_zoom_lock (&self) -> bool;
    fn set_time_zoom_lock (&mut self, time_zoom: bool);
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize);
    fn redraw (&mut self);
    fn phrase (&self) -> &Arc<RwLock<Option<Arc<RwLock<Phrase>>>>>;
    fn set_phrase (&mut self, phrase: Option<Arc<RwLock<Phrase>>>) {
        *self.phrase().write().unwrap() = phrase;
        self.redraw();
    }
}

impl PhraseViewMode for PhraseEditorModel {
    fn time_zoom (&self) -> usize {
        self.mode.time_zoom()
    }
    fn set_time_zoom (&mut self, time_zoom: usize) {
        self.mode.set_time_zoom(time_zoom)
    }
    fn time_zoom_lock (&self) -> bool {
        self.mode.time_zoom_lock()
    }
    fn set_time_zoom_lock (&mut self, time_lock: bool) {
        self.mode.set_time_zoom_lock(time_lock);
    }
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize) {
        self.mode.buffer_size(phrase)
    }
    fn redraw (&mut self) {
        self.mode.redraw()
    }
    fn phrase (&self) -> &Arc<RwLock<Option<Arc<RwLock<Phrase>>>>> {
        self.mode.phrase()
    }
}

#[derive(Debug, Clone)]
pub struct PhraseEditorRange {
    /// Earliest time displayed
    pub time_start: Arc<AtomicUsize>,
    /// Time step
    pub time_zoom:  Arc<AtomicUsize>,
    // Lowest note displayed
    pub note_lo:    Arc<AtomicUsize>,
}

impl Default for PhraseEditorRange {
    fn default () -> Self {
        Self {
            time_start: Arc::new(0.into()),
            time_zoom:  Arc::new(24.into()),
            note_lo:    Arc::new(0.into()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PhraseEditorPoint {
    /// Time coordinate of cursor
    pub time_point: Arc<AtomicUsize>,
    /// Note coordinate of cursor
    pub note_point: Arc<AtomicUsize>,
    /// Length of note that will be inserted, in pulses
    pub note_len:   Arc<AtomicUsize>,
}

impl Default for PhraseEditorPoint {
    fn default () -> Self {
        Self {
            time_point: Arc::new(0.into()),
            note_point: Arc::new(0.into()),
            note_len:   Arc::new(24.into()),
        }
    }
}

impl PhraseEditorModel {
    /// Put note at current position
    pub fn put_note (&mut self, advance: bool) {
        if let Some(phrase) = &*self.phrase.read().unwrap() {
            let note_len = self.point.note_len.load(Ordering::Relaxed);
            let time = self.point.time_point.load(Ordering::Relaxed);
            let note = self.point.note_point.load(Ordering::Relaxed);
            let mut phrase = phrase.write().unwrap();
            let key: u7 = u7::from(note as u8);
            let vel: u7 = 100.into();
            let start = time;
            let end   = (start + note_len) % phrase.length;
            phrase.notes[time].push(MidiMessage::NoteOn { key, vel });
            phrase.notes[end].push(MidiMessage::NoteOff { key, vel });
            self.mode.redraw();
            if advance {
                let point   = self.point.time_point.load(Ordering::Relaxed);
                let length  = phrase.length;
                let forward = |time|(time + note_len) % length;
                self.point.time_point.store(forward(point), Ordering::Relaxed);
            }
        }
    }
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
            .field("range", &self.range)
            .field("point", &self.point)
            .finish()
    }
}

fn autoscroll_notes (
    range: &PhraseEditorRange, point: &PhraseEditorPoint, height: usize
) -> (usize, (usize, usize)) {
    let note_point = point.note_point.load(Ordering::Relaxed);
    let mut note_lo = range.note_lo.load(Ordering::Relaxed);
    let mut note_hi = 127.min((note_lo + height).saturating_sub(2));
    if note_point > note_hi {
        note_lo += note_point - note_hi;
        note_hi = note_point;
        range.note_lo.store(note_lo, Ordering::Relaxed);
    }
    (note_point, (note_lo, note_hi))
}

//impl<'a, T: HasEditor> From<&'a T> for PhraseView<'a> {
    //fn from (state: &'a T) -> Self {
        //let editor = state.editor();
        //let (note_point, note_range) = autoscroll_notes(
            //&editor.range,
            //&editor.point,
            //editor.size.h()
        //);
        //Self {
            //note_point,
            //note_range,
            //time_start: editor.range.time_start.load(Ordering::Relaxed),
            //time_point: editor.point.time_point.load(Ordering::Relaxed),
            //note_len:   editor.point.note_len.load(Ordering::Relaxed),
            //phrase:     editor.phrase.clone(),
            //mode:       &editor.mode,
            //size:       &editor.size,
            //now:        &editor.now,
            //focused:    state.editor_focused(),
            //entered:    state.editor_entered(),
        //}
    //}
//}
