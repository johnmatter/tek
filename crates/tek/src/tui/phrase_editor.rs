use crate::*;
use Ordering::Relaxed;
use KeyCode::{Char, Up, Down, Left, Right};
use PhraseCommand::*;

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
    SetTimeLock(bool),
    Show(Option<Arc<RwLock<Phrase>>>),
    ToggleDirection,
}

impl InputToCommand<Tui, PhraseEditorModel> for PhraseCommand {
    fn input_to_command (state: &PhraseEditorModel, from: &TuiInput) -> Option<Self> {
        let length     = ||state.phrase().as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let range      = state.range();
        let note_lo    = ||range.note_lo.load(Relaxed);
        let time_start = ||range.time_start.load(Relaxed);
        let time_zoom  = ||range.time_zoom();
        let point      = state.point();
        let note_point = ||point.note_point();
        let time_point = ||point.time_point();
        let note_len   = ||point.note_len();
        Some(match from.event() {
            key_pat!(Ctrl-Alt-Up)    => SetNoteScroll(note_point() + 3),
            key_pat!(Ctrl-Alt-Down)  => SetNoteScroll(note_point().saturating_sub(3)),
            key_pat!(Ctrl-Alt-Left)  => SetTimeScroll(time_point().saturating_sub(time_zoom())),
            key_pat!(Ctrl-Alt-Right) => SetTimeScroll((time_point() + time_zoom()) % length()),
            key_pat!(Ctrl-Up)        => SetNoteScroll(note_lo() + 1),
            key_pat!(Ctrl-Down)      => SetNoteScroll(note_lo().saturating_sub(1)),
            key_pat!(Ctrl-Left)      => SetTimeScroll(time_start().saturating_sub(note_len())),
            key_pat!(Ctrl-Right)     => SetTimeScroll(time_start() + note_len()),
            key_pat!(Alt-Up)         => SetNoteCursor(note_point() + 3),
            key_pat!(Alt-Down)       => SetNoteCursor(note_point().saturating_sub(3)),
            key_pat!(Alt-Left)       => SetTimeCursor(time_point().saturating_sub(time_zoom())),
            key_pat!(Alt-Right)      => SetTimeCursor((time_point() + time_zoom()) % length()),
            key_pat!(Up)             => SetNoteCursor(note_point() + 1),
            key_pat!(Down)           => SetNoteCursor(note_point().saturating_sub(1)),
            key_pat!(Left)           => SetTimeCursor(time_point().saturating_sub(note_len())),
            key_pat!(Right)          => SetTimeCursor((time_point() + note_len()) % length()),
            key_pat!(Char('`'))      => ToggleDirection,
            key_pat!(Char('z'))      => SetTimeLock(!state.range().time_lock()),
            key_pat!(Char('-'))      => SetTimeZoom(next_note_length(time_zoom())),
            key_pat!(Char('_'))      => SetTimeZoom(next_note_length(time_zoom())),
            key_pat!(Char('='))      => SetTimeZoom(prev_note_length(time_zoom())),
            key_pat!(Char('+'))      => SetTimeZoom(prev_note_length(time_zoom())),
            key_pat!(Char('a'))      => AppendNote,
            key_pat!(Char('s'))      => PutNote,
            key_pat!(Char(','))      => SetNoteLength(prev_note_length(note_len())), // TODO: no 3plet
            key_pat!(Char('.'))      => SetNoteLength(next_note_length(note_len())),
            key_pat!(Char('<'))      => SetNoteLength(prev_note_length(note_len())), // TODO: 3plet
            key_pat!(Char('>'))      => SetNoteLength(next_note_length(note_len())),
            // TODO: key_pat!(Char('/')) => // toggle 3plet
            // TODO: key_pat!(Char('?')) => // toggle dotted
            _ => return None
        })
    }
}

impl Command<PhraseEditorModel> for PhraseCommand {
    fn execute (self, state: &mut PhraseEditorModel) -> Perhaps<Self> {
        use PhraseCommand::*;
        let range = state.range();
        let point = state.point();
        match self {
            Show(phrase)     => { state.set_phrase(phrase.as_ref()); },
            PutNote          => { state.put_note(false); },
            AppendNote       => { state.put_note(true); },
            SetTimeZoom(x)   => { range.set_time_zoom(x); },
            SetTimeLock(x)   => { range.set_time_lock(x); },
            SetTimeScroll(x) => { range.set_time_start(x); },
            SetNoteScroll(x) => { range.set_note_lo(x); },
            SetNoteLength(x) => { point.set_note_len(x); },
            SetTimeCursor(x) => { point.set_time_point(x); },
            SetNoteCursor(note) => {
                let note  = 127.min(note);
                let start = range.note_lo.load(Relaxed);
                point.note_point.store(note, Relaxed);
                if note < start {
                    range.note_lo.store(note, Relaxed);
                }
            },

            _ => todo!("{:?}", self)
        }
        Ok(None)
    }
}

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Renders the phrase
    pub mode:   Box<dyn PhraseViewMode>,
}

impl Default for PhraseEditorModel {
    fn default () -> Self {
        Self { mode: Box::new(PianoHorizontal::new(None)) }
    }
}

render!(|self: PhraseEditorModel|self.mode);

pub trait PhraseViewMode: Render<Tui> + Debug + Send + Sync {
    fn range       (&self) -> &PhraseEditorRange;
    fn point       (&self) -> &PhraseEditorPoint;
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize);
    fn redraw      (&mut self);
    fn phrase      (&self) -> &Option<Arc<RwLock<Phrase>>>;
    fn phrase_mut  (&mut self) -> &mut Option<Arc<RwLock<Phrase>>>;
    fn set_phrase  (&mut self, phrase: Option<&Arc<RwLock<Phrase>>>) {
        *self.phrase_mut() = phrase.map(|p|p.clone());
        self.redraw();
    }
}

