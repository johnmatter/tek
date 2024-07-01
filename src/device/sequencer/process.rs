use crate::core::*;
use super::*;

pub fn process (state: &mut Sequencer, _: &Client, scope: &ProcessScope) -> Control {
    // Get currently playing phrase
    if state.sequence.is_none() {
        return Control::Continue
    }
    let phrase = state.phrases.get_mut(state.sequence.unwrap());
    if phrase.is_none() {
        return Control::Continue
    }
    let phrase = phrase.unwrap();
    // Prepare output buffer and transport
    let frame  = scope.last_frame_time() as usize;//transport.pos.frame() as usize;
    let frames = scope.n_frames() as usize;
    let mut output: Vec<Option<Vec<Vec<u8>>>> = vec![None;frames];
    // Check transport state. If starting or stopping, send "all notes off":
    let transport = state.transport.query().unwrap();
    if transport.state != state.playing {
        all_notes_off(&mut output);
    }
    state.playing = transport.state;
    // Play from phrase into output buffer
    if state.playing == TransportState::Rolling {
        phrase.chunk_out(
            &mut output,
            &mut state.notes_on,
            &state.timebase,
            frame,
            frames
        );
    }
    // Play from input to monitor, and record into phrase.
    //let usecs = state.timebase.frame_to_usec(frame);
    //let steps = usecs / state.timebase.usec_per_step(state.time_zoom as usize);
    //let step  = steps % state.steps;
    //let tick  = (step * state.timebase.ppq() / state.time_zoom) as u32;
    phrase.chunk_in(
        state.midi_in.iter(scope),
        &mut state.notes_on,
        Some(&mut output),
        state.recording && state.playing == TransportState::Rolling,
        &state.timebase,
        frame,
    );
    // Write to port from output buffer
    // (containing notes from sequence and/or monitor)
    let mut writer = state.midi_out.writer(scope);
    for time in 0..scope.n_frames() {
        if let Some(Some(frame)) = output.get_mut(time as usize) {
            for event in frame.iter() {
                writer.write(&::jack::RawMidi { time, bytes: &event })
                    .expect(&format!("{event:?}"));
            }
        }
    }
    Control::Continue
}


/// Add "all notes off" to the start of a buffer.
pub fn all_notes_off (output: &mut MIDIChunk) {
    output[0] = Some(vec![]);
    if let Some(Some(frame)) = output.get_mut(0) {
        let mut buf = vec![];
        let msg = MidiMessage::Controller { controller: 123.into(), value: 0.into() };
        let evt = LiveEvent::Midi { channel: 0.into(), message: msg };
        evt.write(&mut buf).unwrap();
        frame.push(buf);
    }
}
