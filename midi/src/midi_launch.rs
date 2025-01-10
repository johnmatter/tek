use crate::*;

pub trait HasPlayPhrase: HasClock {
    fn reset (&self) -> bool;
    fn reset_mut (&mut self) -> &mut bool;
    fn play_clip (&self) -> &Option<(Moment, Option<Arc<RwLock<MidiClip>>>)>;
    fn play_clip_mut (&mut self) -> &mut Option<(Moment, Option<Arc<RwLock<MidiClip>>>)>;
    fn next_clip (&self) -> &Option<(Moment, Option<Arc<RwLock<MidiClip>>>)>;
    fn next_clip_mut (&mut self) -> &mut Option<(Moment, Option<Arc<RwLock<MidiClip>>>)>;
    fn pulses_since_start (&self) -> Option<f64> {
        if let Some((started, Some(_))) = self.play_clip().as_ref() {
            let elapsed = self.clock().playhead.pulse.get() - started.pulse.get();
            Some(elapsed)
        } else {
            None
        }
    }
    fn pulses_since_start_looped (&self) -> Option<(f64, f64)> {
        if let Some((started, Some(clip))) = self.play_clip().as_ref() {
            let elapsed = self.clock().playhead.pulse.get() - started.pulse.get();
            let length  = clip.read().unwrap().length.max(1); // prevent div0 on empty clip
            let times   = (elapsed as usize / length) as f64;
            let elapsed = (elapsed as usize % length) as f64;
            Some((times, elapsed))
        } else {
            None
        }
    }
    fn enqueue_next (&mut self, clip: Option<&Arc<RwLock<MidiClip>>>) {
        let start   = self.clock().next_launch_pulse() as f64;
        let instant = Moment::from_pulse(self.clock().timebase(), start);
        *self.next_clip_mut() = Some((instant, clip.cloned()));
        *self.reset_mut() = true;
    }
}
