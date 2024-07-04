use super::*;

/// `JackDevice` factory. Creates JACK `Client`s, performs port registration
/// and activation, and encapsulates a `Device` into a `JackDevice`.
pub struct Jack {
    pub client: Client,
    pub ports:  JackPorts,
}
impl Jack {
    pub fn new (name: &str) -> Usually<Self> {
        let (client, _) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        Ok(Self { client, ports: JackPorts::default() })
    }
    pub fn run <T: Device + Process + Sized + 'static> (
        mut self, state: impl FnOnce(JackPorts)->Box<T>
    )
        -> Usually<JackDevice>
    {
        let mut owned_ports = JackPorts::default();
        std::mem::swap(&mut self.ports, &mut owned_ports);
        let unowned_ports = owned_ports.clone_unowned(&self.client);
        let state = Arc::new(Mutex::new(state(owned_ports) as Box<dyn Device>));
        let client = self.client.activate_async(
            Notifications(Box::new({
                let _state = state.clone();
                move|_event|{
                    // FIXME: this deadlocks
                    //state.lock().unwrap().handle(&event).unwrap();
                }
            }) as Box<dyn Fn(AppEvent) + Send + Sync>),
            ClosureProcessHandler::new(Box::new({
                let state = state.clone();
                move|c: &Client, s: &ProcessScope|{
                    state.lock().unwrap().process(c, s)
                }
            }) as BoxedProcessHandler)
        )?;
        Ok(JackDevice { client, state, ports: unowned_ports })
    }
    pub fn ports_from_lv2 (self, plugin: &::livi::Plugin) -> Usually<Self> {
        let counts = plugin.port_counts();
        let mut jack = self;
        for i in 0..counts.atom_sequence_inputs {
            jack = jack.register_midi_in(&format!("midi-in-{i}"))?
        }
        for i in 0..counts.atom_sequence_outputs {
            jack = jack.register_midi_out(&format!("midi-out-{i}"))?;
        }
        for i in 0..counts.audio_inputs {
            jack = jack.register_audio_in(&format!("audio-in-{i}"))?
        }
        for i in 0..counts.audio_outputs {
            jack = jack.register_audio_out(&format!("audio-out-{i}"))?;
        }
        Ok(jack)
    }
    pub fn register_midi_out (mut self, name: &str) -> Usually<Self> {
        let port = self.client.register_port(name, MidiOut::default())?;
        self.ports.midi_outs.insert(name.to_string(), port);
        Ok(self)
    }
    pub fn register_midi_in (mut self, name: &str) -> Usually<Self> {
        let port = self.client.register_port(name, MidiIn::default())?;
        self.ports.midi_ins.insert(name.to_string(), port);
        Ok(self)
    }
    pub fn register_audio_out (mut self, name: &str) -> Usually<Self> {
        let port = self.client.register_port(name, AudioOut::default())?;
        self.ports.audio_outs.insert(name.to_string(), port);
        Ok(self)
    }
    pub fn register_audio_in (mut self, name: &str) -> Usually<Self> {
        let port = self.client.register_port(name, AudioIn::default())?;
        self.ports.audio_ins.insert(name.to_string(), port);
        Ok(self)
    }
}

