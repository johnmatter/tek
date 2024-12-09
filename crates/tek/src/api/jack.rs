use crate::*;

pub trait JackApi {
    fn jack (&self) -> &Arc<RwLock<JackClient>>;
}

pub trait HasMidiIns {
    fn midi_ins (&self) -> &Vec<Port<MidiIn>>;
    fn midi_ins_mut (&mut self) -> &mut Vec<Port<MidiIn>>;
    fn has_midi_ins (&self) -> bool {
        self.midi_ins().len() > 0
    }
}

pub trait HasMidiOuts {
    fn midi_outs (&self) -> &Vec<Port<MidiOut>>;
    fn midi_outs_mut (&mut self) -> &mut Vec<Port<MidiOut>>;
    fn midi_note (&mut self) -> &mut Vec<u8>;
    fn has_midi_outs (&self) -> bool {
        self.midi_outs().len() > 0
    }
}
