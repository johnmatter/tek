//#![feature(fn_traits)]
//#![feature(unboxed_closures)]
#![allow(macro_expanded_macro_exports_accessed_by_absolute_paths)]

//#[global_allocator]
//static A: rlsf::SmallGlobalTlsf = rlsf::SmallGlobalTlsf::new();

extern crate clap;
extern crate jack as _jack;
extern crate crossterm;

mod cli;
mod config;
mod control;
mod core;
mod model;
mod view;
mod jack;
mod edn;

use crate::{core::*, model::*};

/// Application entrypoint.
fn main () -> Usually<()> {
    let controller  = ["nanoKEY Studio.*capture.*"];
    let soundsystem = ["Komplete.+:playback_FL", "Komplete.+:playback_FR"];
    // Start main loop
    App::new()?.run(Some(|app: Arc<RwLock<App>>|{
        let mut state = app.write().unwrap();
        // Start JACK and setup device graph
        let jack        = jack_run("tek", &app)?;
        let client      = jack.as_client();
        state.transport = Some(client.transport());
        state.midi_in   = Some(client.register_port("midi-in", MidiIn)?);
        controller
            .iter()
            .map(|name|client
                .ports(Some(name), None, PortFlags::empty())
                .iter()
                .map(|name|{
                    if let Some(port) = client.port_by_name(name) {
                        client.connect_ports(&port, &state.midi_in.as_ref().unwrap())?;
                    }
                    Ok(())
                })
                .collect::<Usually<()>>())
            .collect::<Usually<()>>()?;
        state.audio_outs = soundsystem
            .iter()
            .map(|name|client
                .ports(Some(name), None, PortFlags::empty())
                .get(0)
                .map(|name|client.port_by_name(name)))
            .flatten()
            .filter_map(|x|x)
            .map(Arc::new)
            .collect();
        state.jack = Some(jack);
        // Load project
        state.load_edn(include_str!("../demos/project.edn"))?;
        Ok(())
    }))
}
