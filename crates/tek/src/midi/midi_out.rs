use crate::*;

/// Trait for thing that may output MIDI.
pub trait HasMidiOuts {
    fn midi_outs (&self) -> &Vec<Port<MidiOut>>;
    fn midi_outs_mut (&mut self) -> &mut Vec<Port<MidiOut>>;
    fn has_midi_outs (&self) -> bool {
        !self.midi_outs().is_empty()
    }
    /// Buffer for serializing a MIDI event. FIXME rename
    fn midi_note (&mut self) -> &mut Vec<u8>;
}
