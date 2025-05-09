use crate::*;

#[tengri_proc::expose]
impl Clock {
    fn _todo_provide_u32 (&self) -> u32 {
        todo!()
    }
    fn _todo_provide_opt_u32 (&self) -> Option<u32> {
        todo!()
    }
    fn _todo_provide_f64 (&self) -> f64 {
        todo!()
    }
}

impl<T: HasClock> Command<T> for ClockCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        self.execute(state.clock_mut()) // awesome
    }
}

#[tengri_proc::command(Clock)]
impl ClockCommand {
    fn play (state: &mut Clock, position: Option<u32>) -> Perhaps<Self> {
        state.play_from(position)?;
        Ok(None) // TODO Some(Pause(previousPosition))
    }
    fn pause (state: &mut Clock, position: Option<u32>) -> Perhaps<Self> {
        state.pause_at(position)?;
        Ok(None)
    }
    fn toggle_playback (state: &mut Clock, position: u32) -> Perhaps<Self> {
        if state.is_rolling() {
            state.pause_at(Some(position))?;
        } else {
            state.play_from(Some(position))?;
        }
        Ok(None)
    }
    fn seek_usec (state: &mut Clock, usec: f64) -> Perhaps<Self> {
        state.playhead.update_from_usec(usec);
        Ok(None)
    }
    fn seek_sample (state: &mut Clock, sample: f64) -> Perhaps<Self> {
        state.playhead.update_from_sample(sample);
        Ok(None)
    }
    fn seek_pulse (state: &mut Clock, pulse: f64) -> Perhaps<Self> {
        state.playhead.update_from_pulse(pulse);
        Ok(None)
    }
    fn set_bpm (state: &mut Clock, bpm: f64) -> Perhaps<Self> {
        Ok(Some(Self::SetBpm { bpm: state.timebase().bpm.set(bpm) }))
    }
    fn set_quant (state: &mut Clock, quant: f64) -> Perhaps<Self> {
        Ok(Some(Self::SetQuant { quant: state.quant.set(quant) }))
    }
    fn set_sync (state: &mut Clock, sync: f64) -> Perhaps<Self> {
        Ok(Some(Self::SetSync { sync: state.sync.set(sync) }))
    }
}
