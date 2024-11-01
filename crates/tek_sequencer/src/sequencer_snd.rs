use crate::*;
/// JACK process callback for sequencer app
impl<E: Engine> Audio for Sequencer<E> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if let Some(ref transport) = self.transport {
            transport.write().unwrap().process(client, scope);
        }
        self.player.process(client, scope);
        Control::Continue
    }
}
/// JACK process callback for a sequencer's phrase player/recorder.
impl Audio for PhrasePlayer {
    fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        let has_midi_outputs = self.has_midi_outputs();
        let has_midi_inputs = self.has_midi_inputs();
        //if has_midi_outputs {
            // Clear output buffer(s)
            self.clear(scope, false);
            // Write chunk of phrase to output
            self.play(scope);
        //}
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
/// Methods used primarily by the process callback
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
    fn enqueued (&self) -> Option<(usize, Option<Arc<RwLock<Phrase>>>)> {
        if let (true, Some((start_at, phrase))) = (self.is_rolling(), &self.next_phrase) {
            Some((start_at.sample().get() as usize, phrase.clone()))
        } else {
            None
        }
    }
    fn play (&mut self, scope: &ProcessScope) {
        let sample0 = scope.last_frame_time() as usize;
        let samples = scope.n_frames() as usize;
        let mut next = false;
        // Write MIDI events from currently playing phrase (if any) to MIDI output buffer
        if let Some((start, ref phrase)) = self.playing() {
            // First sample to populate. Greater than 0 means that the first
            // pulse of the phrase falls somewhere in the middle of the chunk.
            let sample = sample0.saturating_sub(start);
            // Iterator that emits sample (index into output buffer at which to write MIDI event)
            // paired with pulse (index into phrase from which to take the MIDI event) for each
            // sample of the output buffer that corresponds to a MIDI pulse.
            let pulses = self.clock.timebase().pulses_between_samples(sample, sample + samples);
            // MIDI output buffer that will be copied to the JACK MIDI output ports.
            let output = &mut self.midi_out_buf;
            // Buffer for bytes of a MIDI event.
            let mut mm = Vec::with_capacity(8);
            // Source phrase from which the MIDI events will be taken.
            let phrase = phrase.read().unwrap();
            // Notes active during current chunk.
            let notes  = &mut self.notes_out.write().unwrap();
            for (sample, pulse) in pulses {
                // If a next phrase is enqueued, and we're past the end of the current one,
                // break the loop here (FIXME count pulse correctly)
                if self.next_phrase.is_some() && pulse >= phrase.length {
                    next = true;
                    break
                }
                let pulse = pulse % phrase.length;
                // Output each MIDI event from phrase at appropriate frames of output buffer:
                for message in phrase.notes[pulse].iter() {
                    // Clear output buffer for this MIDI event.
                    mm.clear();
                    // TODO: support MIDI channels other than CH1.
                    let channel = 0.into();
                    // Serialize MIDI event into message buffer.
                    LiveEvent::Midi { channel, message: *message }.write(&mut mm).unwrap();
                    // Append serialized message to output buffer.
                    output[sample].push(mm.clone());
                    // Update the list of currently held notes.
                    update_keys(notes, &message);
                }
            }
        }
        // If it's time for the next enqueued phrase, handle it here:
        if next {
            if let Some((start, phrase)) = self.enqueued() {
                // If it's time to switch to the next phrase:
                if start <= sample0 {
                    // Samples elapsed since phrase was supposed to start
                    let skipped = sample0 - start;
                    // Switch over to enqueued phrase
                    let started = Instant::from_sample(&self.clock.timebase(), start as f64);
                    self.phrase = Some((started, phrase));
                    // Unset enqueuement (TODO: where to implement looping?)
                    self.next_phrase = None
                }
                // TODO fill in remaining ticks of chunk from next phrase. 
                // ?? just call self.play(scope) again, since enqueuement is off ???
            }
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
                                let sample    = (sample0 + sample - start) as f64;
                                let pulse     = self.clock.timebase().samples_to_pulse(sample);
                                let quantized = (pulse / quant).round() * quant;
                                let looped    = quantized as usize % length;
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
