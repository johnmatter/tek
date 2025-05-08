use crate::*;

provide_num!(u32: |self: Clock| {});
provide!(Option<u32>: |self: Clock| {});
provide!(f64: |self: Clock| {});

impl<T: HasClock> Command<T> for ClockCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        self.execute(state.clock_mut()) // awesome
    }
}

#[tengri_proc::command(Clock)]
impl ClockCommand {
    fn play (self, state: &mut Clock, position: Option<u32>) -> Perhaps<Self> {
        state.play_from(position)?;
        Ok(None) // TODO Some(Pause(previousPosition))
    }
    fn pause (self, state: &mut Clock, position: Option<u32>) -> Perhaps<Self> {
        state.pause_at(position)?;
        Ok(None)
    }
    fn toggle_playback (self, state: &mut Clock, position: Option<u32>) -> Perhaps<Self> {
        if state.is_rolling() {
            state.pause_at(position)?;
        } else {
            state.play_from(position)?;
        }
        Ok(None)
    }
    fn seek_usec (self, state: &mut Clock, usec: f64) -> Perhaps<Self> {
        state.playhead.update_from_usec(usec);
        Ok(None)
    }
    fn seek_sample (self, state: &mut Clock, sample: f64) -> Perhaps<Self> {
        state.playhead.update_from_sample(sample);
        Ok(None)
    }
    fn seek_pulse (self, state: &mut Clock, pulse: f64) -> Perhaps<Self> {
        state.playhead.update_from_pulse(pulse);
        Ok(None)
    }
    fn set_bpm (self, state: &mut Clock, bpm: f64) -> Perhaps<Self> {
        Ok(Some(Self::SetBpm { bpm: state.timebase().bpm.set(bpm) }))
    }
    fn set_quant (self, state: &mut Clock, quant: f64) -> Perhaps<Self> {
        Ok(Some(Self::SetQuant { quant: state.quant.set(quant) }))
    }
    fn set_sync (self, state: &mut Clock, sync: f64) -> Perhaps<Self> {
        Ok(Some(Self::SetSync { sync: state.sync.set(sync) }))
    }
}
