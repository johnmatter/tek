use crate::*;

pub struct Transport {
    pub jack:      Arc<RwLock<JackClient>>,
    /// JACK transport handle.
    pub transport: jack::Transport,
    /// Current sample rate, tempo, and PPQ.
    pub clock:     Arc<Clock>,
    /// Enable metronome?
    pub metronome: bool,
}

impl Debug for Transport {
    fn fmt (&self, f: &mut Formatter<'_>) -> std::result::Result<(), Error> {
        f.debug_struct("transport")
            .field("jack",      &self.jack)
            .field("transport", &"(JACK transport)")
            .field("clock",     &self.clock)
            .field("metronome", &self.metronome)
            .finish()
    }
}

impl Transport {
    pub fn toggle_play (&mut self) -> Usually<()> {
        let playing = self.clock.playing.read().unwrap().expect("1st sample has not been processed yet");
        let playing = match playing {
            TransportState::Stopped => {
                self.transport.start()?;
                Some(TransportState::Starting)
            },
            _ => {
                self.transport.stop()?;
                self.transport.locate(0)?;
                Some(TransportState::Stopped)
            },
        };
        *self.clock.playing.write().unwrap() = playing;
        Ok(())
    }
}
