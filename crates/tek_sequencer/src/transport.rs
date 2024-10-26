use crate::*;
#[derive(Debug, Default)]
pub struct TransportTime {
    /// Current sample sr, tempo, and PPQ.
    pub timebase: Timebase,
    /// Playback state
    pub playing:  RwLock<Option<TransportState>>,
    /// Current time in samples
    pub sample:   AtomicUsize,
    /// Current time in pulses
    pub pulse:    AtomicUsize,
    /// Current time in microseconds
    pub usecs:    AtomicUsize,
    /// Note quantization factor
    pub quant:    AtomicUsize,
    /// Launch quantization factor
    pub sync:     AtomicUsize,
}
/// Stores and displays time-related state.
pub struct TransportToolbar<E: Engine> {
    _engine: PhantomData<E>,
    /// Current sample rate, tempo, and PPQ.
    pub clock:     Arc<TransportTime>,
    /// Enable metronome?
    pub metronome: bool,
    /// JACK client handle (needs to not be dropped for standalone mode to work).
    pub jack:      Option<JackClient>,
    /// JACK transport handle.
    pub transport: Option<Transport>,
    /// Global sample and usec at which playback started
    pub started:   Option<(usize, usize)>,
    /// Whether the toolbar is focused
    pub focused:   bool,
    /// Which part of the toolbar is focused
    pub focus:     TransportToolbarFocus,
}
/// Which item of the transport toolbar is focused
#[derive(Clone, Copy, PartialEq)]
pub enum TransportToolbarFocus { Bpm, Sync, PlayPause, Clock, Quant, }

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
impl FramePosition<usize> for TransportTime {
    #[inline] fn sample (&self) -> usize { self.sample.load(Ordering::Relaxed) }
    #[inline] fn set_sample (&self, sample: usize) { self.sample.store(sample, Ordering::Relaxed); }
}
impl UsecPosition<usize> for TransportTime {
    #[inline] fn usec (&self) -> usize { self.usecs.load(Ordering::Relaxed) }
    #[inline] fn set_usec (&self, usec: usize) { self.usecs.store(usec, Ordering::Relaxed); }
}
impl PulsePosition<usize> for TransportTime {
    #[inline] fn pulse (&self) -> usize { self.pulse.load(Ordering::Relaxed) }
    #[inline] fn set_pulse (&self, usec: usize) { self.pulse.store(usec, Ordering::Relaxed); }
}
impl Quantize<usize> for TransportTime {
    #[inline] fn quant (&self) -> usize { self.quant.load(Ordering::Relaxed) }
    #[inline] fn set_quant (&self, quant: usize) { self.quant.store(quant, Ordering::Relaxed); }
}
impl LaunchSync<usize> for TransportTime {
    #[inline] fn sync (&self) -> usize { self.sync.load(Ordering::Relaxed) }
    #[inline] fn set_sync (&self, sync: usize) { self.sync.store(sync, Ordering::Relaxed); }
}
impl<E: Engine> TransportToolbar<E> {
    pub fn new (
        clock:     Option<&Arc<TransportTime>>,
        transport: Option<Transport>,
    ) -> Self {
        Self {
            _engine:   Default::default(),
            focused:   false,
            focus:     TransportToolbarFocus::PlayPause,
            metronome: false,
            started:   None,
            jack:      None,
            transport,
            clock: if let Some(clock) = clock {
                clock.clone()
            } else {
                let timebase = Timebase::default();
                Arc::new(TransportTime {
                    playing: Some(TransportState::Stopped).into(),
                    quant:   24.into(),
                    sync:    (timebase.ppq() as usize * 4).into(),
                    sample:  0.into(),
                    pulse:   0.into(),
                    usecs:   0.into(),
                    timebase,
                })
            }
        }
    }
    pub fn bpm   (&self) -> usize { self.clock.bpm() as usize }
    pub fn ppq   (&self) -> usize { self.clock.ppq() as usize }
    pub fn pulse (&self) -> usize { self.clock.samples_to_pulse(self.clock.sample()as f64) as usize }
    pub fn usecs (&self) -> usize { self.clock.samples_to_usec(self.clock.sample() as f64) as usize }
    pub fn quant (&self) -> usize { self.clock.quant() }
    pub fn sync  (&self)  -> usize { self.clock.sync() }
    pub fn toggle_play (&mut self) -> Usually<()> {
        let transport = self.transport.as_ref().unwrap();
        let playing = self.clock.playing.read().unwrap().expect("1st sample has not been processed yet");
        let playing = match playing {
            TransportState::Stopped => {
                transport.start()?;
                Some(TransportState::Starting)
            },
            _ => {
                transport.stop()?;
                transport.locate(0)?;
                Some(TransportState::Stopped)
            },
        };
        *self.clock.playing.write().unwrap() = playing;
        Ok(())
    }
}
impl TransportToolbarFocus {
    pub fn next (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Bpm,
            Self::Bpm       => Self::Quant,
            Self::Quant     => Self::Sync,
            Self::Sync      => Self::Clock,
            Self::Clock     => Self::PlayPause,
        }
    }
    pub fn prev (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Clock,
            Self::Bpm       => Self::PlayPause,
            Self::Quant     => Self::Bpm,
            Self::Sync      => Self::Quant,
            Self::Clock     => Self::Sync,
        }
    }
}
