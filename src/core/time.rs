use crate::core::*;

pub struct Timebase {
    /// Frames per second
    pub rate: AtomicUsize,
    /// Beats per minute
    pub bpm:  AtomicUsize,
    /// Ticks per beat
    pub ppq:  AtomicUsize,
}

/// NoteDuration in musical terms. Has definite usec value
/// for given bpm and sample rate.
pub enum NoteDuration {
    Nth(usize, usize),
    Dotted(Box<Self>),
    Tuplet(usize, Box<Self>),
}

impl Timebase {
    #[inline] fn rate (&self) -> usize {
        self.rate.load(Ordering::Relaxed)
    }
    #[inline] fn frame_usec (&self) -> usize {
        1_000_000 / self.rate()
    }
    #[inline] pub fn frame_to_usec (&self, frame: usize) -> usize {
        frame * 1000000 / self.rate()
    }

    #[inline] pub fn bpm (&self) -> usize {
        self.bpm.load(Ordering::Relaxed)
    }
    #[inline] fn beat_usec (&self) -> usize {
        60_000_000_000_000 / self.bpm()
    }
    #[inline] fn beats_per_second (&self) -> f64 {
        self.bpm() as f64 / 60000000.0
    }

    #[inline] pub fn ppq (&self) -> usize {
        self.ppq.load(Ordering::Relaxed)
    }
    #[inline] fn pulse_usec (&self) -> usize {
        self.beat_usec() / self.ppq()
    }
    #[inline] fn pulse_frame (&self) -> usize {
        self.pulse_usec() / self.frame_usec()
    }
    #[inline] pub fn pulses_frames (&self, pulses: usize) -> usize {
        self.pulse_frame() * pulses
    }
    #[inline] pub fn frames_pulses (&self, frames: usize) -> usize {
        frames / self.pulse_frame()
    }
    #[inline] pub fn frames_per_tick (&self) -> f64 {
        self.rate() as f64 / self.ticks_per_second()
    }
    #[inline] fn ticks_per_second (&self) -> f64 {
        self.beats_per_second() * self.ppq() as f64
    }
    #[inline] fn usec_to_frame (&self, usec: usize) -> usize {
        usec * self.rate() / 1000
    }
    #[inline] pub fn usec_per_step (&self, divisor: usize) -> usize {
        self.beat_usec() / divisor
    }

    #[inline] pub fn note_to_usec (&self, note: &NoteDuration) -> usize {
        match note {
            NoteDuration::Nth(time, flies) =>
                self.beat_usec() * *time / *flies,
            NoteDuration::Dotted(note) =>
                self.note_to_usec(note) * 3 / 2,
            NoteDuration::Tuplet(n, note) =>
                self.note_to_usec(note) * 2 / *n,
        }
    }

    #[inline] pub fn note_to_frame (&self, note: &NoteDuration) -> usize {
        self.usec_to_frame(self.note_to_usec(note))
    }

    #[inline] pub fn quantize (&self, step: &NoteDuration, time: usize) -> (usize, usize) {
        let step = self.note_to_usec(step);
        let time = time / step;
        let offset = time % step;
        (time, offset)
    }

    #[inline] pub fn quantize_into <T, U> (&self, step: &NoteDuration, events: U) -> Vec<(usize, T)>
        where U: std::iter::Iterator<Item=(usize, T)> + Sized
    {
        events
            .map(|(time, event)|(self.quantize(step, time).0, event))
            .collect()
    }

    pub fn frames_to_ticks (&self, start: usize, end: usize, quant: usize) -> Vec<(usize, usize)> {
        let start_frame     = start % quant;
        let end_frame       = end   % quant;
        let fpt             = self.frames_per_tick();
        let mut ticks       = vec![];
        let mut add_frame   = |frame: f64|{
            let jitter      = frame.rem_euclid(fpt);
            let last_jitter = (frame - 1.0).max(0.0) % fpt;
            let next_jitter = frame + 1.0 % fpt;
            if jitter <= last_jitter && jitter <= next_jitter {
                ticks.push((frame as usize % (end-start), (frame / fpt) as usize));
            };
        };
        if start_frame < end_frame {
            for frame in start_frame..end_frame {
                add_frame(frame as f64);
            }
        } else {
            let mut frame = start_frame;
            loop {
                add_frame(frame as f64);
                frame = frame + 1;
                if frame >= quant {
                    frame = 0;
                    loop {
                        add_frame(frame as f64);
                        frame = frame + 1;
                        if frame >= end_frame.saturating_sub(1) {
                            break
                        }
                    }
                    break
                }
            }
        }
        ticks
    }
}

