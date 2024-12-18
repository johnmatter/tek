use crate::*;

pub trait MidiRecordApi: HasClock + HasPlayPhrase + HasMidiIns {
    fn notes_in  (&self) -> &Arc<RwLock<[bool;128]>>;

    fn recording (&self) -> bool;
    fn recording_mut (&mut self) -> &mut bool;
    fn toggle_record (&mut self) {
        *self.recording_mut() = !self.recording();
    }
    fn record (&mut self, scope: &ProcessScope, midi_buf: &mut Vec<Vec<Vec<u8>>>) {
        let sample0 = scope.last_frame_time() as usize;
        // For highlighting keys and note repeat
        let notes_in = self.notes_in().clone();
        if self.clock().is_rolling() {
            if let Some((started, ref phrase)) = self.play_phrase().clone() {
                let start      = started.sample.get() as usize;
                let quant      = self.clock().quant.get();
                let timebase   = self.clock().timebase().clone();
                let monitoring = self.monitoring();
                let recording  = self.recording();
                for input in self.midi_ins_mut().iter() {
                    for (sample, event, bytes) in parse_midi_input(input.iter(scope)) {
                        if let LiveEvent::Midi { message, .. } = event {
                            if monitoring {
                                midi_buf[sample].push(bytes.to_vec())
                            }
                            if recording {
                                if let Some(phrase) = phrase {
                                    let mut phrase = phrase.write().unwrap();
                                    let length = phrase.length;
                                    phrase.record_event({
                                        let sample    = (sample0 + sample - start) as f64;
                                        let pulse     = timebase.samples_to_pulse(sample);
                                        let quantized = (pulse / quant).round() * quant;
                                        let looped    = quantized as usize % length;
                                        looped
                                    }, message);
                                }
                            }
                            update_keys(&mut*notes_in.write().unwrap(), &message);
                        }
                    }
                }
            }
            if let Some((start_at, phrase)) = &self.next_phrase() {
                // TODO switch to next phrase and record into it
            }
        }
    }

    fn monitoring (&self) -> bool;
    fn monitoring_mut (&mut self) -> &mut bool;
    fn toggle_monitor (&mut self) {
        *self.monitoring_mut() = !self.monitoring();
    }
    fn monitor (&mut self, scope: &ProcessScope, midi_buf: &mut Vec<Vec<Vec<u8>>>) {
        // For highlighting keys and note repeat
        let notes_in = self.notes_in().clone();
        for input in self.midi_ins_mut().iter() {
            for (sample, event, bytes) in parse_midi_input(input.iter(scope)) {
                if let LiveEvent::Midi { message, .. } = event {
                    midi_buf[sample].push(bytes.to_vec());
                    update_keys(&mut*notes_in.write().unwrap(), &message);
                }
            }
        }
    }

    fn overdub (&self) -> bool;
    fn overdub_mut (&mut self) -> &mut bool;
    fn toggle_overdub (&mut self) {
        *self.overdub_mut() = !self.overdub();
    }
}
