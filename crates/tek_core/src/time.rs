use crate::*;
use std::iter::Iterator;
/// Any numeric type that represents time
pub trait TimeUnit: Copy + Display + PartialOrd + PartialEq
    + Add<Self, Output=Self> + Mul<Self, Output=Self>
    + Div<Self, Output=Self> + Rem<Self, Output=Self> {}
impl<T> TimeUnit for T where T: Copy + Display + PartialOrd + PartialEq
    + Add<Self, Output=Self> + Mul<Self, Output=Self>
    + Div<Self, Output=Self> + Rem<Self, Output=Self> {}
/// Integer time unit, such as samples, pulses, or microseconds
pub trait TimeInteger: TimeUnit + From<usize> + Into<usize> + Copy {}
impl<T> TimeInteger for T where T: TimeUnit + From<usize> + Into<usize> + Copy {}
/// Floating time unit, such as beats or seconds
pub trait TimeFloat: TimeUnit + From<f64> + Into<f64> + Copy {}
impl<T> TimeFloat for T where T: TimeUnit + From<f64> + Into<f64> + Copy {}
/// Defines global temporal resolutions.
#[derive(Debug)] pub struct Timebase {
    /// Audio samples per second
    sr:  AtomicF64,
    /// MIDI beats per minute
    bpm: AtomicF64,
    /// MIDI ticks per beat
    ppq: AtomicF64,
}
impl Timebase {
    /// Specify sample rate, BPM and PPQ
    pub fn new (s: impl Into<AtomicF64>, b: impl Into<AtomicF64>, p: impl Into<AtomicF64>) -> Self {
        Self { sr: s.into(), bpm: b.into(), ppq: p.into() }
    }
    /// Iterate over ticks between start and end.
    pub fn pulses_between_samples (&self, start: usize, end: usize) -> TicksIterator {
        TicksIterator { fpt: self.samples_per_pulse(), sample: start, start, end }
    }
}
/// Represents a point in time in all scales
#[derive(Debug, Default)] pub struct Instant {
    pub timebase: Arc<Timebase>,
    /// Current time in microseconds
    usec:   AtomicUsize,
    /// Current time in audio samples
    sample: AtomicUsize,
    /// Current time in MIDI pulses
    pulse:  AtomicF64,
}
impl Instant {
    pub fn from_usec (timebase: &Arc<Timebase>, usec: usize) -> Self {
        Self {
            usec:     usec.into(),
            sample:   (timebase.usecs_to_sample(usec as f64) as usize).into(),
            pulse:    timebase.usecs_to_pulse(usec as f64).into(),
            timebase: timebase.clone(),
        }
    }
    pub fn from_sample (timebase: &Arc<Timebase>, sample: usize) -> Self {
        Self {
            sample:   sample.into(),
            usec:     (timebase.samples_to_usec(sample as f64) as usize).into(),
            pulse:    timebase.samples_to_pulse(sample as f64).into(),
            timebase: timebase.clone(),
        }
    }
    pub fn from_pulse (timebase: &Arc<Timebase>, pulse: f64) -> Self {
        Self {
            pulse:    pulse.into(),
            sample:   (timebase.pulses_to_sample(pulse) as usize).into(),
            usec:     (timebase.pulses_to_usec(pulse) as usize).into(),
            timebase: timebase.clone(),
        }
    }
    pub fn update_from_usec (&self, usec: usize) {
        self.set_usec(usec);
        self.set_pulse(self.timebase.usecs_to_pulse(usec as f64));
        self.set_sample(self.timebase.usecs_to_sample(usec as f64) as usize);
    }
    pub fn update_from_sample (&self, sample: usize) {
        self.set_usec(self.timebase.samples_to_usec(sample as f64) as usize);
        self.set_pulse(self.timebase.samples_to_pulse(sample as f64));
        self.set_sample(sample);
    }
    pub fn update_from_pulse (&self, pulse: f64) {
        self.set_usec(self.timebase.pulses_to_usec(pulse) as usize);
        self.set_pulse(pulse);
        self.set_sample(self.timebase.pulses_to_sample(pulse) as usize);
    }
    pub fn format_beat (&self) -> String {
        self.format_beats_float(self.pulse())
    }
}
/// Iterator that emits subsequent ticks within a range.
pub struct TicksIterator {
    fpt:    f64,
    sample: usize,
    start:  usize,
    end:    usize,
}
impl Iterator for TicksIterator {
    type Item = (usize, usize);
    fn next (&mut self) -> Option<Self::Item> {
        loop {
            if self.sample > self.end { return None }
            let fpt    = self.fpt;
            let sample = self.sample as f64;
            let start  = self.start;
            let end    = self.end;
            self.sample += 1;
            //println!("{fpt} {sample} {start} {end}");
            let jitter = sample.rem_euclid(fpt); // ramps
            let next_jitter = (sample + 1.0).rem_euclid(fpt);
            if jitter > next_jitter { // at crossing:
                let time = (sample as usize) % (end as usize-start as usize);
                let tick = (sample / fpt) as usize;
                return Some((time, tick))
            }
        }
    }
}
/// Trait for struct that defines a sample rate in hertz (samples per second)
pub trait SampleRate<U: TimeUnit> {
    /// Get the sample rate
    fn sr (&self) -> U;
    /// Set the sample rate
    fn set_sr (&self, sr: U);
    /// Return the duration of a sample in microseconds (floating)
    #[inline] fn usec_per_sample (&self) -> U where U: TimeFloat {
        U::from(1_000_000f64 / self.sr().into())
    }
    /// Return the duration of a sample in microseconds (floating)
    #[inline] fn sample_per_usec (&self) -> U where U: TimeFloat {
        U::from(self.sr().into() / 1_000_000f64)
    }
    /// Convert a number of samples to microseconds (floating)
    #[inline] fn samples_to_usec (&self, samples: U) -> U where U: TimeFloat {
        samples * self.usec_per_sample()
    }
    /// Convert a number of microseconds to samples (floating)
    #[inline] fn usecs_to_sample (&self, usecs: U) -> U where U: TimeFloat, Self: SampleRate<U> {
        usecs * self.sample_per_usec()
    }
}
impl SampleRate<f64> for Timebase {
    #[inline] fn sr (&self) -> f64 { self.sr.load(Ordering::Relaxed) }
    #[inline] fn set_sr (&self, sr: f64) { self.sr.store(sr, Ordering::Relaxed); }
}
impl SampleRate<f64> for Instant {
    #[inline] fn sr (&self) -> f64 { self.timebase.sr() }
    #[inline] fn set_sr (&self, sr: f64) { self.timebase.set_sr(sr); }
}
/// Trait for struct that defines a tempo in beats per minute
pub trait BeatsPerMinute<U: TimeFloat> {
    /// Get the tempo
    fn bpm (&self) -> U;
    /// Set the tempo
    fn set_bpm (&self, bpm: U);
    /// Return the duration fo a beat in microseconds
    #[inline] fn usec_per_beat (&self) -> U {
        U::from(60_000_000f64) / self.bpm()
    }
    /// Return the number of beats in a second
    #[inline] fn beat_per_second (&self) -> U {
        self.bpm() / U::from(60_000_000f64)
    }
    /// Return the number of microseconds corresponding to a note of the given duration
    #[inline] fn note_to_usec (&self, (num, den): (U, U)) -> U {
        U::from(4.0) * self.usec_per_beat() * num / den
    }
    /// Return the number of samples corresponding to a note of the given duration
    #[inline] fn note_to_samples (&self, note: (U, U)) -> U where Self: SampleRate<U> {
        self.usec_to_sample(self.note_to_usec(note))
    }
    /// Return the number of samples corresponding to the given number of microseconds
    #[inline] fn usec_to_sample (&self, usec: U) -> U where Self: SampleRate<U> {
        usec * self.sr() / U::from(1000f64)
    }
    /// Return the quantized position of a moment in time given a step
    #[inline] fn quantize (&self, step: (U, U), time: U) -> (U, U) {
        let step = self.note_to_usec(step);
        (time / step, time % step)
    }
    /// Quantize a collection of events
    #[inline] fn quantize_into <E: Iterator<Item=(U, U)> + Sized, T> (
        &self, step: (U, U), events: E
    ) -> Vec<(U, U)> {
        events.map(|(time, event)|(self.quantize(step, time).0, event)).collect()
    }
}
impl BeatsPerMinute<f64> for Timebase {
    #[inline] fn bpm (&self) -> f64 { self.bpm.load(Ordering::Relaxed) }
    #[inline] fn set_bpm (&self, bpm: f64) { self.bpm.store(bpm, Ordering::Relaxed); }
}
impl BeatsPerMinute<f64> for Instant {
    #[inline] fn bpm (&self) -> f64 { self.timebase.bpm() }
    #[inline] fn set_bpm (&self, bpm: f64) { self.timebase.set_bpm(bpm); }
}
/// Trait for struct that defines a MIDI resolution in pulses per quaver (beat)
pub trait PulsesPerQuaver<U: TimeUnit> {
    const DEFAULT_PPQ: U;
    /// Get the PPQ
    fn ppq (&self) -> U;
    /// Set the PPQ
    fn set_ppq (&self, ppq: U);
    /// Return duration of a pulse in microseconds (BPM-dependent)
    #[inline] fn pulse_per_usec (&self) -> U
        where U: TimeFloat, Self: BeatsPerMinute<U>
    {
        self.ppq() / self.usec_per_beat()
    }
    /// Return duration of a pulse in microseconds (BPM-dependent)
    #[inline] fn usec_per_pulse (&self) -> U
        where U: TimeFloat, Self: BeatsPerMinute<U>
    {
        self.usec_per_beat() / self.ppq()
    }
    /// Return number of pulses to which a number of microseconds corresponds (BPM-dependent)
    #[inline] fn usecs_to_pulse (&self, usec: U) -> U
        where U: TimeFloat, Self: BeatsPerMinute<U>
    {
        usec * self.pulse_per_usec()
    }
    /// Convert a number of pulses to a sample number (SR- and BPM-dependent)
    #[inline] fn pulses_to_usec (&self, pulse: U) -> U
        where U: TimeFloat, Self: SampleRate<U> + BeatsPerMinute<U>
    {
        pulse / self.usec_per_pulse()
    }
    /// Return number of pulses in a second (BPM-dependent)
    #[inline] fn pulses_per_second (&self) -> U
        where U: TimeFloat, Self: BeatsPerMinute<U>
    {
        self.beat_per_second() * self.ppq()
    }
    /// Return fraction of a pulse to which a sample corresponds (SR- and BPM-dependent)
    #[inline] fn pulses_per_sample (&self) -> U
        where U: TimeFloat, Self: SampleRate<U> + BeatsPerMinute<U>
    {
        self.usec_per_pulse() / self.usec_per_sample()
    }
    /// Convert a number of pulses to a sample number (SR- and BPM-dependent)
    #[inline] fn pulses_to_sample (&self, p: U) -> U
        where U: TimeFloat, Self: SampleRate<U> + BeatsPerMinute<U>
    {
        self.pulses_per_sample() * p
    }
    /// Convert a number of samples to a pulse number (SR- and BPM-dependent)
    #[inline] fn samples_to_pulse (&self, s: U) -> U
        where U: TimeFloat, Self: SampleRate<U> + BeatsPerMinute<U>
    {
        s / self.pulses_per_sample()
    }
    /// Return number of samples in a pulse (SR- and BPM-dependent)
    #[inline] fn samples_per_pulse (&self) -> U
        where U: TimeFloat, Self: SampleRate<U> + BeatsPerMinute<U>
    {
        self.sr() / self.pulses_per_second()
    }
    #[inline] fn format_beats_int (&self, pulse: U) -> String where U: TimeInteger {
        let ppq = self.ppq();
        let (beats, pulses) = if ppq > U::from(0) {
            (pulse / ppq, pulse % ppq)
        } else {
            (U::from(0), U::from(0))
        };
        let bars  = (beats / U::from(4)) + U::from(1);
        let beats = (beats % U::from(4)) + U::from(1);
        format!("{bars}.{beats}.{pulses:02}")
    }
    #[inline] fn format_beats_float (&self, pulse: U) -> String where U: TimeFloat {
        let ppq = self.ppq();
        let (beats, pulses) = if ppq > U::from(0.) {
            (pulse / ppq, pulse % ppq)
        } else {
            (U::from(0.), U::from(0.))
        };
        let bars  = (beats / U::from(4.)) + U::from(1.);
        let beats = (beats % U::from(4.)) + U::from(1.);
        format!("{bars}.{beats}.{pulses:02}")
    }
}
impl PulsesPerQuaver<f64> for Timebase {
    const DEFAULT_PPQ: f64 = 96f64;
    #[inline] fn ppq (&self) -> f64 { self.ppq.load(Ordering::Relaxed) }
    #[inline] fn set_ppq (&self, ppq: f64) { self.ppq.store(ppq, Ordering::Relaxed); }
}
impl PulsesPerQuaver<f64> for Instant {
    const DEFAULT_PPQ: f64 = 96f64;
    #[inline] fn ppq (&self) -> f64 { self.timebase.ppq() }
    #[inline] fn set_ppq (&self, ppq: f64) { self.timebase.set_ppq(ppq); }
}
pub trait SamplePosition<U: TimeUnit> {
    fn sample (&self) -> U;
    fn set_sample (&self, sample: U);
}
impl SamplePosition<usize> for Instant {
    #[inline] fn sample (&self) -> usize { self.sample.load(Ordering::Relaxed) }
    #[inline] fn set_sample (&self, s: usize) { self.sample.store(s, Ordering::Relaxed); }
}
pub trait PulsePosition<U: TimeUnit> {
    fn pulse (&self) -> U;
    fn set_pulse (&self, pulse: U);
}
impl PulsePosition<f64> for Instant {
    #[inline] fn pulse (&self) -> f64 { self.pulse.load(Ordering::Relaxed) }
    #[inline] fn set_pulse (&self, p: f64) { self.pulse.store(p, Ordering::Relaxed); }
}
impl PulsePosition<usize> for Instant {
    #[inline] fn pulse (&self) -> usize { self.pulse.load(Ordering::Relaxed) as usize }
    #[inline] fn set_pulse (&self, p: usize) { PulsePosition::<f64>::set_pulse(self, p as f64) }
}
pub trait UsecPosition<U: TimeUnit> {
    fn usec (&self) -> U;
    fn set_usec (&self, usec: U);
    #[inline] fn format_current_usec (&self) -> String where U: From<usize> {
        let usecs              = self.usec();
        let (seconds, msecs)   = (usecs / U::from(1000000), usecs / U::from(1000) % U::from(1000));
        let (minutes, seconds) = (seconds / U::from(60), seconds % U::from(60));
        format!("{minutes}:{seconds:02}:{msecs:03}")
    }
}
impl UsecPosition<usize> for Instant {
    #[inline] fn usec (&self) -> usize { self.usec.load(Ordering::Relaxed) }
    #[inline] fn set_usec (&self, u: usize) { self.usec.store(u, Ordering::Relaxed); }
}
pub trait LaunchSync<U: TimeUnit> {
    fn sync (&self) -> U;
    fn set_sync (&self, sync: U);
    #[inline] fn next_launch_pulse (&self) -> U where U: TimeInteger, Self: PulsePosition<U> {
        let sync  = self.sync();
        let pulse = self.pulse();
        if pulse % sync == U::from(0) {
            pulse
        } else {
            (pulse / sync + U::from(1)) * sync
        }
    }
}
pub trait Quantize<T> {
    fn quant (&self) -> T;
    fn set_quant (&self, quant: T);
}
impl Default for Timebase { fn default () -> Self { Self::new(48000f64, 150f64, 96f64) } }
/// (pulses, name), assuming 96 PPQ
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
pub fn prev_note_length (pulses: usize) -> usize {
    for i in 1..=16 {
        let length = NOTE_DURATIONS[16-i].0;
        if length < pulses { return length }
    }
    pulses
}
/// Returns the next longer length
pub fn next_note_length (pulses: usize) -> usize {
    for (length, _) in &NOTE_DURATIONS { if *length > pulses { return *length } }
    pulses
}
pub fn pulses_to_name (pulses: usize) -> &'static str {
    for (length, name) in &NOTE_DURATIONS { if *length == pulses { return name } }
    ""
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_samples_to_ticks () {
        let ticks = Ticks(12.3).between_samples(0, 100).collect::<Vec<_>>();
        println!("{ticks:?}");
    }
}
