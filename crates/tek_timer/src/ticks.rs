use crate::*;

/// Defines frames per tick.
pub struct Ticks(pub f64);

impl Ticks {
    /// Iterate over ticks between start and end.
    pub fn between_frames (&self, start: usize, end: usize) -> TicksIterator {
        TicksIterator(self.0, start, start, end)
    }
}

/// Iterator that emits subsequent ticks within a range.
pub struct TicksIterator(f64, usize, usize, usize);

impl Iterator for TicksIterator {
    type Item = (usize, usize);
    fn next (&mut self) -> Option<Self::Item> {
        loop {
            if self.1 > self.3 {
                return None
            }
            let fpt   = self.0;
            let frame = self.1 as f64;
            let start = self.2;
            let end   = self.3;
            self.1 = self.1 + 1;
            //println!("{fpt} {frame} {start} {end}");
            let jitter = frame.rem_euclid(fpt); // ramps
            let next_jitter = (frame + 1.0).rem_euclid(fpt);
            if jitter > next_jitter { // at crossing:
                let time = (frame as usize) % (end as usize-start as usize);
                let tick = (frame / fpt) as usize;
                return Some((time, tick))
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_frames_to_ticks () {
        let ticks = Ticks(12.3).between_frames(0, 100).collect::<Vec<_>>();
        println!("{ticks:?}");
    }

}

/// (pulses, name)
pub const NOTE_DURATIONS: [(usize, &str);26] = [
    (1,    "1/384"),
    (2,    "1/192"),
    (3,    "1/128"),
    (4,    "1/96"),
    (6,    "1/64"),
    (8,    "1/48"),
    (12,   "1/32"),
    (16,   "1/24"),
    (24,   "1/16"),
    (32,   "1/12"),
    (48,   "1/8"),
    (64,   "1/6"),
    (96,   "1/4"),
    (128,  "1/3"),
    (192,  "1/2"),
    (256,  "2/3"),
    (384,  "1/1"),
    (512,  "4/3"),
    (576,  "3/2"),
    (768,  "2/1"),
    (1152, "3/1"),
    (1536, "4/1"),
    (2304, "6/1"),
    (3072, "8/1"),
    (3456, "9/1"),
    (6144, "16/1"),
];

/// Returns the next shorter length
pub fn prev_note_length (ppq: usize) -> usize {
    for i in 1..=16 {
        let length = NOTE_DURATIONS[16-i].0;
        if length < ppq {
            return length
        }
    }
    ppq
}

/// Returns the next longer length
pub fn next_note_length (ppq: usize) -> usize {
    for (length, _) in &NOTE_DURATIONS {
        if *length > ppq {
            return *length
        }
    }
    ppq
}

pub fn ppq_to_name (ppq: usize) -> &'static str {
    for (length, name) in &NOTE_DURATIONS {
        if *length == ppq {
            return name
        }
    }
    ""
}
