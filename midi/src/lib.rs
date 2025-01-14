mod midi_clip;   pub use midi_clip::*;
mod midi_launch; pub use midi_launch::*;
mod midi_player; pub use midi_player::*;
mod midi_in;     pub use midi_in::*;
mod midi_out;    pub use midi_out::*;

mod midi_pitch;  pub use midi_pitch::*;
mod midi_range;  pub use midi_range::*;
mod midi_point;  pub use midi_point::*;
mod midi_view;   pub use midi_view::*;

mod midi_pool; pub use midi_pool::*;
mod midi_edit; pub use midi_edit::*;
mod piano_h;   pub use self::piano_h::*;

pub(crate) use ::tek_time::*;
pub(crate) use ::tek_jack::{*, jack::*};
pub(crate) use ::tek_tui::{
    *,
    tek_input::*,
    tek_output::*,
    tek_edn::*,
    crossterm::event::*,
    ratatui::style::{Style, Stylize, Color}
};

pub(crate) use std::sync::{Arc, RwLock, atomic::{AtomicUsize, AtomicBool, Ordering::Relaxed}};
pub(crate) use std::path::PathBuf;
pub(crate) use std::fmt::Debug;

pub use ::midly; pub(crate) use ::midly::{*, num::*, live::*};

pub(crate) const KEYS_EDIT:   &str = include_str!("keys_edit.edn");
pub(crate) const KEYS_POOL:   &str = include_str!("keys_pool.edn");
pub(crate) const KEYS_FILE:   &str = include_str!("keys_pool_file.edn");
pub(crate) const KEYS_LENGTH: &str = include_str!("keys_clip_length.edn");
pub(crate) const KEYS_RENAME: &str = include_str!("keys_clip_rename.edn");

/// Add "all notes off" to the start of a buffer.
pub fn all_notes_off (output: &mut [Vec<Vec<u8>>]) {
    let mut buf = vec![];
    let msg = MidiMessage::Controller { controller: 123.into(), value: 0.into() };
    let evt = LiveEvent::Midi { channel: 0.into(), message: msg };
    evt.write(&mut buf).unwrap();
    output[0].push(buf);
}

/// Return boxed iterator of MIDI events
pub fn parse_midi_input <'a> (input: MidiIter<'a>) -> Box<dyn Iterator<Item=(usize, LiveEvent<'a>, &'a [u8])> + 'a> {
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
