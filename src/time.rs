use crate::prelude::*;

pub struct Timebase {
    /// Frames per second
    pub rate:  AtomicUsize,
    /// Beats per minute
    pub tempo: AtomicUsize,
    /// Ticks per beat
    pub ppq:   AtomicUsize,
}

enum QuantizeMode {
    Forward,
    Backward,
    Nearest,
}

struct Loop<T> {
    repeat:     bool,
    pre_start:  T,
    start:      T,
    end:        T,
    post_end:   T,
}

/// NoteDuration in musical terms. Has definite usec value
/// for given bpm and sample rate.
pub enum NoteDuration {
    Nth(usize, usize),
    Dotted(Box<Self>),
    Tuplet(usize, Box<Self>),
}

impl Timebase {
    pub fn rate (&self) -> usize {
        self.rate.load(Ordering::Relaxed)
    }
    pub fn tempo (&self) -> usize {
        self.tempo.load(Ordering::Relaxed)
    }
    pub fn ppq (&self) -> usize {
        self.ppq.load(Ordering::Relaxed)
    }

    /// Beats per second
    #[inline] fn bps (&self) -> f64 {
        self.tempo() as f64 / 60000.0
    }
    /// Frames per second
    #[inline] fn fps (&self) -> usize {
        self.rate()
    }
    /// Frames per beat
    #[inline] pub fn fpb (&self) -> f64 {
        self.fps() as f64 / self.bps()
    }
    /// Frames per tick FIXME double times
    #[inline] fn fpt (&self) -> f64 {
        self.fps() as f64 / self.tps()
    }
    /// Frames per loop
    #[inline] fn fpl (&self, steps: f64, steps_per_beat: f64) -> f64 {
        self.fpb() * steps / steps_per_beat
    }
    /// Ticks per beat
    #[inline] fn tpb (&self) -> f64 {
        self.ppq.load(Ordering::Relaxed) as f64
    }
    /// Ticks per second
    #[inline] fn tps (&self) -> f64 {
        self.bps() * self.tpb()
    }
    pub fn frames_to_ticks (&self, start: usize, end: usize, fpl: usize) -> Vec<(usize, usize)> {
        let start_frame     = start % fpl;
        let end_frame       = end   % fpl;
        let fpt             = self.fpt();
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
                if frame >= fpl {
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

    #[inline]
    pub fn frame_to_usec (&self, frame: usize) -> usize {
        frame * 1000000 / self.rate()
    }
    #[inline]
    pub fn usec_to_frame (&self, usec: usize) -> usize {
        usec * self.rate() / 1000
    }
    #[inline]
    pub fn usec_per_bar (&self, beats_per_bar: usize) -> usize {
        self.usec_per_beat() * beats_per_bar
    }
    #[inline]
    pub fn usec_per_beat (&self) -> usize {
        60_000_000_000 / self.tempo()
    }
    #[inline]
    pub fn usec_per_step (&self, divisor: usize) -> usize {
        self.usec_per_beat() / divisor
    }
    #[inline]
    pub fn usec_per_tick (&self) -> usize {
        self.usec_per_beat() / self.ppq()
    }
    #[inline]
    pub fn usec_per_note (&self, note: &NoteDuration) -> usize {
        match note {
            NoteDuration::Nth(time, flies) =>
                self.usec_per_beat() * *time / *flies,
            NoteDuration::Dotted(note) =>
                self.usec_per_note(note) * 3 / 2,
            NoteDuration::Tuplet(n, note) =>
                self.usec_per_note(note) * 2 / *n,
        }
    }
    #[inline]
    pub fn frame_per_note (&self, note: &NoteDuration) -> usize {
        self.usec_to_frame(self.usec_per_note(note))
    }
    pub fn quantize (&self, step: &NoteDuration, time: usize) -> (usize, usize) {
        let step = self.usec_per_note(step);
        let time = time / step;
        let offset = time % step;
        (time, offset)
    }
    pub fn quantize_into <T, U> (&self, step: &NoteDuration, events: U) -> Vec<(usize, T)>
        where U: std::iter::Iterator<Item=(usize, T)> + Sized
    {
        events
            .map(|(time, event)|(self.quantize(step, time).0, event))
            .collect()
    }
}