impl PhraseViewMode for PhraseEditorModel {
    fn range       (&self) -> &PhraseEditorRange {
        self.mode.range()
    }
    fn point       (&self) -> &PhraseEditorPoint {
        self.mode.point()
    }
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize) {
        self.mode.buffer_size(phrase)
    }
    fn redraw      (&mut self) {
        self.mode.redraw()
    }
    fn phrase      (&self) -> &Option<Arc<RwLock<Phrase>>> {
        self.mode.phrase()
    }
    fn phrase_mut  (&mut self) -> &mut Option<Arc<RwLock<Phrase>>> {
        self.mode.phrase_mut()
    }
    fn set_phrase  (&mut self, phrase: Option<&Arc<RwLock<Phrase>>>) {
        self.mode.set_phrase(phrase)
    }
}

#[derive(Debug, Clone)]
pub struct PhraseEditorRange {
    /// Length of visible time axis
    pub time_axis:  Arc<AtomicUsize>,
    /// Earliest time displayed
    pub time_start: Arc<AtomicUsize>,
    /// Time step
    pub time_zoom:  Arc<AtomicUsize>,
    /// Auto rezoom to fit in time axis
    pub time_lock:  Arc<AtomicBool>,
    /// Length of visible note axis
    pub note_axis:  Arc<AtomicUsize>,
    // Lowest note displayed
    pub note_lo:    Arc<AtomicUsize>,
}

impl Default for PhraseEditorRange {
    fn default () -> Self {
        Self {
            time_axis:  Arc::new(0.into()),
            time_start: Arc::new(0.into()),
            time_zoom:  Arc::new(24.into()),
            time_lock:  Arc::new(true.into()),
            note_axis:  Arc::new(0.into()),
            note_lo:    Arc::new(0.into()),
        }
    }
}
impl PhraseEditorRange {
    pub fn time_zoom (&self) -> usize {
        self.time_zoom.load(Relaxed)
    }
    pub fn set_time_zoom (&self, x: usize) {
        self.time_zoom.store(x, Relaxed);
    }
    pub fn time_lock (&self) -> bool {
        self.time_lock.load(Relaxed)
    }
    pub fn set_time_lock (&self, x: bool) {
        self.time_lock.store(x, Relaxed);
    }
    pub fn time_start (&self) -> usize {
        self.time_start.load(Relaxed)
    }
    pub fn set_time_start (&self, x: usize) {
        self.time_start.store(x, Relaxed);
    }
    pub fn set_note_lo (&self, x: usize) {
        self.note_lo.store(x, Relaxed);
    }
    pub fn note_lo (&self) -> usize {
        self.note_lo.load(Relaxed)
    }
    pub fn note_axis (&self) -> usize {
        self.note_lo.load(Relaxed)
    }
    pub fn note_hi (&self) -> usize {
        self.note_lo() + self.note_axis()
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
impl PhraseEditorPoint {
    pub fn note_len (&self) -> usize {
        self.note_len.load(Relaxed)
    }
    pub fn set_note_len (&self, x: usize) {
        self.note_len.store(x, Relaxed)
    }
    pub fn note_point (&self) -> usize {
        self.note_point.load(Relaxed)
    }
    pub fn time_point (&self) -> usize {
        self.time_point.load(Relaxed)
    }
    pub fn set_time_point (&self, x: usize) {
        self.time_point.store(x, Relaxed)
    }
}

impl PhraseEditorModel {
    /// Put note at current position
    pub fn put_note (&mut self, advance: bool) {
        let mut redraw = false;
        if let Some(phrase) = self.phrase() {
            let mut phrase = phrase.write().unwrap();
            let note_start = self.point().time_point();
            let note_point = self.point().note_point();
            let note_len   = self.point().note_len();
            let note_end   = note_start + note_len;
            let key: u7    = u7::from(note_point as u8);
            let vel: u7    = 100.into();
            let length     = phrase.length;
            let note_end   = note_end % length;
            let note_on = MidiMessage::NoteOn { key, vel };
            if !phrase.notes[note_start].iter().any(|msg|*msg == note_on) {
                phrase.notes[note_start].push(note_on);
            }
            let note_off = MidiMessage::NoteOff { key, vel };
            if !phrase.notes[note_end].iter().any(|msg|*msg == note_off) {
                phrase.notes[note_end].push(note_off);
            }
            if advance {
                self.point().set_time_point(note_end);
            }
            redraw = true;
        }
        if redraw {
            self.mode.redraw();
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
        let mut model = Self::default();
        *model.phrase_mut() = phrase;
        model
    }
}

impl std::fmt::Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PhraseEditorModel")
            .field("range", &self.range())
            .field("point", &self.point())
            .finish()
    }
}

fn autoscroll_notes (
    range: &PhraseEditorRange, point: &PhraseEditorPoint, height: usize
) -> (usize, (usize, usize)) {
    let note_point = point.note_point.load(Relaxed);
    let mut note_lo = range.note_lo.load(Relaxed);
    let mut note_hi = 127.min((note_lo + height).saturating_sub(2));
    if note_point > note_hi {
        note_lo += note_point - note_hi;
        note_hi = note_point;
        range.note_lo.store(note_lo, Relaxed);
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
            //time_start: editor.range.time_start.load(Relaxed),
            //time_point: editor.point.time_point.load(Relaxed),
            //note_len:   editor.point.note_len.load(Relaxed),
            //phrase:     editor.phrase.clone(),
            //mode:       &editor.mode,
            //size:       &editor.size,
            //now:        &editor.now,
            //focused:    state.editor_focused(),
            //entered:    state.editor_entered(),
        //}
    //}
//}
