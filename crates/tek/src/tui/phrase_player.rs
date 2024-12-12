use crate::*;

/// Contains state for playing a phrase
pub struct PhrasePlayerModel {
    /// State of clock and playhead
    pub(crate) clock:       ClockModel,
    /// Start time and phrase being played
    pub(crate) play_phrase: Option<(Moment, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    pub(crate) next_phrase: Option<(Moment, Option<Arc<RwLock<Phrase>>>)>,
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

impl std::fmt::Debug for PhrasePlayerModel {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PhrasePlayerModel")
            .field("clock",       &self.clock)
            .field("play_phrase", &self.play_phrase)
            .field("next_phrase", &self.next_phrase)
            .finish()
    }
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

impl From<(&ClockModel, &Arc<RwLock<Phrase>>)> for PhrasePlayerModel {
    fn from ((clock, phrase): (&ClockModel, &Arc<RwLock<Phrase>>)) -> Self {
        let mut model = Self::from(clock);
        model.play_phrase = Some((Moment::zero(&clock.timebase), Some(phrase.clone())));
        model
    }
}

impl HasClock for PhrasePlayerModel {
    fn clock (&self) -> &ClockModel {
        &self.clock
    }
}

impl HasPlayPhrase for PhrasePlayerModel {
    fn reset (&self) -> bool {
        self.reset
    }
    fn reset_mut (&mut self) -> &mut bool {
        &mut self.reset
    }
    fn play_phrase (&self) -> &Option<(Moment, Option<Arc<RwLock<Phrase>>>)> {
        &self.play_phrase
    }
    fn play_phrase_mut (&mut self) -> &mut Option<(Moment, Option<Arc<RwLock<Phrase>>>)> {
        &mut self.play_phrase
    }
    fn next_phrase (&self) -> &Option<(Moment, Option<Arc<RwLock<Phrase>>>)> {
        &self.next_phrase
    }
    fn next_phrase_mut (&mut self) -> &mut Option<(Moment, Option<Arc<RwLock<Phrase>>>)> {
        &mut self.next_phrase
    }
}

impl HasMidiIns for PhrasePlayerModel {
    fn midi_ins (&self) -> &Vec<Port<jack::MidiIn>> {
        &self.midi_ins
    }
    fn midi_ins_mut (&mut self) -> &mut Vec<Port<jack::MidiIn>> {
        &mut self.midi_ins
    }
}

impl MidiRecordApi for PhrasePlayerModel {
    fn recording (&self) -> bool {
        self.recording
    }
    fn recording_mut (&mut self) -> &mut bool {
        &mut self.recording
    }
    fn monitoring (&self) -> bool {
        self.monitoring
    }
    fn monitoring_mut (&mut self) -> &mut bool {
        &mut self.monitoring
    }
    fn overdub (&self) -> bool {
        self.overdub
    }
    fn overdub_mut (&mut self) -> &mut bool {
        &mut self.overdub
    }
    fn notes_in (&self) -> &Arc<RwLock<[bool; 128]>> {
        &self.notes_in
    }
}

impl HasMidiOuts for PhrasePlayerModel {
    fn midi_outs (&self) -> &Vec<Port<jack::MidiOut>> {
        &self.midi_outs
    }
    fn midi_outs_mut (&mut self) -> &mut Vec<Port<jack::MidiOut>> {
        &mut self.midi_outs
    }
    fn midi_note (&mut self) -> &mut Vec<u8> {
        &mut self.note_buf
    }
}

impl MidiPlaybackApi for PhrasePlayerModel {
    fn notes_out (&self) -> &Arc<RwLock<[bool; 128]>> {
        &self.notes_in
    }
}

impl MidiPlayerApi for PhrasePlayerModel {}
