use crate::*;
use Ordering::Relaxed;

#[derive(Debug, Clone)]
pub struct MIDIRangeModel {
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

impl From<(usize, bool)> for MIDIRangeModel {
    fn from ((time_zoom, time_lock): (usize, bool)) -> Self {
        Self {
            note_axis:  Arc::new(0.into()),
            note_lo:    Arc::new(0.into()),
            time_axis:  Arc::new(0.into()),
            time_start: Arc::new(0.into()),
            time_zoom:  Arc::new(time_zoom.into()),
            time_lock:  Arc::new(time_lock.into()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct MIDIPointModel {
    /// Time coordinate of cursor
    pub time_point: Arc<AtomicUsize>,
    /// Note coordinate of cursor
    pub note_point: Arc<AtomicUsize>,
    /// Length of note that will be inserted, in pulses
    pub note_len:   Arc<AtomicUsize>,
}

impl Default for MIDIPointModel {
    fn default () -> Self {
        Self {
            time_point: Arc::new(0.into()),
            note_point: Arc::new(0.into()),
            note_len:   Arc::new(24.into()),
        }
    }
}

pub trait MIDIRange {
    fn time_zoom      (&self) -> usize;
    fn set_time_zoom  (&self, x: usize);

    fn time_lock      (&self) -> bool;
    fn set_time_lock  (&self, x: bool);

    fn time_start     (&self) -> usize;
    fn set_time_start (&self, x: usize);

    fn note_lo        (&self) -> usize;
    fn set_note_lo    (&self, x: usize);

    fn note_axis      (&self) -> usize;

    fn note_hi (&self) -> usize { self.note_lo() + self.note_axis() }
}

pub trait MIDIPoint {
    fn note_len       (&self) -> usize;
    fn set_note_len   (&self, x: usize);

    fn note_point     (&self) -> usize;
    fn set_note_point (&self, x: usize);

    fn time_point     (&self) -> usize;
    fn set_time_point (&self, x: usize);

    fn note_end (&self) -> usize { self.note_point() + self.note_len() }
}

pub trait MIDIViewport<E: Engine>: MIDIRange + MIDIPoint + HasSize<E> {
    /// Make sure cursor is within range
    fn autoscroll (&self) {
        let note = self.note_point();
        let height = self.size().h();
        if note < self.note_lo() {
            self.set_note_lo(note)
        }
        let note_point = self.note_point();
        let mut note_lo = self.note_lo();
        let mut note_hi = 127.min((note_lo + height).saturating_sub(2));
        if note_point > note_hi {
            note_lo += note_point - note_hi;
            note_hi = note_point;
            self.set_note_lo(note_lo);
        }
        //(note_point, (note_lo, note_hi))
    }
    /// Make sure best usage of screen space is achieved by default
    fn autozoom (&self) {
    }
}

impl MIDIRange for MIDIRangeModel {
    fn time_zoom (&self) -> usize { self.time_zoom.load(Relaxed) }
    fn set_time_zoom (&self, x: usize) { self.time_zoom.store(x, Relaxed); }

    fn time_lock (&self) -> bool { self.time_lock.load(Relaxed) }
    fn set_time_lock (&self, x: bool) { self.time_lock.store(x, Relaxed); }

    fn time_start (&self) -> usize { self.time_start.load(Relaxed) }
    fn set_time_start (&self, x: usize) { self.time_start.store(x, Relaxed); }

    fn note_lo (&self) -> usize { self.note_lo.load(Relaxed) }
    fn set_note_lo (&self, x: usize) { self.note_lo.store(x, Relaxed); }

    fn note_axis (&self) -> usize { self.note_axis.load(Relaxed) }
}
impl MIDIPoint for MIDIPointModel {
    fn note_len (&self) -> usize { self.note_len.load(Relaxed)}
    fn set_note_len (&self, x: usize) { self.note_len.store(x, Relaxed) }
    fn note_point (&self) -> usize { self.note_point.load(Relaxed) }
    fn set_note_point (&self, x: usize) { self.note_point.store(x, Relaxed) }
    fn time_point (&self) -> usize { self.time_point.load(Relaxed) }
    fn set_time_point (&self, x: usize) { self.time_point.store(x, Relaxed) }
}
