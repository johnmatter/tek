use crate::*;
use std::iter::Iterator;

pub trait TimeUnit: Mul<Self, Output=Self> + Div<Self, Output=Self>
    + Rem<Self, Output=Self> + From<f64> + Copy {}
impl<T> TimeUnit for T where T: Mul<Self, Output=Self> + Div<Self, Output=Self>
    + Rem<Self, Output=Self> + From<f64> + Copy {}

/// Trait for struct that defines a sample rate in hertz (samples per second)
pub trait SampleRate<T: TimeUnit> {
    /// Get the sample rate
    fn sr (&self) -> T;
    /// Set the sample rate
    fn set_sr (&self, sr: T);
    /// Return the duration of a sample in microseconds
    #[inline] fn usec_per_sample (&self) -> T { T::from(1_000_000f64) / self.sr() }
    /// Convert a number of samples to microseconds
    #[inline] fn samples_to_usec (&self, samples: T) -> T { samples * self.usec_per_sample() }
}

/// Trait for struct that defines a tempo in beats per minute
pub trait BeatsPerMinute<T: TimeUnit> {
    /// Get the tempo
    fn bpm (&self) -> T;
    /// Set the tempo
    fn set_bpm (&self, bpm: T);
    /// Return the duration fo a beat in microseconds
    #[inline] fn usec_per_beat   (&self) -> T { T::from(60_000_000f64) / self.bpm() }
    /// Return the number of beats in a second
    #[inline] fn beat_per_second (&self) -> T { self.bpm() / T::from(60_000_000f64) }
    /// Return the number of microseconds corresponding to a note of the given duration
    #[inline] fn note_to_usec (&self, (num, den): (T, T)) -> T {
        T::from(4.0) * self.usec_per_beat() * num / den
    }
    /// Return the number of frames corresponding to a note of the given duration
    #[inline] fn note_to_frame (&self, note: (T, T)) -> T where Self: SampleRate<T> {
        self.usec_to_frame(self.note_to_usec(note))
    }
    /// Return the number of frames corresponding to the given number of microseconds
    #[inline] fn usec_to_frame (&self, usec: T) -> T where Self: SampleRate<T> {
        usec * self.sr() / T::from(1000f64)
    }
    /// Return the quantized position of a moment in time given a step
    #[inline] fn quantize (&self, step: (T, T), time: T) -> (T, T) {
        let step = self.note_to_usec(step);
        (time / step, time % step)
    }
    /// Quantize a collection of events
    #[inline] fn quantize_into <E: Iterator<Item=(T, U)> + Sized, U> (
        &self, step: (T, T), events: E
    ) -> Vec<(T, U)> {
        let step = (step.0.into(), step.1.into());
        let quantize = |(time, event)|(self.quantize(step, time).0, event);
        events.map(quantize).collect()
    }
}

/// Trait for struct that defines a MIDI resolution in pulses per quaver (beat)
pub trait PulsesPerQuaver<T: TimeUnit> {
    const DEFAULT_PPQ: T;
    /// Get the PPQ
    fn ppq (&self) -> T;
    /// Set the PPQ
    fn set_ppq (&self, ppq: T);
    /// Return duration of a pulse in microseconds (BPM-dependent)
    #[inline] fn usec_per_pulse (&self) -> T where Self: BeatsPerMinute<T> {
        self.usec_per_beat() / self.ppq()
    }
    /// Return number of pulses in a second (BPM-dependent)
    #[inline] fn pulses_per_second (&self) -> T where Self: BeatsPerMinute<T> {
        self.beat_per_second() * self.ppq()
    }
    /// Return fraction of a pulse to which a sample corresponds (SR- and BPM-dependent)
    #[inline] fn pulses_per_sample (&self) -> T where Self: SampleRate<T> + BeatsPerMinute<T> {
        self.usec_per_pulse() / self.usec_per_sample()
    }
    /// Convert a number of pulses to a sample number (SR- and BPM-dependent)
    #[inline] fn pulses_to_sample (&self, p: T) -> T where Self: SampleRate<T> + BeatsPerMinute<T> {
        self.pulses_per_sample() * p
    }
    /// Convert a number of samples to a pulse number (SR- and BPM-dependent)
    #[inline] fn samples_to_pulse (&self, s: T) -> T where Self: SampleRate<T> + BeatsPerMinute<T> {
        s / self.pulses_per_sample()
    }
    /// Return number of samples in a pulse (SR- and BPM-dependent)
    #[inline] fn samples_per_pulse (&self) -> T where Self: SampleRate<T> + BeatsPerMinute<T> {
        self.sr() / self.pulses_per_second()
    }
}

