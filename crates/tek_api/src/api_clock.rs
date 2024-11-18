use crate::*;

#[derive(Clone, Debug, PartialEq)]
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
    /// Temporal resolution in all units
    fn timebase (&self) -> &Arc<Timebase>;
    /// Note quantization factor
    fn quant (&self) -> &Quantize;
    /// Launch quantization factor
    fn sync (&self) -> &LaunchSync;

    fn sr (&self) -> &SampleRate {
        &self.timebase().sr
    }
    fn bpm (&self) -> &BeatsPerMinute {
        &self.timebase().bpm
    }
    fn ppq (&self) -> &PulsesPerQuaver {
        &self.timebase().ppq
    }

    fn next_quant (&self) -> f64 {
        next_note_length(self.quant().get() as usize) as f64
    }
    fn prev_quant (&self) -> f64 {
        prev_note_length(self.quant().get() as usize) as f64
    }
    fn next_sync (&self) -> f64 {
        next_note_length(self.sync().get() as usize) as f64
    }
    fn prev_sync (&self) -> f64 {
        prev_note_length(self.sync().get() as usize) as f64
    }
}
