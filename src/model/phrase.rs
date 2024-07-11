use crate::{core::*, model::App};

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
            notes:  notes.unwrap_or(BTreeMap::new()),
            looped: Some((0, length))
        }
    }
    /// Check if a range `start..end` contains MIDI Note On `k`
    pub fn contains_note_on (&self, k: u7, start: usize, end: usize) -> bool {
        for (_, (_, events)) in self.notes.range(start..end).enumerate() {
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
            if let Some(events) = self.notes.get(&(tick as usize)) {
                for message in events.iter() {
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

    pub fn record_event (&mut self, pulse: usize, message: MidiMessage) {
        let contains = self.notes.contains_key(&pulse);
        if contains {
            self.notes.get_mut(&pulse).unwrap().push(message.clone());
        } else {
            self.notes.insert(pulse, vec![message.clone()]);
        }
    }
}

impl App {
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
    pub fn phrase_id (&self) -> Option<usize> {
        let (track_id, _) = self.track()?;
        let (_, scene) = self.scene()?;
        *scene.clips.get(track_id)?
    }
}
