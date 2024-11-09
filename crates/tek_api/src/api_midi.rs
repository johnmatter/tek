use crate::*;
pub(crate) use tek_core::midly::MidiMessage;

/// MIDI message structural
pub type PhraseData = Vec<Vec<MidiMessage>>;

/// A MIDI sequence.
#[derive(Debug, Clone)] pub struct Phrase {
    pub uuid:        uuid::Uuid,
    /// Name of phrase
    pub name:        String,
    /// Temporal resolution in pulses per quarter note
    pub ppq:         usize,
    /// Length of phrase in pulses
    pub length:      usize,
    /// Notes in phrase
    pub notes:       PhraseData,
    /// Whether to loop the phrase or play it once
    pub loop_on:     bool,
    /// Start of loop
    pub loop_start:  usize,
    /// Length of loop
    pub loop_length: usize,
    /// All notes are displayed with minimum length
    pub percussive:  bool,
    /// Identifying color of phrase
    pub color:       ItemColorTriplet,
}
