use crate::*;

#[derive(Clone, Debug)]
pub enum ClockCommand {
    SetBpm(f64),
    SetQuant(f64),
    SetSync(f64),
}

impl<T: ClockApi> Command<T> for ClockCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use ClockCommand::*;
        Ok(Some(match self {
            SetBpm(bpm)     => SetBpm(state.timebase().bpm.set(bpm)),
            SetQuant(quant) => SetQuant(state.quant().set(quant)),
            SetSync(sync)   => SetSync(state.sync().set(sync)),
        }))
    }
}

pub trait ClockApi: Send + Sync {
    /// Current moment in time
    fn current (&self) -> &Instant;
    /// Note quantization factor
    fn quant   (&self) -> &Quantize;
    /// Launch quantization factor
    fn sync    (&self) -> &LaunchSync;

    fn timebase (&self) -> &Arc<Timebase> {
        &self.current().timebase
    }
    fn sr (&self) -> &SampleRate {
        &self.timebase().sr
    }
    fn bpm (&self) -> &BeatsPerMinute {
        &self.timebase().bpm
    }
    fn ppq (&self) -> &PulsesPerQuaver {
        &self.timebase().ppq
    }
}