pub trait FramePosition<T> {
    fn frame (&self) -> T;
    fn set_frame (&self, frame: T);
}

pub trait PulsePosition<T> {
    fn pulse (&self) -> T;
    fn set_pulse (&self, pulse: T);
}

pub trait UsecPosition<T> {
    fn usec (&self) -> T;
    fn set_usec (&self, usec: T);
}

#[derive(Debug)]
/// Keeps track of global time units.
pub struct Timebase {
    /// Samples per second
    pub sr:  AtomicF64,
    /// Beats per minute
    pub bpm: AtomicF64,
    /// Ticks per beat
    pub ppq: AtomicF64,
}
impl Default for Timebase { fn default () -> Self { Self::new(48000f64, 150f64, 96f64) } }
impl Timebase {
    pub fn new (s: impl Into<AtomicF64>, b: impl Into<AtomicF64>, p: impl Into<AtomicF64>) -> Self {
        Self { sr: s.into(), bpm: b.into(), ppq: p.into() }
    }
}
impl SampleRate<f64> for Timebase {
    #[inline] fn sr (&self) -> f64 { self.sr.load(Ordering::Relaxed) }
    #[inline] fn set_sr (&self, sr: f64) { self.sr.store(sr, Ordering::Relaxed); }
}
impl BeatsPerMinute<f64> for Timebase {
    #[inline] fn bpm (&self) -> f64 { self.bpm.load(Ordering::Relaxed) }
    #[inline] fn set_bpm (&self, bpm: f64) { self.bpm.store(bpm, Ordering::Relaxed); }
}
impl PulsesPerQuaver<f64> for Timebase {
    const DEFAULT_PPQ: f64 = 96f64;
    #[inline] fn ppq (&self) -> f64 { self.ppq.load(Ordering::Relaxed) }
    #[inline] fn set_ppq (&self, ppq: f64) { self.ppq.store(ppq, Ordering::Relaxed); }
}

#[derive(Debug)]
pub struct TransportTime {
    /// Current sample sr, tempo, and PPQ.
    pub timebase:  Arc<Timebase>,
    /// Note quantization factor
    pub quant:     usize,
    /// Launch quantization factor
    pub sync:      usize,
    /// Current time in frames
    pub frame:     usize,
    /// Current time in pulses
    pub pulse:     usize,
    /// Current time in microseconds
    pub usecs:     usize,
    /// Pulses per quarter note
    pub ppq:       usize,
}
impl SampleRate<f64> for TransportTime {
    #[inline] fn sr (&self) -> f64 { self.timebase.sr() }
    #[inline] fn set_sr (&self, sr: f64) { self.timebase.set_sr(sr); }
}
impl BeatsPerMinute<f64> for TransportTime {
    #[inline] fn bpm (&self) -> f64 { self.timebase.bpm() }
    #[inline] fn set_bpm (&self, bpm: f64) { self.timebase.set_bpm(bpm); }
}
impl PulsesPerQuaver<f64> for TransportTime {
    const DEFAULT_PPQ: f64 = Timebase::DEFAULT_PPQ;
    #[inline] fn ppq (&self) -> f64 { self.timebase.ppq() }
    #[inline] fn set_ppq (&self, ppq: f64) { self.timebase.set_ppq(ppq); }
}

pub trait LaunchSync<T> {
    fn sync (&self) -> T;
    fn set_sync (&self, sync: T) -> T;
}

pub trait Quantize<T> {
    fn quant (&self) -> T;
    fn set_quant (&self, quant: T);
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
