use crate::core::*;

pub struct LV2Plugin {
    pub world:     ::livi::World,
    pub instance:  ::livi::Instance,
    pub plugin:    ::livi::Plugin,
    pub features:  Arc<::livi::Features>,
    pub port_list: Vec<::livi::Port>,
}

impl LV2Plugin {
    pub fn new (uri: &str) -> Usually<Self> {
        // Get 1st plugin at URI
        let world    = ::livi::World::with_load_bundle(&uri);
        let features = ::livi::FeaturesBuilder { min_block_length: 1, max_block_length: 65536 };
        let features = world.build_features(features);
        let mut plugin = None;
        for p in world.iter_plugins() {
            plugin = Some(p);
            break
        }
        let plugin = plugin.unwrap();

        // Instantiate
        Ok(Self {
            world,
            instance: unsafe {
                plugin.instantiate(features.clone(), 48000.0).expect("boop")
            },
            port_list: {
                let mut port_list = vec![];
                for port in plugin.ports() {
                    port_list.push(port);
                }
                port_list
            },
            plugin,
            features,
        })
    }
}

impl super::Plugin {
    pub fn lv2 (name: &str, path: &str) -> Usually<Self> {
        let mut host = Self::new(name)?;
        let plugin = LV2Plugin::new(path)?;
        let client = &host.jack;
        let (midi_ins, midi_outs, audio_ins, audio_outs) = (
            plugin.plugin.port_counts().atom_sequence_inputs,
            plugin.plugin.port_counts().atom_sequence_outputs,
            plugin.plugin.port_counts().audio_inputs,
            plugin.plugin.port_counts().audio_outputs,
        );
        host.midi_ins = {
            let mut ports = vec![];
            for i in 0..midi_ins {
                ports.push(client.register_port(&format!("midi-in-{i}"), MidiIn::default())?)
            }
            ports
        };
        host.midi_outs = {
            let mut ports = vec![];
            for i in 0..midi_outs {
                ports.push(client.register_port(&format!("midi-out-{i}"), MidiOut::default())?)
            }
            ports
        };
        host.audio_ins = {
            let mut ports = vec![];
            for i in 0..audio_ins {
                ports.push(client.register_port(&format!("audio-in-{i}"), AudioIn::default())?)
            }
            ports
        };
        host.audio_outs = {
            let mut ports = vec![];
            for i in 0..audio_outs {
                ports.push(client.register_port(&format!("audio-out-{i}"), AudioOut::default())?)
            }
            ports
        };
        host.plugin = Some(super::PluginKind::LV2(plugin));
        host.path   = Some(String::from(path));
        Ok(host)
    }
}
