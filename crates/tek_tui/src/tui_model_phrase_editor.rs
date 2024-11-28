use crate::*;

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Phrase being played
    pub(crate) phrase:    Option<Arc<RwLock<Phrase>>>,
    /// Length of note that will be inserted, in pulses
    pub(crate) note_len:  usize,
    /// The full piano keys are rendered to this buffer
    pub(crate) keys:      Buffer,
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

    pub(crate) note_start: AtomicUsize,
    pub(crate) note_point: AtomicUsize,
    pub(crate) note_clamp: AtomicUsize,

    pub(crate) time_start: AtomicUsize,
    pub(crate) time_point: AtomicUsize,
    pub(crate) time_clamp: AtomicUsize,
    pub(crate) time_scale: AtomicUsize,

    pub(crate) edit_mode: PhraseEditMode,
}

impl std::fmt::Debug for PhraseEditorModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PhraseEditorModel")
            .field("note_axis", &format!("{} {} {}",
                self.note_start.load(Ordering::Relaxed),
                self.note_point.load(Ordering::Relaxed),
                self.note_clamp.load(Ordering::Relaxed),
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
            keys:       keys_vert(),
            buffer:     Default::default(),
            notes_in:   RwLock::new([false;128]).into(),
            notes_out:  RwLock::new([false;128]).into(),
            now:        Pulse::default().into(),
            size:       Measure::new(),
            edit_mode:  PhraseEditMode::Scroll,
            note_start: 12.into(),
            note_point: 36.into(),
            note_clamp: 127.into(),
            time_start: 0.into(),
            time_point: 0.into(),
            time_clamp: 0.into(),
            time_scale: 24.into(),
        }
    }
}

impl PhraseEditorModel {
    pub fn put_note (&mut self) {
        todo!("put_note")
    }
    pub fn time_cursor_advance (&self) {
        let point   = self.time_point.load(Ordering::Relaxed);
        let length  = self.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
        let forward = |time|(time + self.note_len) % length;
        self.time_point.store(forward(point), Ordering::Relaxed);
    }
}

#[derive(Copy, Clone, Debug)]
pub enum PhraseEditMode {
    Note,
    Scroll,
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
