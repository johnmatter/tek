//! Encapsulate and run [Device]s as [JackDevice]s.
use super::*;

/// `JackDevice` factory. Creates JACK `Client`s, performs port registration
/// and activation, and encapsulates a `Device` into a `JackDevice`.
pub struct Jack {
    pub client:     Client,
    pub midi_ins:   Vec<String>,
    pub audio_ins:  Vec<String>,
    pub midi_outs:  Vec<String>,
    pub audio_outs: Vec<String>,
}
impl Jack {
    pub fn new (name: &str) -> Usually<Self> {
        Ok(Self {
            midi_ins:   vec![],
            audio_ins:  vec![],
            midi_outs:  vec![],
            audio_outs: vec![],
            client:     Client::new(
                name,
                ClientOptions::NO_START_SERVER
            )?.0,
        })
    }
    pub fn run <T: Device + Process + Sized + 'static> (
        self, state: impl FnOnce(JackPorts)->Box<T>
    )
        -> Usually<JackDevice>
    {
        let owned_ports = JackPorts {
            audio_ins:  register_ports(&self.client, self.audio_ins,  AudioIn)?,
            audio_outs: register_ports(&self.client, self.audio_outs, AudioOut)?,
            midi_ins:   register_ports(&self.client, self.midi_ins,   MidiIn)?,
            midi_outs:  register_ports(&self.client, self.midi_outs,  MidiOut)?,
        };
        let midi_outs = owned_ports.midi_outs.values()
            .map(|p|Ok(p.name()?)).collect::<Usually<Vec<_>>>()?;
        let midi_ins = owned_ports.midi_ins.values()
            .map(|p|Ok(p.name()?)).collect::<Usually<Vec<_>>>()?;
        let audio_outs = owned_ports.audio_outs.values()
            .map(|p|Ok(p.name()?)).collect::<Usually<Vec<_>>>()?;
        let audio_ins = owned_ports.audio_ins.values()
            .map(|p|Ok(p.name()?)).collect::<Usually<Vec<_>>>()?;
        let state = Arc::new(RwLock::new(state(owned_ports) as Box<dyn Device>));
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
                    state.write().unwrap().process(c, s)
                }
            }) as BoxedProcessHandler)
        )?;
        Ok(JackDevice {
            ports: UnownedJackPorts {
                audio_ins:  query_ports(&client.as_client(), audio_ins),
                audio_outs: query_ports(&client.as_client(), audio_outs),
                midi_ins:   query_ports(&client.as_client(), midi_ins),
                midi_outs:  query_ports(&client.as_client(), midi_outs),
            },
            client,
            state,
        })
    }
    pub fn ports_from_lv2 (self, plugin: &::livi::Plugin) -> Self {
        let counts = plugin.port_counts();
        let mut jack = self;
        for i in 0..counts.atom_sequence_inputs {
            jack = jack.midi_in(&format!("midi-in-{i}"))
        }
        for i in 0..counts.atom_sequence_outputs {
            jack = jack.midi_out(&format!("midi-out-{i}"));
        }
        for i in 0..counts.audio_inputs {
            jack = jack.audio_in(&format!("audio-in-{i}"));
        }
        for i in 0..counts.audio_outputs {
            jack = jack.audio_out(&format!("audio-out-{i}"));
        }
        jack
    }
    pub fn audio_in (mut self, name: &str) -> Self {
        self.audio_ins.push(name.to_string());
        self
    }
    pub fn audio_out (mut self, name: &str) -> Self {
        self.audio_outs.push(name.to_string());
        self
    }
    pub fn midi_in (mut self, name: &str) -> Self {
        self.midi_ins.push(name.to_string());
        self
    }
    pub fn midi_out (mut self, name: &str) -> Self {
        self.midi_outs.push(name.to_string());
        self
    }
}

fn register_ports <T: PortSpec + Copy> (
    client: &Client, names: Vec<String>, spec: T
) -> Usually<BTreeMap<String, Port<T>>> {
    names.into_iter().try_fold(BTreeMap::new(), |mut ports, name|{
        let port = client.register_port(&name, spec)?;
        ports.insert(name, port);
        Ok(ports)
    })
}

fn query_ports (
    client: &Client, names: Vec<String>
) -> BTreeMap<String, Port<Unowned>> {
    names.into_iter().fold(BTreeMap::new(), |mut ports, name|{
        let port = client.port_by_name(&name).unwrap();
        ports.insert(name, port);
        ports
    })
}
