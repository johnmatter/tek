use crate::prelude::*;

mod lv2;
mod vst2;
mod vst3;

pub struct Plugin {
    name:     String,
    input:    ::jack::Port<::jack::MidiIn>,
    outputs:  [::jack::Port<::jack::AudioOut>;2],
    path:     String,
    plugin:   Option<PluginKind>,
    offset:   usize,
    selected: usize,
    midi_map_enable: bool,
}

enum PluginKind {
    LV2 {
        world:    ::livi::World,
        features: Arc<::livi::Features>,
        input:    ::livi::event::LV2AtomSequence,
        portList: Vec<::livi::Port>,
        instance: ::livi::Instance,
        outputs:  [Vec<f32>;2],
    },
    VST2 {
        instance: ::vst::host::PluginInstance
    },
    VST3,
}

const HELM: &'static str = "file:///nix/store/ij3sz7nqg5l7v2dygdvzy3w6cj62bd6r-helm-0.9.0/lib/lv2/helm.lv2";

impl Plugin {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        let (client, _status) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        DynamicDevice::new(render, handle, Self::process, Self {
            name:     name.into(),
            input:    client.register_port("in", MidiIn::default())?,
            outputs:  [
                client.register_port("outL", AudioOut::default())?,
                client.register_port("outR", AudioOut::default())?,
            ],
            path:     HELM.into(),
            plugin:   Some(self::lv2::plug_in(HELM)?),
            offset:   0,
            selected: 0,
            midi_map_enable: false
        }).activate(client)
    }

    pub fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        match self.plugin.as_mut() {
            Some(PluginKind::LV2 {
                features, input, ref mut instance, ..
            }) => {
                let mut input = ::livi::event::LV2AtomSequence::new(
                    &features, scope.n_frames() as usize
                );
                let urid = features.midi_urid();
                for event in self.input.iter(scope) {
                    match event.bytes.len() {
                        3 => input.push_midi_event::<3>(
                            event.time as i64,
                            urid,
                            &event.bytes[0..3]
                        ).unwrap(),
                        _ => {}
                    }
                }
                let ports = ::livi::EmptyPortConnections::new()
                    .with_atom_sequence_inputs(
                        std::iter::once(&input)
                    )
                    .with_audio_outputs(
                        self.outputs.iter_mut().map(|o|o.as_mut_slice(scope)),
                    );
                unsafe {
                    instance.run(
                        scope.n_frames() as usize,
                        ports
                    ).unwrap()
                };
            },
            _ => {}
        }
        Control::Continue
    }
}

impl ::vst::host::Host for Plugin {}

pub fn render (state: &Plugin, buf: &mut Buffer, area: Rect)
    -> Usually<Rect>
{
    let Rect { x, y, width, height } = area;
    let height = height.saturating_sub(3);
    let style  = Style::default().gray();
    let mut width = 40u16;
    match &state.plugin {
        Some(PluginKind::LV2 { portList, instance, .. }) => {
            for i in 0..height - 4 {
                let port  = &portList[i as usize];
                let label = &format!("C·· M·· {:25} = {:03}", port.name, port.default_value);
                width = width.max(label.len() as u16);
                label.blit(buf, x + 2, y + 3 + i as u16, None);
            }
            draw_box(buf, Rect { x, y, width, height });
        },
        _ => {
            buf.set_string(x + 1, y + 3, &format!(" Parameter 1                      0.0"), style);
            buf.set_string(x + 1, y + 4, &format!(" Parameter 2                      0.0"), style);
            buf.set_string(x + 1, y + 5, &format!(" Parameter 3                      0.0"), style);
            buf.set_string(x + 1, y + 6, &format!(" Parameter 4                      0.0"), style);
        }
    };
    draw_header(state, buf, area.x, area.y, width);
    Ok(Rect { width, ..area })
}

fn draw_header (state: &Plugin, buf: &mut Buffer, x: u16, y: u16, w: u16) -> Usually<Rect> {
    let style = Style::default().gray();
    buf.set_string(x + 1,  y + 1,
        &format!(" {}", state.name), style.white().bold());
    buf.set_string(x + 13, y + 1,
        &format!("│ {}...", &HELM[..(w as usize - 20).min(HELM.len())]), style.not_dim());
    buf.set_string(x + 0,  y + 2,
        &format!("├{}┤", "-".repeat(w as usize - 2)), style.dim());
    Ok(Rect { x, y, width: w, height: 3 })
}

pub fn handle (s: &mut Plugin, event: &AppEvent) -> Usually<bool> {
    handle_keymap(s, event, keymap!(Plugin {
        [Up,   NONE, "cursor_up",   "move cursor up",
            |s: &mut Plugin|{
                s.selected = s.selected.saturating_sub(1);
                if s.selected < s.offset {
                    s.offset = s.selected;
                }
                Ok(true)
            }],
        [Down, NONE, "cursor_down", "move cursor down",
            |s: &mut Plugin|{
                s.selected = s.selected + 1;
                if s.selected >= s.offset + 19 {
                    s.offset = s.offset + 1;
                }
                Ok(true)
            }],
        [Char('m'), NONE, "toggle_midi_map", "toggle midi map mode",
            |s: &mut Plugin|{
                s.midi_map_enable = !s.midi_map_enable;
                Ok(true)
            }]
    }))
}

impl DevicePorts for Plugin {
    fn midi_ins  (&self) -> Usually<Vec<String>> {
        Ok(vec!["in".into()])
    }
    fn audio_outs (&self) -> Usually<Vec<String>> {
        Ok(vec!["outL".into(), "outR".into()])
    }
}
