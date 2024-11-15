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

impl ClockApi for Clock {
    fn quant (&self) -> &Quantize {
        &self.quant
    }
    fn sync (&self) -> &LaunchSync {
        &self.sync
    }
    fn current (&self) -> &Instant {
        &self.current
    }
}

impl PlayheadApi for Clock {
    fn playing (&self) -> &RwLock<Option<TransportState>> {
        &self.playing
    }
    /// Global sample and usec at which playback started
    fn started (&self) -> &RwLock<Option<(usize, usize)>> {
        &self.started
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
