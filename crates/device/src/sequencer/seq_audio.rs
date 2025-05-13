use crate::*;

/// Hosts the JACK callback for a single MIDI sequencer
pub struct PlayerAudio<'a, T: MidiSequencer>(
    /// Player
    pub &'a mut T,
    /// Note buffer
    pub &'a mut Vec<u8>,
    /// Note chunk buffer
    pub &'a mut Vec<Vec<Vec<u8>>>,
);

/// JACK process callback for a sequencer's clip sequencer/recorder.
impl<T: MidiSequencer> Audio for PlayerAudio<'_, T> {
    fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        let model    = &mut self.0;
        let note_buf = &mut self.1;
        let midi_buf = &mut self.2;
        // Clear output buffer(s)
        model.clear(scope, midi_buf, false);
        // Write chunk of clip to output, handle switchover
        if model.play(scope, note_buf, midi_buf) {
            model.switchover(scope, note_buf, midi_buf);
        }
        if !model.midi_ins().is_empty() {
            if model.recording() || model.monitoring() {
                // Record and/or monitor input
                model.record(scope, midi_buf)
            } else if model.midi_outs().is_empty() && model.monitoring() {
                // Monitor input to output
                model.monitor(scope, midi_buf)
            }
        }
        // Write to output port(s)
        model.write(scope, midi_buf);
        Control::Continue
    }
}

pub trait MidiSequencer: MidiRecorder + MidiPlayer + Send + Sync {}

impl MidiSequencer for Sequencer {}

pub trait MidiRecorder: HasClock + HasPlayClip + HasMidiIns {
    fn notes_in (&self) -> &Arc<RwLock<[bool;128]>>;

    fn recording (&self) -> bool;

    fn recording_mut (&mut self) -> &mut bool;

    fn toggle_record (&mut self) {
        *self.recording_mut() = !self.recording();
    }

    fn monitoring (&self) -> bool;

    fn monitoring_mut (&mut self) -> &mut bool;

    fn toggle_monitor (&mut self) {
        *self.monitoring_mut() = !self.monitoring();
    }

    fn overdub (&self) -> bool;

    fn overdub_mut (&mut self) -> &mut bool;

    fn toggle_overdub (&mut self) {
        *self.overdub_mut() = !self.overdub();
    }

    fn monitor (&mut self, scope: &ProcessScope, midi_buf: &mut Vec<Vec<Vec<u8>>>) {
        // For highlighting keys and note repeat
        let notes_in = self.notes_in().clone();
        let monitoring = self.monitoring();
        for input in self.midi_ins_mut().iter() {
            for (sample, event, bytes) in parse_midi_input(input.port().iter(scope)) {
                if let LiveEvent::Midi { message, .. } = event {
                    if monitoring {
                        midi_buf[sample].push(bytes.to_vec());
                    }
                    // FIXME: don't lock on every event!
                    update_keys(&mut notes_in.write().unwrap(), &message);
                }
            }
        }
    }

    fn record (&mut self, scope: &ProcessScope, midi_buf: &mut Vec<Vec<Vec<u8>>>) {
        if self.monitoring() {
            self.monitor(scope, midi_buf);
        }
        if !self.clock().is_rolling() {
            return
        }
        if let Some((started, ref clip)) = self.play_clip().clone() {
            self.record_clip(scope, started, clip, midi_buf);
        }
        if let Some((_start_at, _clip)) = &self.next_clip() {
            self.record_next();
        }
    }

    fn record_clip (
        &mut self,
        scope:     &ProcessScope,
        started:   Moment,
        clip:      &Option<Arc<RwLock<MidiClip>>>,
        _midi_buf: &mut Vec<Vec<Vec<u8>>>
    ) {
        if let Some(clip) = clip {
            let sample0    = scope.last_frame_time() as usize;
            let start      = started.sample.get() as usize;
            let _recording = self.recording();
            let timebase   = self.clock().timebase().clone();
            let quant      = self.clock().quant.get();
            let mut clip = clip.write().unwrap();
            let length     = clip.length;
            for input in self.midi_ins_mut().iter() {
                for (sample, event, _bytes) in parse_midi_input(input.port().iter(scope)) {
                    if let LiveEvent::Midi { message, .. } = event {
                        clip.record_event({
                            let sample    = (sample0 + sample - start) as f64;
                            let pulse     = timebase.samples_to_pulse(sample);
                            let quantized = (pulse / quant).round() * quant;
                            quantized as usize % length
                        }, message);
                    }
                }
            }
        }
    }

    fn record_next (&mut self) {
        // TODO switch to next clip and record into it
    }

}

pub trait MidiPlayer: HasPlayClip + HasClock + HasMidiOuts {

    fn notes_out (&self) -> &Arc<RwLock<[bool;128]>>;

    /// Clear the section of the output buffer that we will be using,
    /// emitting "all notes off" at start of buffer if requested.
    fn clear (
        &mut self, scope: &ProcessScope, out: &mut [Vec<Vec<u8>>], reset: bool
    ) {
        let n_frames = (scope.n_frames() as usize).min(out.len());
        for frame in &mut out[0..n_frames] {
            frame.clear();
        }
        if reset {
            all_notes_off(out);
        }
    }

