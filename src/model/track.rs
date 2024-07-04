use crate::core::*;
use crate::model::*;

pub struct Track {
    pub name:       String,
    /// Play input through output.
    pub monitoring: bool,
    /// Write input to sequence.
    pub recording:  bool,
    /// Overdub input to sequence.
    pub overdub:    bool,
    /// Map: tick -> MIDI events at tick
    pub phrases:    Vec<Phrase>,
    /// Phrase selector
    pub sequence:   Option<usize>,
    /// Output from current sequence.
    pub midi_out:   Port<MidiOut>,
    /// Red keys on piano roll.
    pub notes_on:   Vec<bool>,
    /// Device chain
    pub devices:    Vec<JackDevice>,
    /// Device selector
    pub device:     usize,
}

impl Track {
    pub fn new (
        name:    &str,
        jack:    &Client,
        phrases: Option<Vec<Phrase>>,
        devices: Option<Vec<JackDevice>>,
    ) -> Usually<Self> {
        Ok(Self {
            name:       name.to_string(),
            midi_out:   jack.register_port(name, MidiOut)?,
            notes_on:   vec![],
            monitoring: false,
            recording:  false,
            overdub:    true,
            sequence:   None,
            phrases:    phrases.unwrap_or_else(||Vec::with_capacity(16)),
            devices:    devices.unwrap_or_else(||Vec::with_capacity(16)),
            device:     0,
        })
    }
    pub fn add_device (
        &mut self, device: JackDevice
    ) -> &mut JackDevice {
        self.devices.push(device);
        let index = self.devices.len() - 1;
        &mut self.devices[index]
    }
    pub fn get_device (&self, i: usize) -> Option<MutexGuard<Box<dyn Device>>> {
        self.devices.get(i).map(|d|d.state.lock().unwrap())
    }
    pub fn device (&self) -> Option<MutexGuard<Box<dyn Device>>> {
        self.get_device(self.device)
    }
    pub fn first_device (&self) -> Option<MutexGuard<Box<dyn Device>>> {
        self.get_device(0)
    }
    pub fn last_device (&self) -> Option<MutexGuard<Box<dyn Device>>> {
        self.get_device(self.devices.len().saturating_sub(1))
    }
    pub fn phrase (&self) -> Option<&Phrase> {
        if let Some(phrase) = self.sequence {
            return self.phrases.get(phrase)
        } else {
            None
        }
    }
    pub fn phrase_mut (&mut self) -> Option<&mut Phrase> {
        if let Some(phrase) = self.sequence {
            return self.phrases.get_mut(phrase)
        } else {
            None
        }
    }
    pub fn add_phrase (
        &mut self, name: &str, length: usize, data: Option<PhraseData>
    ) -> &mut Phrase {
        self.phrases.push(Phrase::new(name, length, data));
        let index = self.phrases.len() - 1;
        &mut self.phrases[index]
    }
}

ports!(Track {
    audio: {
        outs: |_t|Ok(vec![]),
    }
    midi: {
        ins:  |_t|Ok(vec![]),
        outs: |_t|Ok(vec![]),
    }
});
