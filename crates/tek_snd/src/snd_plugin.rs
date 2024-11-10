use crate::*;

pub struct PluginAudio {
    model: Arc<RwLock<Plugin>>
}

impl From<&Arc<RwLock<Plugin>>> for PluginAudio {
    fn from (model: &Arc<RwLock<Plugin>>) -> Self {
        Self { model: model.clone() }
    }
}

impl Audio for PluginAudio {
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
                    input_buffer.push(atom);
                }
                let mut outputs = vec![];
                for _ in self.midi_outs.iter() {
                    outputs.push(::livi::event::LV2AtomSequence::new(
                        &features,
                        scope.n_frames() as usize
                    ));
                }
                let ports = ::livi::EmptyPortConnections::new()
                    .with_atom_sequence_inputs(input_buffer.iter())
                    .with_atom_sequence_outputs(outputs.iter_mut())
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
