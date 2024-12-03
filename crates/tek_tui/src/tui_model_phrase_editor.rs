use crate::*;

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Phrase being played
    pub(crate) phrase:    Option<Arc<RwLock<Phrase>>>,
    /// Length of note that will be inserted, in pulses
    pub(crate) note_len:  usize,
    /// The full piano roll is rendered to this buffer
    pub(crate) buffer:    BigBuffer,
    /// Notes currently held at input
    pub(crate) notes_in:  Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out: Arc<RwLock<[bool; 128]>>,
    /// Current position of global playhead
    pub(crate) now:       Arc<Pulse>,
    /// Width and height of notes area at last render
    pub(crate) size:      Measure<Tui>,

    pub(crate) note_lo:    AtomicUsize,
    pub(crate) note_point: AtomicUsize,

    pub(crate) time_start: AtomicUsize,
    pub(crate) time_point: AtomicUsize,
    pub(crate) time_clamp: AtomicUsize,
    pub(crate) time_scale: AtomicUsize,

    pub(crate) edit_mode: PhraseEditMode,
    pub(crate) view_mode: PhraseViewMode,
}

impl std::fmt::Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PhraseEditorModel")
            .field("note_axis", &format!("{} {}",
                self.note_lo.load(Ordering::Relaxed),
                self.note_point.load(Ordering::Relaxed),
            ))
            .field("time_axis", &format!("{} {} {} {}",
                self.time_start.load(Ordering::Relaxed),
                self.time_point.load(Ordering::Relaxed),
                self.time_clamp.load(Ordering::Relaxed),
                self.time_scale.load(Ordering::Relaxed),
            ))
            .finish()
    }
}

impl Default for PhraseEditorModel {
    fn default () -> Self {
        Self {
            phrase:     None,
            note_len:   24,
            buffer:     Default::default(),
            notes_in:   RwLock::new([false;128]).into(),
            notes_out:  RwLock::new([false;128]).into(),
            now:        Pulse::default().into(),
            size:       Measure::new(),
            edit_mode:  PhraseEditMode::Scroll,
            view_mode:  PhraseViewMode::Horizontal,
            note_lo:    0.into(),
            note_point: 24.into(),
            time_start: 0.into(),
            time_point: 0.into(),
            time_clamp: 0.into(),
            time_scale: 24.into(),
        }
    }
}

impl PhraseEditorModel {
    /// Put note at current position
    pub fn put_note (&mut self) {
        if let Some(phrase) = &self.phrase {
            let time = self.time_point.load(Ordering::Relaxed);
            let note = self.note_point.load(Ordering::Relaxed);
            let mut phrase = phrase.write().unwrap();
            let key: u7 = u7::from((127 - note) as u8);
            let vel: u7 = 100.into();
            let start = time;
            let end   = (start + self.note_len) % phrase.length;
            phrase.notes[time].push(MidiMessage::NoteOn { key, vel });
            phrase.notes[end].push(MidiMessage::NoteOff { key, vel });
            self.buffer = Self::redraw(&phrase);
        }
    }
    /// Move time cursor forward by current note length
    pub fn time_cursor_advance (&self) {
        let point   = self.time_point.load(Ordering::Relaxed);
        let length  = self.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let forward = |time|(time + self.note_len) % length;
        self.time_point.store(forward(point), Ordering::Relaxed);
    }
    /// Select which pattern to display. This pre-renders it to the buffer at full resolution.
    pub fn show_phrase (&mut self, phrase: Option<Arc<RwLock<Phrase>>>) {
        if let Some(phrase) = phrase {
            self.phrase = Some(phrase.clone());
            self.time_clamp.store(phrase.read().unwrap().length, Ordering::Relaxed);
            self.buffer = Self::redraw(&*phrase.read().unwrap());
        } else {
            self.phrase = None;
            self.time_clamp.store(0, Ordering::Relaxed);
            self.buffer = Default::default();
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum PhraseEditMode {
    Note,
    Scroll,
}

#[derive(Copy, Clone, Debug)]
pub enum PhraseViewMode {
    Horizontal,
    HorizontalHalf,
    Vertical,
}

pub trait HasEditor {
    fn editor (&self) -> &PhraseEditorModel;
    fn editor_focused (&self) -> bool;
    fn editor_entered (&self) -> bool;
}

impl HasEditor for SequencerTui {
    fn editor (&self) -> &PhraseEditorModel {
        &self.editor
    }
    fn editor_focused (&self) -> bool {
        self.focused() == SequencerFocus::PhraseEditor
    }
    fn editor_entered (&self) -> bool {
        self.entered() && self.editor_focused()
    }
}

impl HasEditor for ArrangerTui {
    fn editor (&self) -> &PhraseEditorModel {
        &self.editor
    }
    fn editor_focused (&self) -> bool {
        self.focused() == ArrangerFocus::PhraseEditor
    }
    fn editor_entered (&self) -> bool {
        self.entered() && self.editor_focused()
    }
}
