use crate::prelude::*;
pub struct Track {
    pub name:      String,
    pub sequencer: DynamicDevice<Sequencer>,
    pub chain:     DynamicDevice<Chain>,
}
impl Track {
    pub fn new (
        name:    &str,
        tempo:   &Arc<Timebase>,
        devices: Option<Vec<Box<dyn Device>>>,
        phrases: Option<Vec<Phrase>>,
    ) -> Usually<Self> {
        Ok(Self {
            name:      name.to_string(),
            sequencer: Sequencer::new(&name, tempo, phrases)?,
            chain:     Chain::new(&name, devices)?,
        })
    }
}
impl PortList for Track {
    fn midi_ins (&self) -> Usually<Vec<String>> {
        self.sequencer.midi_ins()
    }
    fn audio_outs (&self) -> Usually<Vec<String>> {
        self.chain.audio_outs()
    }
}
