use crate::*;

/// Contains state for playing a phrase
pub struct PhrasePlayerModel {
    /// State of clock and playhead
    pub(crate) clock:       ClockModel,
    /// Start time and phrase being played
    pub(crate) play_phrase: Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    pub(crate) next_phrase: Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    pub(crate) monitoring:  bool,
    /// Write input to sequence.
    pub(crate) recording:   bool,
    /// Overdub input to sequence.
    pub(crate) overdub:     bool,
    /// Send all notes off
    pub(crate) reset:       bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    pub midi_ins:           Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    pub midi_outs:          Vec<Port<MidiOut>>,
    /// Notes currently held at input
    pub(crate) notes_in:    Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out:   Arc<RwLock<[bool; 128]>>,
    /// MIDI output buffer
    pub note_buf:           Vec<u8>,
}

impl From<&ClockModel> for PhrasePlayerModel {
    fn from (clock: &ClockModel) -> Self {
        Self {
            clock:       clock.clone(),
            midi_ins:    vec![],
            midi_outs:   vec![],
            note_buf:    vec![0;8],
            reset:       true,
            recording:   false,
            monitoring:  false,
            overdub:     false,
            play_phrase: None,
            next_phrase: None,
            notes_in:    RwLock::new([false;128]).into(),
            notes_out:   RwLock::new([false;128]).into(),
        }
    }
}

impl HasClock for PhrasePlayerModel {
    fn clock (&self) -> &ClockModel {
        &self.clock
    }
}
