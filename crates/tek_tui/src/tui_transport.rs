use crate::*;

/// Stores and displays time-related info.
pub struct TransportTui {
    jack:      Arc<RwLock<JackClient>>,
    /// Playback state
    playing:   RwLock<Option<TransportState>>,
    /// Global sample and usec at which playback started
    started:   RwLock<Option<(usize, usize)>>,
    /// Current moment in time
    current:   Instant,
    /// Note quantization factor
    quant:     Quantize,
    /// Launch quantization factor
    sync:      LaunchSync,
    /// JACK transport handle.
    transport: jack::Transport,
    /// Enable metronome?
    metronome: bool,
    focus:     TransportFocus,
    focused:   bool,
    size:      Measure<Tui>,
}

/// Create app state from JACK handle.
impl TryFrom<&Arc<RwLock<JackClient>>> for TransportTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            metronome: false,
            transport: jack.read().unwrap().transport(),
            jack:      jack.clone(),
            focused:   false,
            focus:     TransportFocus::PlayPause,
            size:      Measure::new(),
        })
    }
}

impl std::fmt::Debug for TransportTui {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("transport")
            .field("jack",      &self.jack)
            .field("metronome", &self.metronome)
            .finish()
    }
}
