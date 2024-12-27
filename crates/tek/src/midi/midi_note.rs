use crate::*;
pub struct Note;
impl Note {
    /// (pulses, name), assuming 96 PPQ
    pub const DURATIONS: [(usize, &str);26] = [
        (1,    "1/384"), (2,    "1/192"),
        (3,    "1/128"), (4,    "1/96"),
        (6,    "1/64"),  (8,    "1/48"),
        (12,   "1/32"),  (16,   "1/24"),
        (24,   "1/16"),  (32,   "1/12"),
        (48,   "1/8"),   (64,   "1/6"),
        (96,   "1/4"),   (128,  "1/3"),
        (192,  "1/2"),   (256,  "2/3"),
        (384,  "1/1"),   (512,  "4/3"),
        (576,  "3/2"),   (768,  "2/1"),
        (1152, "3/1"),   (1536, "4/1"),
        (2304, "6/1"),   (3072, "8/1"),
        (3456, "9/1"),   (6144, "16/1"),
    ];
    /// Returns the next shorter length
    pub fn prev (pulses: usize) -> usize {
        for i in 1..=16 { let length = Note::DURATIONS[16-i].0; if length < pulses { return length } }
        pulses
    }
    /// Returns the next longer length
    pub fn next (pulses: usize) -> usize {
        for (length, _) in &Note::DURATIONS { if *length > pulses { return *length } }
        pulses
    }
    pub fn pulses_to_name (pulses: usize) -> &'static str {
        for (length, name) in &Note::DURATIONS { if *length == pulses { return name } }
        ""
    }
}
pub trait MidiView<E: Engine>: MidiRange + MidiPoint + HasSize<E> {
    /// Make sure cursor is within range
    fn autoscroll (&self) {
        let note_point = self.note_point().min(127);
        let note_lo    = self.note_lo().get();
        let note_hi    = self.note_hi();
        if note_point < note_lo {
            self.note_lo().set(note_point);
        } else if note_point > note_hi {
            self.note_lo().set((note_lo + note_point).saturating_sub(note_hi));
        }
    }
    /// Make sure range is within display
    fn autozoom (&self) {
        let time_len  = self.time_len().get();
        let time_axis = self.time_axis().get();
        let time_zoom = self.time_zoom().get();
        //while time_len.div_ceil(time_zoom) > time_axis {
            //println!("\r{time_len} {time_zoom} {time_axis}");
            //time_zoom = Note::next(time_zoom);
        //}
        //self.time_zoom().set(time_zoom);
    }
}
#[derive(Debug, Clone)]
pub struct MidiRangeModel {
    pub time_len:   Arc<AtomicUsize>,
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
from!(|data:(usize, bool)|MidiRangeModel = Self {
    time_len:   Arc::new(0.into()),
    note_axis:  Arc::new(0.into()),
    note_lo:    Arc::new(0.into()),
    time_axis:  Arc::new(0.into()),
    time_start: Arc::new(0.into()),
    time_zoom:  Arc::new(data.0.into()),
    time_lock:  Arc::new(data.1.into()),
});
pub trait TimeRange {
    fn time_len   (&self) -> &AtomicUsize;
    fn time_zoom  (&self) -> &AtomicUsize;
    fn time_lock  (&self) -> &AtomicBool;
    fn time_start (&self) -> &AtomicUsize;
    fn time_axis  (&self) -> &AtomicUsize;
    fn time_end   (&self) -> usize {
        self.time_start().get() + self.time_axis().get() * self.time_zoom().get()
    }
}
pub trait NoteRange {
    fn note_lo    (&self) -> &AtomicUsize;
    fn note_axis  (&self) -> &AtomicUsize;
    fn note_hi    (&self) -> usize {
        (self.note_lo().get() + self.note_axis().get().saturating_sub(1)).min(127)
    }
}
pub trait MidiRange: TimeRange + NoteRange {}
impl<T: TimeRange + NoteRange> MidiRange for T {}
impl TimeRange for MidiRangeModel {
    fn time_len   (&self) -> &AtomicUsize { &self.time_len   }
    fn time_zoom  (&self) -> &AtomicUsize { &self.time_zoom  }
    fn time_lock  (&self) -> &AtomicBool  { &self.time_lock  }
    fn time_start (&self) -> &AtomicUsize { &self.time_start }
    fn time_axis  (&self) -> &AtomicUsize { &self.time_axis  }
}
impl NoteRange for MidiRangeModel {
    fn note_lo    (&self) -> &AtomicUsize { &self.note_lo    }
    fn note_axis  (&self) -> &AtomicUsize { &self.note_axis  }
}

#[derive(Debug, Clone)]
pub struct MidiPointModel {
    /// Time coordinate of cursor
    pub time_point: Arc<AtomicUsize>,
    /// Note coordinate of cursor
    pub note_point: Arc<AtomicUsize>,
    /// Length of note that will be inserted, in pulses
    pub note_len:   Arc<AtomicUsize>,
}

impl Default for MidiPointModel {
    fn default () -> Self {
        Self {
            time_point: Arc::new(0.into()),
            note_point: Arc::new(36.into()),
            note_len:   Arc::new(24.into()),
        }
    }
}

pub trait NotePoint {
    fn note_len       (&self) -> usize;
    fn set_note_len   (&self, x: usize);
    fn note_point     (&self) -> usize;
    fn set_note_point (&self, x: usize);
    fn note_end (&self) -> usize { self.note_point() + self.note_len() }
}

pub trait TimePoint {
    fn time_point     (&self) -> usize;
    fn set_time_point (&self, x: usize);
}

pub trait MidiPoint: NotePoint + TimePoint {}

impl<T: NotePoint + TimePoint> MidiPoint for T {}

impl NotePoint for MidiPointModel {
    fn note_len (&self) -> usize { self.note_len.load(Relaxed)}
    fn set_note_len (&self, x: usize) { self.note_len.store(x, Relaxed) }
    fn note_point (&self) -> usize { self.note_point.load(Relaxed).min(127) }
    fn set_note_point (&self, x: usize) { self.note_point.store(x.min(127), Relaxed) }
}

impl TimePoint for MidiPointModel {
    fn time_point (&self) -> usize { self.time_point.load(Relaxed) }
    fn set_time_point (&self, x: usize) { self.time_point.store(x, Relaxed) }
}
