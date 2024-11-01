use crate::*;
#[derive(Debug, Default)]
pub struct TransportTime {
    /// Current sample sr, tempo, and PPQ.
    pub timebase: Arc<Timebase>,
    /// Current moment in time
    pub instant:  Instant,
    /// Note quantization factor
    pub quant:    TimeUnit,
    /// Launch quantization factor
    pub sync:     TimeUnit,
    /// Playback state
    pub playing:  RwLock<Option<TransportState>>,
}
impl PulsePosition for TransportTime {
    #[inline] fn pulse (&self) -> &TimeUnit { self.instant.pulse() }
}
impl Quantize for TransportTime {
    #[inline] fn quant (&self) -> &TimeUnit { &self.quant }
}
impl LaunchSync for TransportTime {
    #[inline] fn sync (&self)  -> &TimeUnit { &self.sync }
}
/// Stores and displays time-related state.
pub struct TransportToolbar<E: Engine> {
    _engine: PhantomData<E>,
    /// Current sample rate, tempo, and PPQ.
    pub clock:     Arc<TransportTime>,
    /// Enable metronome?
    pub metronome: bool,
    /// JACK client handle (needs to not be dropped for standalone mode to work).
    pub jack:      Option<Arc<JackClient>>,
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
            clock: match clock {
                Some(clock) => clock.clone(),
                None => {
                    let timebase = Timebase::default();
                    Arc::new(TransportTime {
                        playing:  Some(TransportState::Stopped).into(),
                        quant:    24.into(),
                        sync:     (timebase.ppq().get() * 4.).into(),
                        instant:  Instant::default(),
                        timebase: timebase.into(),
                    })
                }
            }
        }
    }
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
