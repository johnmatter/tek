use crate::*;

pub trait TransportModelApi: JackModelApi + ClockModelApi {
    fn transport (&self) -> &jack::Transport;
    fn metronome (&self) -> bool;
}

impl JackModelApi for TransportModel {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl ClockModelApi for TransportModel {
    fn clock (&self) -> &Arc<Clock> {
        &self.clock
    }
}

impl TransportModelApi for TransportModel {
    fn transport (&self) -> &jack::Transport {
        &self.transport
    }
    fn metronome (&self) -> bool {
        self.metronome
    }
}

pub struct TransportModel {
    jack:      Arc<RwLock<JackClient>>,
    /// Current sample rate, tempo, and PPQ.
    clock:     Arc<Clock>,
    /// JACK transport handle.
    transport: jack::Transport,
    /// Enable metronome?
    metronome: bool,
}

impl Debug for TransportModel {
    fn fmt (&self, f: &mut Formatter<'_>) -> std::result::Result<(), Error> {
        f.debug_struct("transport")
            .field("jack",      &self.jack)
            .field("transport", &"(JACK transport)")
            .field("clock",     &self.clock)
            .field("metronome", &self.metronome)
            .finish()
    }
}

impl TransportModel {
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
