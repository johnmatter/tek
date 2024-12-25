use crate::*;

pub trait MidiPlaybackApi: HasPlayPhrase + HasClock + HasMidiOuts {

    fn notes_out (&self) -> &Arc<RwLock<[bool;128]>>;

    /// Clear the section of the output buffer that we will be using,
    /// emitting "all notes off" at start of buffer if requested.
    fn clear (
        &mut self, scope: &ProcessScope, out: &mut [Vec<Vec<u8>>], reset: bool
    ) {
        for frame in &mut out[0..scope.n_frames() as usize] {
            frame.clear();
        }
        if reset {
            all_notes_off(out);
        }
    }

    /// Output notes from phrase to MIDI output ports.
    fn play (
        &mut self, scope: &ProcessScope, note_buf: &mut Vec<u8>, out: &mut [Vec<Vec<u8>>]
    ) -> bool {
        let mut next = false;
        // Write MIDI events from currently playing phrase (if any) to MIDI output buffer
        if self.clock().is_rolling() {
            let sample0 = scope.last_frame_time() as usize;
            let samples = scope.n_frames() as usize;
            // If no phrase is playing, prepare for switchover immediately
            next = self.play_phrase().is_none();
            let phrase      = self.play_phrase();
            let started0    = &self.clock().started;
            let timebase    = self.clock().timebase();
            let notes_out   = self.notes_out();
            let next_phrase = self.next_phrase();
            if let Some((started, phrase)) = phrase {
                // First sample to populate. Greater than 0 means that the first
                // pulse of the phrase falls somewhere in the middle of the chunk.
                let sample = started.sample.get() as usize;
                let sample = sample + started0.read().unwrap().as_ref().unwrap().sample.get() as usize;
                let sample = sample0.saturating_sub(sample);
                // Iterator that emits sample (index into output buffer at which to write MIDI event)
                // paired with pulse (index into phrase from which to take the MIDI event) for each
                // sample of the output buffer that corresponds to a MIDI pulse.
                let pulses = timebase.pulses_between_samples(sample, sample + samples);
                // Notes active during current chunk.
                let notes  = &mut notes_out.write().unwrap();
                for (sample, pulse) in pulses {
                    // If a next phrase is enqueued, and we're past the end of the current one,
                    // break the loop here (FIXME count pulse correctly)
                    next = next_phrase.is_some() && if let Some(ref phrase) = phrase {
                        pulse >= phrase.read().unwrap().length
                    } else {
                        true
                    };
                    if next {
                        break
                    }
                    // If there's a currently playing phrase, output notes from it to buffer:
                    if let Some(ref phrase) = phrase {
                        Self::play_pulse(phrase, pulse, sample, note_buf, out, notes)
                    }
                }
            }
        }
        next
    }

    fn play_pulse (
        phrase:   &RwLock<Phrase>,
        pulse:    usize,
        sample:   usize,
        note_buf: &mut Vec<u8>, 
        out:      &mut [Vec<Vec<u8>>],
        notes:    &mut [bool;128]
    ) {
        // Source phrase from which the MIDI events will be taken.
        let phrase = phrase.read().unwrap();
        // Phrase with zero length is not processed
        if phrase.length > 0 {
            // Current pulse index in source phrase
            let pulse = pulse % phrase.length;
            // Output each MIDI event from phrase at appropriate frames of output buffer:
            for message in phrase.notes[pulse].iter() {
                // Clear output buffer for this MIDI event.
                note_buf.clear();
                // TODO: support MIDI channels other than CH1.
                let channel = 0.into();
                // Serialize MIDI event into message buffer.
                LiveEvent::Midi { channel, message: *message }
                    .write(note_buf)
                    .unwrap();
                // Append serialized message to output buffer.
                out[sample].push(note_buf.clone());
                // Update the list of currently held notes.
                update_keys(&mut*notes, &message);
            }
        }
    }

    /// Handle switchover from current to next playing phrase.
    fn switchover (
        &mut self, scope: &ProcessScope, note_buf: &mut Vec<u8>, out: &mut [Vec<Vec<u8>>]
    ) {
        if !self.clock().is_rolling() {
            return
        }
        let sample0 = scope.last_frame_time() as usize;
        //let samples = scope.n_frames() as usize;
        if let Some((start_at, phrase)) = &self.next_phrase() {
            let start  = start_at.sample.get() as usize;
            let sample = self.clock().started.read().unwrap()
                .as_ref().unwrap().sample.get() as usize;
            // If it's time to switch to the next phrase:
            if start <= sample0.saturating_sub(sample) {
                // Samples elapsed since phrase was supposed to start
                let skipped = sample0 - start;
                // Switch over to enqueued phrase
                let started = Moment::from_sample(&self.clock().timebase(), start as f64);
                // Launch enqueued phrase
                *self.play_phrase_mut() = Some((started, phrase.clone()));
                // Unset enqueuement (TODO: where to implement looping?)
                *self.next_phrase_mut() = None
            }
            // TODO fill in remaining ticks of chunk from next phrase.
            // ?? just call self.play(scope) again, since enqueuement is off ???
            self.play(scope, note_buf, out);
            // ?? or must it be with modified scope ??
            // likely not because start time etc
        }
    }

    /// Write a chunk of MIDI data from the output buffer to all assigned output ports.
    fn write (&mut self, scope: &ProcessScope, out: &[Vec<Vec<u8>>]) {
        let samples = scope.n_frames() as usize;
        for port in self.midi_outs_mut().iter_mut() {
            Self::write_port(&mut port.writer(scope), samples, out)
        }
    }

    /// Write a chunk of MIDI data from the output buffer to an output port.
    fn write_port (writer: &mut MidiWriter, samples: usize, out: &[Vec<Vec<u8>>]) {
        for time in 0..samples {
            for event in out[time].iter() {
                writer.write(&RawMidi { time: time as u32, bytes: &event })
                    .expect(&format!("{event:?}"));
            }
        }
    }
}
