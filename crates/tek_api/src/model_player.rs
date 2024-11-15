use crate::*;

#[derive(Debug)]
pub struct MIDIPlayer {
    /// Global timebase
    pub clock:        Arc<Clock>,
    /// Start time and phrase being played
    pub play_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    pub next_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    pub monitoring:   bool,
    /// Write input to sequence.
    pub recording:    bool,
    /// Overdub input to sequence.
    pub overdub:      bool,
    /// Send all notes off
    pub reset:        bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    pub midi_inputs:  Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    pub midi_outputs: Vec<Port<MidiOut>>,
    /// MIDI output buffer
    pub midi_note:    Vec<u8>,
    /// MIDI output buffer
    pub midi_chunk:   Vec<Vec<Vec<u8>>>,
    /// Notes currently held at input
    pub notes_in:     Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub notes_out:    Arc<RwLock<[bool; 128]>>,
}

/// Methods used primarily by the process callback
impl MIDIPlayer {
    pub fn new (
        jack:  &Arc<RwLock<JackClient>>,
        clock: &Arc<Clock>,
        name:  &str
    ) -> Usually<Self> {
        let jack = jack.read().unwrap();
        Ok(Self {
            clock:        clock.clone(),
            phrase:       None,
            next_phrase:  None,
            notes_in:     Arc::new(RwLock::new([false;128])),
            notes_out:    Arc::new(RwLock::new([false;128])),
            monitoring:   false,
            recording:    false,
            overdub:      true,
            reset:        true,
            midi_note:    Vec::with_capacity(8),
            midi_chunk:   vec![Vec::with_capacity(16);16384],
            midi_outputs: vec![
                jack.client().register_port(format!("{name}_out0").as_str(), MidiOut::default())?
            ],
            midi_inputs:  vec![
                jack.client().register_port(format!("{name}_in0").as_str(), MidiIn::default())?
            ],
        })
    }
}
