use crate::*;
use Ordering::Relaxed;

pub trait MidiViewport<E: Engine>: MidiRange + MidiPoint + HasSize<E> {
    /// Make sure cursor is within range
    fn autoscroll (&self) {
        let note_lo    = self.note_lo();
        let note_axis  = self.note_axis();
        let note_hi    = self.note_hi();
        let note_point = self.note_point().min(127);
        if note_point < note_lo {
            self.set_note_lo(note_point);
        } else if note_point > note_hi {
            self.set_note_lo((note_lo + note_point).saturating_sub(note_hi));
        }
    }
    /// Make sure best usage of screen space is achieved by default
    fn autozoom (&self) {
    }
}

#[derive(Debug, Clone)]
pub struct MidiRangeModel {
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
impl From<(usize, bool)> for MidiRangeModel {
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
pub trait MidiRange {
    fn time_zoom      (&self) -> usize;
    fn set_time_zoom  (&mut self, x: usize);
    fn time_lock      (&self) -> bool;
    fn set_time_lock  (&self, x: bool);
    fn time_start     (&self) -> usize;
    fn set_time_start (&self, x: usize);
    fn note_lo        (&self) -> usize;
    fn set_note_lo    (&self, x: usize);
    fn note_axis      (&self) -> usize;
    fn time_axis      (&self) -> usize;
    fn note_hi (&self) -> usize { (self.note_lo() + self.note_axis().saturating_sub(1)).min(127) }
    fn time_end (&self) -> usize { self.time_start() + self.time_axis() * self.time_zoom() }
}
impl MidiRange for MidiRangeModel {
    fn time_zoom (&self) -> usize { self.time_zoom.load(Relaxed) }
    fn set_time_zoom (&mut self, x: usize) { self.time_zoom.store(x, Relaxed); }
    fn time_lock (&self) -> bool { self.time_lock.load(Relaxed) }
    fn set_time_lock (&self, x: bool) { self.time_lock.store(x, Relaxed); }
    fn time_start (&self) -> usize { self.time_start.load(Relaxed) }
    fn set_time_start (&self, x: usize) { self.time_start.store(x, Relaxed); }
    fn note_lo (&self) -> usize { self.note_lo.load(Relaxed).min(127) }
    fn set_note_lo (&self, x: usize) { self.note_lo.store(x.min(127), Relaxed); }
    fn note_axis (&self) -> usize { self.note_axis.load(Relaxed) }
    fn time_axis (&self) -> usize { self.time_axis.load(Relaxed) }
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
pub trait MidiPoint {
    fn note_len       (&self) -> usize;
    fn set_note_len   (&self, x: usize);
    fn note_point     (&self) -> usize;
    fn set_note_point (&self, x: usize);
    fn time_point     (&self) -> usize;
    fn set_time_point (&self, x: usize);
    fn note_end (&self) -> usize { self.note_point() + self.note_len() }
}
impl MidiPoint for MidiPointModel {
    fn note_len (&self) -> usize { self.note_len.load(Relaxed)}
    fn set_note_len (&self, x: usize) { self.note_len.store(x, Relaxed) }
    fn note_point (&self) -> usize { self.note_point.load(Relaxed).min(127) }
    fn set_note_point (&self, x: usize) { self.note_point.store(x.min(127), Relaxed) }
    fn time_point (&self) -> usize { self.time_point.load(Relaxed) }
    fn set_time_point (&self, x: usize) { self.time_point.store(x, Relaxed) }
}
