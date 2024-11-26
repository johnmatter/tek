use crate::*;

pub trait HasClock: Send + Sync {
    fn clock (&self) -> &ClockModel;
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClockCommand {
    Play(Option<u32>),
    Pause(Option<u32>),
    SeekUsec(f64),
    SeekSample(f64),
    SeekPulse(f64),
    SetBpm(f64),
    SetQuant(f64),
    SetSync(f64),
}

impl<T: HasClock> Command<T> for ClockCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use ClockCommand::*;
        match self {
            Play(start)        => state.clock().play_from(start)?,
            Pause(pause)       => state.clock().pause_at(pause)?,
            SeekUsec(usec)     => state.clock().current.update_from_usec(usec),
            SeekSample(sample) => state.clock().current.update_from_sample(sample),
            SeekPulse(pulse)   => state.clock().current.update_from_pulse(pulse),
            SetBpm(bpm)        => return Ok(Some(SetBpm(state.clock().timebase().bpm.set(bpm)))),
            SetQuant(quant)    => return Ok(Some(SetQuant(state.clock().quant.set(quant)))),
            SetSync(sync)      => return Ok(Some(SetSync(state.clock().sync.set(sync)))),
        };
        Ok(None)
    }
}

#[derive(Clone)]
pub struct ClockModel {
    /// JACK transport handle.
    pub transport: Arc<Transport>,
    /// Playback state
    pub playing:   Arc<RwLock<Option<TransportState>>>,
    /// Global sample and usec at which playback started
    pub started:   Arc<RwLock<Option<(usize, usize)>>>,
    /// Current moment in time
    pub current:   Arc<Instant>,
    /// Note quantization factor
    pub quant:     Arc<Quantize>,
    /// Launch quantization factor
    pub sync:      Arc<LaunchSync>,
}

impl From<&Arc<Transport>> for ClockModel {
    fn from (transport: &Arc<Transport>) -> Self {
        Self {
            playing:   RwLock::new(None).into(),
            started:   RwLock::new(None).into(),
            current:   Instant::default().into(),
            quant:     Arc::new(24.into()),
            sync:      Arc::new(384.into()),
            transport: transport.clone(),
        }
    }
}

impl std::fmt::Debug for ClockModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("editor")
            .field("playing", &self.playing)
            .field("started", &self.started)
            .field("current", &self.current)
            .field("quant",   &self.quant)
            .field("sync",    &self.sync)
            .finish()
    }
}

impl ClockModel {
    pub fn timebase (&self) -> &Arc<Timebase> {
        &self.current.timebase
    }
    /// Current sample rate
    pub fn sr (&self) -> &SampleRate {
        &self.timebase().sr
    }
    /// Current tempo
    pub fn bpm (&self) -> &BeatsPerMinute {
        &self.timebase().bpm
    }
    /// Current MIDI resolution
    pub fn ppq (&self) -> &PulsesPerQuaver {
        &self.timebase().ppq
    }
    /// Next pulse that matches launch sync (for phrase switchover)
    pub fn next_launch_pulse (&self) -> usize {
        let sync  = self.sync.get() as usize;
        let pulse = self.current.pulse.get() as usize;
        if pulse % sync == 0 {
            pulse
        } else {
            (pulse / sync + 1) * sync
        }
    }
    /// Start playing, optionally seeking to a given location beforehand
    pub fn play_from (&self, start: Option<u32>) -> Usually<()> {
        if let Some(start) = start {
            self.transport.locate(start)?;
        }
        self.transport.start()?;
        self.update_transport_state()
    }
    /// Pause, optionally seeking to a given location afterwards
    pub fn pause_at (&self, pause: Option<u32>) -> Usually<()> {
        self.transport.stop()?;
        if let Some(pause) = pause {
            self.transport.locate(pause)?;
        }
        self.update_transport_state()
    }
    /// Update the state according to JACK transport
    pub fn update_transport_state (&self) -> Usually<()> {
        *self.playing.write().unwrap() = Some(self.transport.query_state()?);
        Ok(())
    }
    /// Is currently paused?
    pub fn is_stopped (&self) -> bool {
        *self.playing.read().unwrap() == Some(TransportState::Stopped)
    }
    /// Is currently playing?
    pub fn is_rolling (&self) -> bool {
        *self.playing.read().unwrap() == Some(TransportState::Rolling)
    }
    //fn toggle_play (&self) -> Usually<()> {
        //let playing = self.playing.read().unwrap().expect("1st sample has not been processed yet");
        //let playing = match playing {
            //TransportState::Stopped => {
                //self.transport.start()?;
                //Some(TransportState::Starting)
            //},
            //_ => {
                //self.transport.stop()?;
                //self.transport.locate(0)?;
                //Some(TransportState::Stopped)
            //},
        //};
        //*self.playing.write().unwrap() = playing;
        //Ok(())
    //}
}

/// Hosts the JACK callback for updating the temporal pointer and playback status.
pub struct ClockAudio<'a, T: HasClock>(pub &'a mut T);

impl<'a, T: HasClock> Audio for ClockAudio<'a, T> {
    #[inline] fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        let state = self.0.clock();
        let times = scope.cycle_times().unwrap();
        let CycleTimes { current_frames, current_usecs, next_usecs: _, period_usecs: _ } = times;
        let _chunk_size = scope.n_frames() as usize;
        let transport = state.transport.query().unwrap();
        state.current.sample.set(transport.pos.frame() as f64);
        let mut playing = state.playing.write().unwrap();
        let mut started = state.started.write().unwrap();
        if *playing != Some(transport.state) {
            match transport.state {
                TransportState::Rolling => {
                    *started = Some((current_frames as usize, current_usecs as usize))
                },
                TransportState::Stopped => {
                    *started = None
                },
                _ => {}
            }
        };
        *playing = Some(transport.state);
        if *playing == Some(TransportState::Stopped) {
            *started = None;
        }
        state.current.update_from_usec(match *started {
            Some((_, usecs)) => current_usecs as f64 - usecs as f64,
            None => 0.
        });
        Control::Continue
    }
}
