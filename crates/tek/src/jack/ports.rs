use crate::*;

pub trait RegisterPort {
    fn midi_in   (&self, name: &str) -> Usually<Port<MidiIn>>;
    fn midi_out  (&self, name: &str) -> Usually<Port<MidiOut>>;
    fn audio_in  (&self, name: &str) -> Usually<Port<AudioIn>>;
    fn audio_out (&self, name: &str) -> Usually<Port<AudioOut>>;
}

impl RegisterPort for &Arc<RwLock<JackClient>> {
    fn midi_in (&self, name: &str) -> Usually<Port<MidiIn>> {
        Ok(self.read().unwrap().client().register_port(name, MidiIn::default())?)
    }
    fn midi_out (&self, name: &str) -> Usually<Port<MidiOut>> {
        Ok(self.read().unwrap().client().register_port(name, MidiOut::default())?)
    }
    fn audio_out (&self, name: &str) -> Usually<Port<AudioOut>> {
        Ok(self.read().unwrap().client().register_port(name, AudioOut::default())?)
    }
    fn audio_in (&self, name: &str) -> Usually<Port<AudioIn>> {
        Ok(self.read().unwrap().client().register_port(name, AudioIn::default())?)
    }
}

/// Trait for things that may expose JACK ports.
pub trait Ports {
    fn audio_ins(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
    fn audio_outs(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
    fn midi_ins(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
    fn midi_outs(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
}

fn register_ports<T: PortSpec + Copy>(
    client: &Client,
    names: Vec<String>,
    spec: T,
) -> Usually<BTreeMap<String, Port<T>>> {
    names
        .into_iter()
        .try_fold(BTreeMap::new(), |mut ports, name| {
            let port = client.register_port(&name, spec)?;
            ports.insert(name, port);
            Ok(ports)
        })
}

fn query_ports(client: &Client, names: Vec<String>) -> BTreeMap<String, Port<Unowned>> {
    names.into_iter().fold(BTreeMap::new(), |mut ports, name| {
        let port = client.port_by_name(&name).unwrap();
        ports.insert(name, port);
        ports
    })
}
