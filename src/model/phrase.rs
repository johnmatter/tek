use crate::core::*;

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
        notes_on: &mut Vec<bool>,
        timebase: &Arc<Timebase>,
        (frame0, frames, _): (usize, usize, f64),
    ) {
        for (time, tick) in frames_to_ticks(
            timebase.pulse_per_frame(),
            timebase.frame_to_pulse(self.length as f64),
            frame0 as f64,
            (frame0 + frames) as f64,
        ) {
            if let Some(events) = self.notes.get(&(tick as usize)) {
                for message in events.iter() {
                    let mut buf = vec![];
                    let channel = 0.into();
                    let message = *message;
                    match message {
                        MidiMessage::NoteOn  { key, .. } => notes_on[key.as_int() as usize] = true,
                        MidiMessage::NoteOff { key, .. } => notes_on[key.as_int() as usize] = false,
                        _ => {}
                    }
                    LiveEvent::Midi { channel, message }.write(&mut buf).unwrap();
                    output[time as usize].push(buf);
                }
            }
        }
    }
}

fn frames_to_ticks (fpt: f64, repeat: f64, start: f64, end: f64) -> Box<dyn Iterator<Item=(usize, usize)>> {
    let mut ticks       = vec![];
    let mut add_frame   = |frame: f64|{
        let jitter      = frame.rem_euclid(fpt); // ramps
        let next_jitter = (frame + 1.0).rem_euclid(fpt);
        if jitter > next_jitter { // at head of ramp crossing
            let time = frame as usize % (end as usize-start as usize);
            let tick = (frame / fpt) as usize;
            ticks.push((time, tick));
        };
    };
    let start_frame = start % repeat;
    let end_frame   = end   % repeat;
    if start_frame < end_frame {
        frames_to_ticks_1(&mut add_frame, start % repeat, end % repeat);
    } else {
        frames_to_ticks_2(&mut add_frame, start % repeat, end % repeat, repeat);
    }
    Box::new(ticks.into_iter())
}

fn frames_to_ticks_1 (add_frame: &mut impl FnMut(f64), start_frame: f64, end_frame: f64) {
    for frame in start_frame as usize..end_frame as usize {
        add_frame(frame as f64);
    }
}

fn frames_to_ticks_2 (add_frame: &mut impl FnMut(f64), start_frame: f64, end_frame: f64, repeat: f64) {
    let mut frame = start_frame as usize;
    loop {
        add_frame(frame as f64);
        frame = frame + 1;
        if frame >= repeat as usize {
            frame = 0;
            loop {
                add_frame(frame as f64);
                frame = frame + 1;
                if frame >= (end_frame as usize).saturating_sub(1) {
                    break
                }
            }
            break
        }
    }
}

#[macro_export] macro_rules! phrase {
    ($($t:expr => $msg:expr),* $(,)?) => {{
        let mut phrase = BTreeMap::new();
        $(phrase.insert($t, vec![]);)*
        $(phrase.get_mut(&$t).unwrap().push($msg);)*
        phrase
    }}
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_frames_to_ticks () {
        let fpt    = Timebase::default().pulse_per_frame();
        let repeat = 0.0;
        let start  = 0.0;
        let end    = 0.0;
        println!("{:?}", frames_to_ticks(fpt, repeat, start, end).collect::<Vec<_>>()) 
    }

}
