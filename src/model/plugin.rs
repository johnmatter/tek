use crate::core::*;

pub mod lv2;
pub mod vst2;
pub mod vst3;

use self::lv2::*;

pub struct Plugin {
    pub name:       String,
    pub path:       Option<String>,
    pub plugin:     Option<PluginKind>,
    pub selected:   usize,
    pub mapping:    bool,
    pub midi_ins:   Vec<Port<MidiIn>>,
    pub midi_outs:  Vec<Port<MidiOut>>,
    pub audio_ins:  Vec<Port<AudioIn>>,
    pub audio_outs: Vec<Port<AudioOut>>,
    pub jack:       Client,
}
render!(Plugin = crate::view::plugin::render);
handle!(Plugin = crate::control::plugin::handle);
process!(Plugin = Plugin::process);
ports!(Plugin {
    audio: {
        ins:  |track|Ok(track.audio_ins.iter().collect()),
        outs: |track|Ok(track.audio_outs.iter().collect()),
    }
    midi: {
        ins:  |track|Ok(track.midi_ins.iter().collect()),
        outs: |track|Ok(track.midi_outs.iter().collect()),
    }
});

pub enum PluginKind {
    LV2(LV2Plugin),
    VST2 {
        instance: ::vst::host::PluginInstance
    },
    VST3,
}

impl Plugin {
    /// Load a LV2 plugin.
    pub fn new (name: &str) -> Usually<Self> {
        let (jack, _) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        Ok(Self {
            name:       name.into(),
            path:       None,
            plugin:     None,
            selected:   0,
            mapping:    false,
            midi_ins:   vec![],
            midi_outs:  vec![],
            audio_ins:  vec![],
            audio_outs: vec![],
            jack,
        })
    }
    pub fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        match self.plugin.as_mut() {
            Some(PluginKind::LV2(LV2Plugin { features, ref mut instance, .. })) => {
                let urid = features.midi_urid();
                let mut inputs = vec![];
                for port in self.midi_ins.iter() {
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
                    inputs.push(atom);
                }
                let mut outputs = vec![];
                for _ in self.midi_outs.iter() {
                    outputs.push(::livi::event::LV2AtomSequence::new(
                        &features,
                        scope.n_frames() as usize
                    ));
                }
                let ports = ::livi::EmptyPortConnections::new()
                    .with_atom_sequence_inputs(
                        inputs.iter()
                    )
                    .with_atom_sequence_outputs(
                        outputs.iter_mut()
                    )
                    .with_audio_inputs(
                        self.audio_ins.iter().map(|o|o.as_slice(scope))
                    )
                    .with_audio_outputs(
                        self.audio_outs.iter_mut().map(|o|o.as_mut_slice(scope))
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
