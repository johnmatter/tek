use crate::*;

#[derive(Debug, Clone)]
pub struct MidiPointModel {
    /// Time coordinate of cursor
    pub time_pos: Arc<AtomicUsize>,
    /// Note coordinate of cursor
    pub note_pos: Arc<AtomicUsize>,
    /// Length of note that will be inserted, in pulses
    pub note_len: Arc<AtomicUsize>,
}

impl Default for MidiPointModel {
    fn default () -> Self {
        Self {
            time_pos: Arc::new(0.into()),
            note_pos: Arc::new(36.into()),
            note_len: Arc::new(24.into()),
        }
    }
}

pub trait NotePoint {
    /// Get the current length of the note cursor.
    fn note_len (&self) -> usize;
    /// Set the length of the note cursor, returning the previous value.
    fn set_note_len (&self, x: usize) -> usize;
    /// Get the current pitch of the note cursor.
    fn note_pos (&self) -> usize;
    /// Set the current pitch fo the note cursor, returning the previous value.
    fn set_note_pos (&self, x: usize) -> usize;
}

pub trait TimePoint {
    /// Get the current time position of the note cursor.
    fn time_pos (&self) -> usize;
    /// Set the current time position of the note cursor, returning the previous value.
    fn set_time_pos (&self, x: usize) -> usize;
}

pub trait MidiPoint: NotePoint + TimePoint {
    /// Get the current end of the note cursor.
    fn note_end (&self) -> usize {
        self.time_pos() + self.note_len()
    }
}

impl<T: NotePoint + TimePoint> MidiPoint for T {}

impl NotePoint for MidiPointModel {
    fn note_len (&self) -> usize {
        self.note_len.load(Relaxed)
    }
    fn set_note_len (&self, x: usize) -> usize {
        self.note_len.swap(x, Relaxed)
    }
    fn note_pos (&self) -> usize {
        self.note_pos.load(Relaxed).min(127)
    }
    fn set_note_pos (&self, x: usize) -> usize {
        self.note_pos.swap(x.min(127), Relaxed)
    }
}

impl TimePoint for MidiPointModel {
    fn time_pos (&self) -> usize {
        self.time_pos.load(Relaxed)
    }
    fn set_time_pos (&self, x: usize) -> usize {
        self.time_pos.swap(x, Relaxed)
    }
}
