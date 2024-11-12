use crate::*;

/// A timer with starting point, current time, and quantization
#[derive(Default, Debug)]
pub struct Clock {
    /// Playback state
    pub playing: RwLock<Option<TransportState>>,
    /// Global sample and usec at which playback started
    pub started: RwLock<Option<(usize, usize)>>,
    /// Current moment in time
    pub current: Instant,
    /// Note quantization factor
    pub quant:   Quantize,
    /// Launch quantization factor
    pub sync:    LaunchSync,
}

impl Clock {
    #[inline] pub fn timebase (&self) -> &Arc<Timebase> {
        &self.current.timebase
    }
    #[inline] pub fn pulse (&self) -> f64 {
        self.current.pulse.get()
    }
    #[inline] pub fn quant (&self) -> f64 {
        self.quant.get()
    }
    #[inline] pub fn sync (&self) -> f64 {
        self.sync.get()
    }
    #[inline] pub fn next_launch_pulse (&self) -> usize {
        let sync  = self.sync.get()  as usize;
        let pulse = self.current.pulse.get() as usize;
        if pulse % sync == 0 { pulse } else { (pulse / sync + 1) * sync }
    }
}

impl From<Instant> for Clock {
    fn from (current: Instant) -> Self {
        Self {
            playing: Some(TransportState::Stopped).into(),
            started: None.into(),
            quant:   24.into(),
            sync:    (current.timebase.ppq.get() * 4.).into(),
            current,
        }
    }
}