    /// Output notes from clip to MIDI output ports.
    fn play (
        &mut self, scope: &ProcessScope, note_buf: &mut Vec<u8>, out: &mut [Vec<Vec<u8>>]
    ) -> bool {
        if !self.clock().is_rolling() {
            return false
        }
        // If a clip is playing, write a chunk of MIDI events from it to the output buffer.
        // If no clip is playing, prepare for switchover immediately.
        if let Some((started, clip)) = self.play_clip() {
            self.play_chunk(scope, note_buf, out, started, clip)
        } else {
            true
        }
    }

    fn play_chunk (
        &self,
        scope:    &ProcessScope,
        note_buf: &mut Vec<u8>,
        out:      &mut [Vec<Vec<u8>>],
        started:  &Moment,
        clip:     &Option<Arc<RwLock<MidiClip>>>
    ) -> bool {
        // Index of first sample to populate.
        let offset = self.get_sample_offset(scope, started);
        // Notes active during current chunk.
        let notes  = &mut self.notes_out().write().unwrap();
        // Length of clip.
        let length = clip.as_ref().map_or(0, |p|p.read().unwrap().length);
        // Write MIDI events from clip at sample offsets corresponding to pulses.
        for (sample, pulse) in self.get_pulses(scope, offset) {
            // If a next clip is enqueued, and we're past the end of the current one,
            // break the loop here (FIXME count pulse correctly)
            let past_end = if clip.is_some() { pulse >= length } else { true };
            // Is it time for switchover?
            if self.next_clip().is_some() && past_end {
                return true
            }
            // If there's a currently playing clip, output notes from it to buffer:
            if let Some(ref clip) = clip {
                Self::play_pulse(clip, pulse, sample, note_buf, out, notes)
            }
        }
        false
    }

    /// Get index of first sample to populate.
    ///
    /// Greater than 0 means that the first pulse of the clip
    /// falls somewhere in the middle of the chunk.
    fn get_sample_offset (&self, scope: &ProcessScope, started: &Moment) -> usize{
        (scope.last_frame_time() as usize).saturating_sub(
            started.sample.get() as usize +
            self.clock().started.read().unwrap().as_ref().unwrap().sample.get() as usize
        )
    }

    // Get iterator that emits sample paired with pulse.
    //
    // * Sample: index into output buffer at which to write MIDI event
    // * Pulse: index into clip from which to take the MIDI event
    //
    // Emitted for each sample of the output buffer that corresponds to a MIDI pulse.
    fn get_pulses (&self, scope: &ProcessScope, offset: usize) -> TicksIterator {
        self.clock().timebase().pulses_between_samples(
            offset, offset + scope.n_frames() as usize)
    }

    /// Handle switchover from current to next playing clip.
    fn switchover (
        &mut self, scope: &ProcessScope, note_buf: &mut Vec<u8>, out: &mut [Vec<Vec<u8>>]
    ) {
        if !self.clock().is_rolling() {
            return
        }
        let sample0 = scope.last_frame_time() as usize;
        //let samples = scope.n_frames() as usize;
        if let Some((start_at, clip)) = &self.next_clip() {
            let start  = start_at.sample.get() as usize;
            let sample = self.clock().started.read().unwrap()
                .as_ref().unwrap().sample.get() as usize;
            // If it's time to switch to the next clip:
            if start <= sample0.saturating_sub(sample) {
                // Samples elapsed since clip was supposed to start
                let _skipped = sample0 - start;
                // Switch over to enqueued clip
                let started = Moment::from_sample(self.clock().timebase(), start as f64);
                // Launch enqueued clip
                *self.play_clip_mut() = Some((started, clip.clone()));
                // Unset enqueuement (TODO: where to implement looping?)
                *self.next_clip_mut() = None;
                // Fill in remaining ticks of chunk from next clip.
                self.play(scope, note_buf, out);
            }
        }
    }

    fn play_pulse (
        clip:   &RwLock<MidiClip>,
        pulse:    usize,
        sample:   usize,
        note_buf: &mut Vec<u8>,
        out:      &mut [Vec<Vec<u8>>],
        notes:    &mut [bool;128]
    ) {
        // Source clip from which the MIDI events will be taken.
        let clip = clip.read().unwrap();
        // Clip with zero length is not processed
        if clip.length > 0 {
            // Current pulse index in source clip
            let pulse = pulse % clip.length;
            // Output each MIDI event from clip at appropriate frames of output buffer:
            for message in clip.notes[pulse].iter() {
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
                update_keys(&mut*notes, message);
            }
        }
    }

    /// Write a chunk of MIDI data from the output buffer to all assigned output ports.
    fn write (&mut self, scope: &ProcessScope, out: &[Vec<Vec<u8>>]) {
        let samples = scope.n_frames() as usize;
        for port in self.midi_outs_mut().iter_mut() {
            Self::write_port(&mut port.port_mut().writer(scope), samples, out)
        }
    }

    /// Write a chunk of MIDI data from the output buffer to an output port.
    fn write_port (writer: &mut MidiWriter, samples: usize, out: &[Vec<Vec<u8>>]) {
        for (time, events) in out.iter().enumerate().take(samples) {
            for bytes in events.iter() {
                writer.write(&RawMidi { time: time as u32, bytes }).unwrap_or_else(|_|{
                    panic!("Failed to write MIDI data: {bytes:?}");
                });
            }
        }
    }
}
