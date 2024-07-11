use crate::{core::*, model::App};

impl App {
    pub fn next_phrase (&mut self) {
        if let Some((track_index, track)) = self.track_mut() {
            let phrases = track.phrases.len();
            if let Some((_, scene)) = self.scene_mut() {
                if let Some(phrase_index) = scene.clips[track_index] {
                    if phrase_index >= phrases - 1 {
                        scene.clips[track_index] = None;
                    } else {
                        scene.clips[track_index] = Some(phrase_index + 1);
                    }
                } else if phrases > 0 {
                    scene.clips[track_index] = Some(0);
                }
            }
        }
    }
    pub fn prev_phrase (&mut self) {
        if let Some((track_index, track)) = self.track_mut() {
            let phrases = track.phrases.len();
            if let Some((_, scene)) = self.scene_mut() {
                if let Some(phrase_index) = scene.clips[track_index] {
                    scene.clips[track_index] = if phrase_index == 0 {
                        None
                    } else {
                        Some(phrase_index - 1)
                    };
                } else if phrases > 0 {
                    scene.clips[track_index] = Some(phrases - 1);
                }
            }
        }
    }
    pub fn phrase (&self) -> Option<&Phrase> {
        let (track_id, track) = self.track()?;
        let (_, scene) = self.scene()?;
        track.phrases.get((*scene.clips.get(track_id)?)?)
    }
    pub fn phrase_mut (&mut self) -> Option<&mut Phrase> {
        let (track_id, _) = self.track()?;
        let (_, scene) = self.scene()?;
        let clip = (*scene.clips.get(track_id)?)?;
        self.track_mut()?.1.phrases.get_mut(clip)
    }
    fn phrase_id (&self) -> Option<usize> {
        let (track_id, _) = self.track()?;
        let (_, scene) = self.scene()?;
        *scene.clips.get(track_id)?
    }
}

/// Define a MIDI phrase.
#[macro_export] macro_rules! phrase {
    ($($t:expr => $msg:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut phrase = BTreeMap::new();
        $(phrase.insert($t, vec![]);)*
        $(phrase.get_mut(&$t).unwrap().push($msg);)*
        phrase
    }}
}

pub type PhraseData = Vec<Vec<MidiMessage>>;

#[derive(Debug)]
pub struct Phrase {
    pub name:   String,
    pub length: usize,
    pub notes:  PhraseData,
    pub looped: Option<(usize, usize)>
}

impl Default for Phrase {
    fn default () -> Self {
        Self::new("", 0, None)
    }
}

impl Phrase {
    pub fn new (name: &str, length: usize, notes: Option<PhraseData>) -> Self {
        Self {
            name:   name.to_string(),
            length,
            notes:  notes.unwrap_or(vec![Vec::with_capacity(16);length]),
            looped: Some((0, length))
        }
    }
    pub fn record_event (&mut self, pulse: usize, message: MidiMessage) {
        if pulse >= self.length {
            panic!("extend phrase first")
        }
        self.notes[pulse].push(message);
    }
    /// Check if a range `start..end` contains MIDI Note On `k`
    pub fn contains_note_on (&self, k: u7, start: usize, end: usize) -> bool {
        //panic!("{:?} {start} {end}", &self);
        for events in self.notes[start.max(0)..end.min(self.notes.len())].iter() {
            for event in events.iter() {
                match event {
                    MidiMessage::NoteOn {key,..} => {
                        if *key == k {
                            return true
                        }
                    }
                    _ => {}
                }
            }
        }
        return false
    }
    /// Write a chunk of MIDI events to an output port.
    pub fn process_out (
        &self,
        output:   &mut MIDIChunk,
        notes_on: &mut [bool;128],
        timebase: &Arc<Timebase>,
        (frame0, frames, _): (usize, usize, f64),
    ) {
        let mut buf = Vec::with_capacity(8);
        for (time, tick) in Ticks(timebase.pulse_per_frame()).between_frames(
            frame0, frame0 + frames
        ) {
            let tick = tick % self.length;
            for message in self.notes[tick].iter() {
                buf.clear();
                let channel = 0.into();
                let message = *message;
                LiveEvent::Midi { channel, message }.write(&mut buf).unwrap();
                output[time as usize].push(buf.clone());
                match message {
                    MidiMessage::NoteOn  { key, .. } => notes_on[key.as_int() as usize] = true,
                    MidiMessage::NoteOff { key, .. } => notes_on[key.as_int() as usize] = false,
                    _ => {}
                }
            }
        }
    }
}
