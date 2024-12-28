use crate::*;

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
