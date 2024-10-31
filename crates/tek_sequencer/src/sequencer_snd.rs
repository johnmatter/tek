use crate::*;
impl<E: Engine> Audio for Sequencer<E> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if let Some(ref transport) = self.transport {
            transport.write().unwrap().process(client, scope);
        }
        Control::Continue
    }
}
impl<E: Engine> PhrasePlayer<E> {
    pub fn process (
        &mut self,
        scope: &ProcessScope,
        (frame0, frames): (usize, usize),
        (_usec0, _usecs): (usize, usize),
        period: f64,
    ) {
        let has_midi_outputs = self.has_midi_outputs();
        if has_midi_outputs {
            self.clear_midi_out_buf(frames);
            self.reset_midi_out_buf(false /* FIXME where did force-reset come from? */);
        }
        let has_midi_inputs = self.has_midi_inputs();
        let quant = self.clock.quant();
        if let Some((start_frame, phrase)) = self.playing_phrase() {
            phrase.read().map(|phrase|{
                if has_midi_outputs {
                    phrase.process_out(
                        &mut self.midi_out_buf, &mut self.notes_out.write().unwrap(),
                        &self.clock.timebase, (frame0.saturating_sub(start_frame), frames, period)
                    );
                }
            }).unwrap();
            let mut phrase = phrase.write().unwrap();
            let length = phrase.length;
            // Monitor and record input
            if has_midi_inputs && (self.recording || self.monitoring) {
                // For highlighting keys and note repeat
                let mut notes_in = self.notes_in.write().unwrap();
                // Record from each input
                for input in self.midi_inputs.iter() {
                    for (frame, event, bytes) in parse_midi_input(input.iter(scope)) {
                        if let LiveEvent::Midi { message, .. } = event {
                            if self.monitoring {
                                self.midi_out_buf[frame].push(bytes.to_vec())
                            }
                            if self.recording {
                                phrase.record_event({
                                    let pulse = self.clock.timebase.samples_to_pulse(
                                        (frame0 + frame - start_frame) as f64
                                    );
                                    let quantized = (
                                        pulse / quant as f64
                                    ).round() as usize * quant;
                                    let looped = quantized % length;
                                    looped
                                }, message);
                            }
                            update_keys(&mut notes_in, &message);
                        }
                    }
                }
            }
        } else if has_midi_inputs && has_midi_outputs && self.monitoring {
            let mut notes_in = self.notes_in.write().unwrap();
            for input in self.midi_inputs.iter() {
                // Monitor each input
                for (frame, event, bytes) in parse_midi_input(input.iter(scope)) {
                    if let LiveEvent::Midi { message, .. } = event {
                        self.midi_out_buf[frame].push(bytes.to_vec());
                        update_keys(&mut notes_in, &message);
                    }
                }
            }
        }

        for port in self.midi_outputs.iter_mut() {
            let writer = &mut port.writer(scope);
            let output = &self.midi_out_buf;
            for time in 0..frames {
                for event in output[time].iter() {
                    writer.write(&RawMidi { time: time as u32, bytes: &event })
                        .expect(&format!("{event:?}"));
                }
            }
        }
    }
    pub fn has_midi_inputs  (&self) -> bool { self.midi_inputs.len()  > 0 }
    pub fn has_midi_outputs (&self) -> bool { self.midi_outputs.len() > 0 }
    /// Clear the section of the output buffer that we will be using
    pub fn clear_midi_out_buf (&mut self, frames: usize) {
        for frame in &mut self.midi_out_buf[0..frames] { frame.clear(); }
    }
    /// Emit "all notes off" at start of buffer if requested
    pub fn reset_midi_out_buf (&mut self, force_reset: bool) {
        if self.reset {
            all_notes_off(&mut self.midi_out_buf);
            self.reset = false;
        } else if force_reset {
            all_notes_off(&mut self.midi_out_buf);
        }
    }
}
impl Phrase {
    /// Write a chunk of MIDI events to an output port.
    pub fn process_out (
        &self,
        output:   &mut PhraseChunk,
        notes_on: &mut [bool;128],
        timebase: &Timebase,
        (frame0, frames, _): (usize, usize, f64),
    ) {
        let mut buf = Vec::with_capacity(8);
        let ticks = Ticks(timebase.pulses_per_sample()).between_samples(frame0, frame0 + frames);
        for (time, tick) in ticks {
            let tick = tick % self.length;
            for message in self.notes[tick].iter() {
                buf.clear();
                let channel = 0.into();
                let message = *message;
                LiveEvent::Midi { channel, message }.write(&mut buf).unwrap();
                output[time as usize].push(buf.clone());
                update_keys(notes_on, &message);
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
