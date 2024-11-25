use crate::*;

#[derive(Clone)]
pub struct ClockModel {
    /// JACK transport handle.
    pub(crate) transport: Arc<Transport>,
    /// Playback state
    pub(crate) playing:   Arc<RwLock<Option<TransportState>>>,
    /// Global sample and usec at which playback started
    pub(crate) started:   Arc<RwLock<Option<(usize, usize)>>>,
    /// Current moment in time
    pub(crate) current:   Arc<Instant>,
    /// Note quantization factor
    pub(crate) quant:     Arc<Quantize>,
    /// Launch quantization factor
    pub(crate) sync:      Arc<LaunchSync>,
    /// TODO: Enable metronome?
    pub(crate) metronome: bool,
}

impl From<&Arc<Transport>> for ClockModel {
    fn from (transport: &Arc<Transport>) -> Self {
        Self {
            current:   Instant::default().into(),
            playing:   RwLock::new(None).into(),
            quant:     Quantize::default().into(),
            started:   RwLock::new(None).into(),
            sync:      LaunchSync::default().into(),
            transport: transport.clone(),
            metronome: false,
        }
    }
}
