use crate::*;

impl JackApi for SequencerTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl MidiInputApi for SequencerTui {
    fn midi_ins(&self) -> &Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn midi_ins_mut(&self) -> &mut Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn recording(&self) -> bool {
        todo!()
    }
    fn recording_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn monitoring(&self) -> bool {
        todo!()
    }
    fn monitoring_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn overdub(&self) -> bool {
        todo!()
    }
    fn overdub_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn notes_in(&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl MidiOutputApi for SequencerTui {
    fn midi_outs (&self) -> &Vec<Port<jack::MidiOut>> {
        todo!()
    }
    fn midi_outs_mut (&mut self) -> &mut Vec<Port<jack::MidiOut>> {
        todo!()
    }
    fn midi_note (&mut self) -> &mut Vec<u8> {
        todo!()
    }
    fn notes_out (&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl ClockApi for SequencerTui {
    fn timebase (&self) -> &Arc<Timebase> {
        todo!()
    }
    fn quant (&self) -> &Quantize {
        todo!()
    }
    fn sync (&self) -> &LaunchSync {
        todo!()
    }
}

impl PlayheadApi for SequencerTui {
    fn current(&self) -> &Instant {
        todo!()
    }
    fn transport(&self) -> &Transport {
        todo!()
    }
    fn playing(&self) -> &RwLock<Option<TransportState>> {
        todo!()
    }
    fn started(&self) -> &RwLock<Option<(usize, usize)>> {
        todo!()
    }
}

impl PlayerApi for SequencerTui {}
