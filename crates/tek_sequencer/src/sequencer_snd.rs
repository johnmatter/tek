use crate::*;
impl<E: Engine> Audio for Sequencer<E> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if let Some(ref transport) = self.transport {
            transport.write().unwrap().process(client, scope);
        }
        self.player.process(client, scope);
        Control::Continue
    }
}
impl Audio for PhrasePlayer {
    fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        let has_midi_outputs = self.has_midi_outputs();
        let has_midi_inputs = self.has_midi_inputs();
        if has_midi_outputs {
            // Clear output buffer(s)
            self.clear(scope, false);
            // Write chunk of phrase to output
            self.play(scope);
        }
        if has_midi_inputs {
            if self.recording || self.monitoring {
                // Record and/or monitor input
                self.record(scope)
            } else if has_midi_outputs && self.monitoring {
                // Monitor input to output
                self.monitor(scope)
            }
        }
        // Write to output port(s)
        self.write(scope);
        Control::Continue
    }
}
impl PhrasePlayer {
    fn has_midi_inputs  (&self) -> bool { self.midi_inputs.len()  > 0 }
    fn has_midi_outputs (&self) -> bool { self.midi_outputs.len() > 0 }
    /// Clear the section of the output buffer that we will be using,
    /// emitting "all notes off" at start of buffer if requested.
    fn clear (&mut self, scope: &ProcessScope, force_reset: bool) {
        for frame in &mut self.midi_out_buf[0..scope.n_frames() as usize] {
            frame.clear();
        }
        if self.reset || force_reset {
            all_notes_off(&mut self.midi_out_buf); self.reset = false;
        }
    }
    fn is_rolling (&self) -> bool {
        *self.clock.playing.read().unwrap() == Some(TransportState::Rolling)
    }
    /// Return playing phrase with starting point
    fn playing (&self) -> Option<(usize, Arc<RwLock<Phrase>>)> {
        if let (true, Some((started, Some(ref phrase)))) = (self.is_rolling(), &self.phrase) {
            Some((started.sample().get() as usize, phrase.clone()))
        } else {
            None
        }
    }
    /// Return next phrase with starting point
    fn enqueued (&self) -> Option<(usize, Arc<RwLock<Phrase>>)> {
        if let (true, Some((start_at, Some(ref phrase)))) = (self.is_rolling(), &self.next_phrase) {
            Some((start_at.sample().get() as usize, phrase.clone()))
        } else {
            None
        }
    }
    fn play (&mut self, scope: &ProcessScope) {
        let sample0 = scope.last_frame_time() as usize;
        let samples = scope.n_frames() as usize;
        if let Some((start, ref phrase)) = self.playing() {
            let sample = sample0.saturating_sub(start);
            let ticks = self.clock.timebase().pulses_between_samples(sample, sample + samples);
            phrase.read().map(|phrase|{
                let output   = &mut self.midi_out_buf;
                let notes_on = &mut self.notes_out.write().unwrap();
                let mut buf  = Vec::with_capacity(8);
                for (sample, tick) in ticks {
                    // If a next phrase is enqueued, and we're past the end of the current one,
                    // break the loop here (FIXME count tick correctly)
                    if self.next_phrase.is_some() && tick >= phrase.length { break }
                    // Output events from phrase at appropriate frames of output buffer
                    let tick = tick % phrase.length;
                    for message in phrase.notes[tick].iter() {
                        buf.clear();
                        let channel = 0.into();
                        let message = *message;
                        LiveEvent::Midi { channel, message }.write(&mut buf).unwrap();
                        output[sample].push(buf.clone());
                        update_keys(notes_on, &message);
                    }
                }
            }).unwrap()
        }
        if let Some((start, ref phrase)) = self.enqueued() {
            // TODO switch to next phrase and fill in remaining ticks from it
        }
    }
    fn record (&mut self, scope: &ProcessScope) {
        let sample0 = scope.last_frame_time() as usize;
        if let Some((start, ref phrase)) = self.playing() {
            let quant      = self.clock.quant().get();
            let mut phrase = phrase.write().unwrap();
            let length     = phrase.length;
            // For highlighting keys and note repeat
            let mut notes_in = self.notes_in.write().unwrap();
            // Record from each input
            for input in self.midi_inputs.iter() {
                for (sample, event, bytes) in parse_midi_input(input.iter(scope)) {
                    if let LiveEvent::Midi { message, .. } = event {
                        if self.monitoring {
                            self.midi_out_buf[sample].push(bytes.to_vec())
                        }
                        if self.recording {
                            phrase.record_event({
                                let pulse = self.clock.timebase().samples_to_pulse(
                                    (sample0 + sample - start) as f64
                                );
                                let quantized = (pulse / quant).round() * quant;
                                let looped = quantized as usize % length;
                                looped
                            }, message);
                        }
                        update_keys(&mut notes_in, &message);
                    }
                }
            }
        }
        if let Some((start, ref phrase)) = self.enqueued() {
            // TODO switch to next phrase and record into it
        }
    }
    fn monitor (&mut self, scope: &ProcessScope) {
        let mut notes_in = self.notes_in.write().unwrap();
        for input in self.midi_inputs.iter() {
            for (sample, event, bytes) in parse_midi_input(input.iter(scope)) {
                if let LiveEvent::Midi { message, .. } = event {
                    self.midi_out_buf[sample].push(bytes.to_vec());
                    update_keys(&mut notes_in, &message);
                }
            }
        }
    }
    fn write (&mut self, scope: &ProcessScope) {
        let samples = scope.n_frames() as usize;
        for port in self.midi_outputs.iter_mut() {
            let writer = &mut port.writer(scope);
            let output = &self.midi_out_buf;
            for time in 0..samples {
                for event in output[time].iter() {
                    writer.write(&RawMidi { time: time as u32, bytes: &event })
                        .expect(&format!("{event:?}"));
                }
            }
        }
    }
}
/// Add "all notes off" to the start of a buffer.
pub fn all_notes_off (output: &mut PhraseChunk) {
    let mut buf = vec![];
    let msg = MidiMessage::Controller { controller: 123.into(), value: 0.into() };
    let evt = LiveEvent::Midi { channel: 0.into(), message: msg };
    evt.write(&mut buf).unwrap();
    output[0].push(buf);
}
/// Return boxed iterator of MIDI events
pub fn parse_midi_input (input: MidiIter) -> Box<dyn Iterator<Item=(usize, LiveEvent, &[u8])> + '_> {
    Box::new(input.map(|RawMidi { time, bytes }|(
        time as usize,
        LiveEvent::parse(bytes).unwrap(),
        bytes
    )))
}
/// Update notes_in array
pub fn update_keys (keys: &mut[bool;128], message: &MidiMessage) {
    match message {
        MidiMessage::NoteOn  { key, .. } => { keys[key.as_int() as usize] = true; }
        MidiMessage::NoteOff { key, .. } => { keys[key.as_int() as usize] = false; },
        _ => {}
    }
}
