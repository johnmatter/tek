use crate::*;
#[derive(Clone, PartialEq)]
pub enum TransportCommand {
    FocusNext,
    FocusPrev,
    Play,
    Pause,
    PlayToggle,
    PlayFromStart,
    Increment,
    Decrement,
    FineIncrement,
    FineDecrement,
    SeekUsec(f64),
    SeekSample(f64),
    SeekPulse(f64),
    SetBpm(f64),
    SetQuant(f64),
    SetSync(f64),
}
impl<E: Engine> Command<TransportToolbar<E>> for TransportCommand {
    fn run (&self, state: &mut TransportToolbar<E>) -> Perhaps<Self> {
        match self {
            Self::FocusNext => {
                state.focus.next();
            },
            Self::FocusPrev => {
                state.focus.prev();
            },
            Self::PlayToggle => {
                state.toggle_play()?;
            },
            Self::Increment => {
                match state.focus {
                    TransportToolbarFocus::Bpm => {
                        let bpm = state.clock.timebase().bpm.get();
                        return Self::SetBpm(bpm + 1.0).run(state)
                    },
                    TransportToolbarFocus::Quant => {
                        let quant = state.clock.quant.get() as usize;
                        let quant = next_note_length(quant) as f64;
                        return Self::SetQuant(quant).run(state)
                    },
                    TransportToolbarFocus::Sync => {
                        let sync = state.clock.sync.get() as usize;
                        let sync = next_note_length(sync) as f64;
                        return Self::SetSync(sync + 1.0).run(state)
                    },
                    TransportToolbarFocus::PlayPause => {
                        /*todo seek*/
                    },
                    TransportToolbarFocus::Clock => {
                        /*todo seek*/
                    },
                }
            },
            Self::FineIncrement => {
                match state.focus {
                    TransportToolbarFocus::Bpm => {
                        let bpm = state.clock.timebase().bpm.get();
                        return Self::SetBpm(bpm + 0.001).run(state)
                    },
                    TransportToolbarFocus::Quant => {
                        return Self::Increment.run(state)
                    },
                    TransportToolbarFocus::Sync => {
                        return Self::Increment.run(state)
                    },
                    TransportToolbarFocus::PlayPause => {
                        /*todo seek*/
                    },
                    TransportToolbarFocus::Clock => {
                        /*todo seek*/
                    },
                }
            },
            Self::Decrement => {
                match state.focus {
                    TransportToolbarFocus::Bpm => {
                        let bpm = state.clock.timebase().bpm.get();
                        return Self::SetBpm(bpm - 1.0).run(state)
                    },
                    TransportToolbarFocus::Quant => {
                        let quant = state.clock.quant.get() as usize;
                        let quant = prev_note_length(quant) as f64;
                        return Self::SetQuant(quant).run(state)
                    },
                    TransportToolbarFocus::Sync => {
                        let sync = state.clock.sync.get() as usize;
                        let sync = prev_note_length(sync) as f64;
                        return Self::SetSync(sync).run(state)
                    },
                    TransportToolbarFocus::PlayPause => {
                        /*todo seek*/
                    },
                    TransportToolbarFocus::Clock => {
                        /*todo seek*/
                    },
                }
            },
            Self::FineDecrement => {
                match state.focus {
                    TransportToolbarFocus::Bpm => {
                        let bpm = state.clock.timebase().bpm.get();
                        return Self::SetBpm(bpm - 0.001).run(state)
                    },
                    TransportToolbarFocus::Quant => {
                        return Self::Decrement.run(state)
                    },
                    TransportToolbarFocus::Sync => {
                        return Self::Decrement.run(state)
                    },
                    TransportToolbarFocus::PlayPause => {
                        /*todo seek*/
                    },
                    TransportToolbarFocus::Clock => {
                        /*todo seek*/
                    },
                }
            },
            Self::SeekUsec(usec) => {
                state.clock.current.update_from_usec(*usec);
            },
            Self::SeekSample(sample) => {
                state.clock.current.update_from_sample(*sample);
            },
            Self::SeekPulse(pulse) => {
                state.clock.current.update_from_pulse(*pulse);
            },
            Self::SetBpm(bpm) => {
                let old_bpm = state.clock.timebase().bpm.get();
                state.clock.timebase().bpm.set(*bpm);
                return Ok(Some(Self::SetBpm(old_bpm)))
            },
            Self::SetQuant(quant) => {
                let old_quant = state.clock.quant.get();
                state.clock.quant.set(*quant);
                return Ok(Some(Self::SetQuant(old_quant)))
            },
            Self::SetSync(sync) => {
                let old_sync = state.clock.sync.get();
                state.clock.sync.set(*sync);
                return Ok(Some(Self::SetSync(old_sync)))
            },
            _ => { unimplemented!() }
        }
        Ok(None)
    }
}
