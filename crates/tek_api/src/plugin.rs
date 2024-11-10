use crate::*;

/// A plugin device.
#[derive(Debug)]
pub struct Plugin {
    /// JACK client handle (needs to not be dropped for standalone mode to work).
    pub jack:     Arc<RwLock<JackClient>>,
    pub name:     String,
    pub path:     Option<String>,
    pub plugin:   Option<PluginKind>,
    pub selected: usize,
    pub mapping:  bool,
}
impl Plugin {
    pub fn new_lv2 (
        jack: &Arc<RwLock<JackClient>>,
        name: &str,
        path: &str,
    ) -> Usually<Self> {
        Ok(Self {
            jack:       jack.clone(),
            name:       name.into(),
            path:       Some(String::from(path)),
            plugin:     Some(PluginKind::LV2(LV2Plugin::new(path)?)),
            selected:   0,
            mapping:    false,
        })
    }

    //fn jack_from_lv2 (name: &str, plugin: &::livi::Plugin) -> Usually<Jack> {
        //let counts = plugin.port_counts();
        //let mut jack = Jack::new(name)?;
        //for i in 0..counts.atom_sequence_inputs {
            //jack = jack.midi_in(&format!("midi-in-{i}"))
        //}
        //for i in 0..counts.atom_sequence_outputs {
            //jack = jack.midi_out(&format!("midi-out-{i}"));
        //}
        //for i in 0..counts.audio_inputs {
            //jack = jack.audio_in(&format!("audio-in-{i}"));
        //}
        //for i in 0..counts.audio_outputs {
            //jack = jack.audio_out(&format!("audio-out-{i}"));
        //}
        //Ok(jack)
    //}
}

/// Supported plugin formats.
#[derive(Default)]
pub enum PluginKind {
    #[default] None,
    LV2(LV2Plugin),
    VST2 { instance: ::vst::host::PluginInstance },
    VST3,
}
impl Debug for PluginKind {
    fn fmt (&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(f, "{}", match self {
            Self::None     => "(none)",
            Self::LV2(_)   => "LV2",
            Self::VST2{..} => "VST2",
            Self::VST3     => "VST3",
        })
    }
}

/// A LV2 plugin.
#[derive(Debug)]
pub struct LV2Plugin {
    pub world:        livi::World,
    pub instance:     livi::Instance,
    pub plugin:       livi::Plugin,
    pub features:     Arc<livi::Features>,
    pub port_list:    Vec<livi::Port>,
    pub input_buffer: Vec<livi::event::LV2AtomSequence>,
    pub ui_thread:    Option<JoinHandle<()>>,
}

impl LV2Plugin {
    const INPUT_BUFFER: usize = 1024;
    pub fn new (uri: &str) -> Usually<Self> {
        let world = livi::World::with_load_bundle(&uri);
        let features = world
            .build_features(livi::FeaturesBuilder {
                min_block_length: 1,
                max_block_length: 65536,
            });
        let plugin = world
            .iter_plugins()
            .nth(0)
            .expect(&format!("plugin not found: {uri}"));
        Ok(Self {
            instance: unsafe {
                plugin
                    .instantiate(features.clone(), 48000.0)
                    .expect(&format!("instantiate failed: {uri}"))
            },
            port_list: plugin.ports().collect::<Vec<_>>(),
            input_buffer: Vec::with_capacity(Self::INPUT_BUFFER),
            ui_thread: None,
            world,
            features,
            plugin,
        })
    }
}

impl LV2Plugin {
    pub fn from_edn <'e> (jack: &Arc<RwLock<JackClient>>, args: &[Edn<'e>]) -> Usually<Self> {
        let mut name = String::new();
        let mut path = String::new();
        edn!(edn in args {
            Edn::Map(map) => {
                if let Some(Edn::Str(n)) = map.get(&Edn::Key(":name")) {
                    name = String::from(*n);
                }
                if let Some(Edn::Str(p)) = map.get(&Edn::Key(":path")) {
                    path = String::from(*p);
                }
            },
            _ => panic!("unexpected in lv2 '{name}'"),
        });
        Plugin::new_lv2(jack, &name, &path)
    }
}

impl Audio for LV2Plugin {
    fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        Control::Continue
    }
}

impl Audio for Plugin {
    fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        match self.plugin.as_mut() {
            Some(PluginKind::LV2(LV2Plugin {
                features,
                ref mut instance,
                ref mut input_buffer,
                ..
            })) => {
                let urid = features.midi_urid();
                input_buffer.clear();
                for port in self.ports.midi_ins.values() {
                    let mut atom = ::livi::event::LV2AtomSequence::new(
                        &features,
                        scope.n_frames() as usize
                    );
                    for event in port.iter(scope) {
                        match event.bytes.len() {
                            3 => atom.push_midi_event::<3>(
                                event.time as i64,
                                urid,
                                &event.bytes[0..3]
                            ).unwrap(),
                            _ => {}
                        }
                    }
                    input_buffer.push(atom);
                }
                let mut outputs = vec![];
                for _ in self.ports.midi_outs.iter() {
                    outputs.push(::livi::event::LV2AtomSequence::new(
                        &features,
                        scope.n_frames() as usize
                    ));
                }
                let ports = ::livi::EmptyPortConnections::new()
                    .with_atom_sequence_inputs(
                        input_buffer.iter()
                    )
                    .with_atom_sequence_outputs(
                        outputs.iter_mut()
                    )
                    .with_audio_inputs(
                        self.ports.audio_ins.values().map(|o|o.as_slice(scope))
                    )
                    .with_audio_outputs(
                        self.ports.audio_outs.values_mut().map(|o|o.as_mut_slice(scope))
                    );
                unsafe {
                    instance.run(scope.n_frames() as usize, ports).unwrap()
                };
            },
            _ => {}
        }
        Control::Continue
    }
}
