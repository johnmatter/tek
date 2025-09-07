use crate::*;

mod port_api;       pub use self::port_api::*;
mod port_connect;   pub use self::port_connect::*;
mod port_audio_out; //pub use self::port_audio_out::*;
mod port_audio_in;  //pub use self::port_audio_in::*;
mod port_midi_out;  pub use self::port_midi_out::*;
mod port_midi_in;   pub use self::port_midi_in::*;
pub(crate) use ConnectName::*;
pub(crate) use ConnectScope::*;
pub(crate) use ConnectStatus::*;

#[derive(Debug)] pub struct AudioInput {
    /// Handle to JACK client, for receiving reconnect events.
    jack: Jack<'static>,
    /// Port name
    name: Arc<str>,
    /// Port handle.
    port: Port<AudioIn>,
    /// List of ports to connect to.
    pub connections: Vec<Connect>,
}

#[derive(Debug)] pub struct AudioOutput {
    /// Handle to JACK client, for receiving reconnect events.
    jack: Jack<'static>,
    /// Port name
    name: Arc<str>,
    /// Port handle.
    port: Port<AudioOut>,
    /// List of ports to connect to.
    pub connections: Vec<Connect>,
}

#[derive(Debug)] pub struct MidiInput {
    /// Handle to JACK client, for receiving reconnect events.
    jack: Jack<'static>,
    /// Port name
    name: Arc<str>,
    /// Port handle.
    port: Port<MidiIn>,
    /// List of currently held notes.
    held: Arc<RwLock<[bool;128]>>,
    /// List of ports to connect to.
    pub connections: Vec<Connect>,
}

#[derive(Debug)] pub struct MidiOutput {
    /// Handle to JACK client, for receiving reconnect events.
    jack: Jack<'static>,
    /// Port name
    name: Arc<str>,
    /// Port handle.
    port: Port<MidiOut>,
    /// List of ports to connect to.
    pub connections: Vec<Connect>,
    /// List of currently held notes.
    held: Arc<RwLock<[bool;128]>>,
    /// Buffer
    note_buffer: Vec<u8>,
    /// Buffer
    output_buffer: Vec<Vec<Vec<u8>>>,
}

pub trait RegisterPorts: HasJack<'static> {
    /// Register a MIDI input port.
    fn midi_in (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<MidiInput>;
    /// Register a MIDI output port.
    fn midi_out (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<MidiOutput>;
    /// Register an audio input port.
    fn audio_in (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<AudioInput>;
    /// Register an audio output port.
    fn audio_out (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<AudioOutput>;
}

impl<J: HasJack<'static>> RegisterPorts for J {
    fn midi_in (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<MidiInput> {
        MidiInput::new(self.jack(), name, connect)
    }
    fn midi_out (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<MidiOutput> {
        MidiOutput::new(self.jack(), name, connect)
    }
    fn audio_in (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<AudioInput> {
        AudioInput::new(self.jack(), name, connect)
    }
    fn audio_out (&self, name: &impl AsRef<str>, connect: &[Connect]) -> Usually<AudioOutput> {
        AudioOutput::new(self.jack(), name, connect)
    }
}
