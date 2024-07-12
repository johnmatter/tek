//#[global_allocator]
//static A: rlsf::SmallGlobalTlsf = rlsf::SmallGlobalTlsf::new();
//#![feature(fn_traits)]
//#![feature(unboxed_closures)]
#![allow(macro_expanded_macro_exports_accessed_by_absolute_paths)]
#![allow(ambiguous_glob_reexports)]

extern crate clap;
extern crate jack as _jack;
extern crate crossterm;

mod core; crate::core::submod! { cli config control model view jack edn }

use crate::{core::*, model::*};

/// Application entrypoint.
pub fn main () -> Usually<()> {
    let app = App::from_edn(include_str!("../demos/project.edn"))?
        .with_midi_ins(&["nanoKEY Studio.*capture.*"])?
        .with_audio_outs(&["Komplete.+:playback_FL", "Komplete.+:playback_FR"])?
        .activate(Some(|app: &Arc<RwLock<App>>| {

            let (midi_in, mut midi_outs) = {
                let app = app.read().unwrap();
                let jack = app.jack.as_ref().unwrap();
                let midi_in = jack.register_port("midi-in", MidiIn)?;
                let midi_outs = app.tracks.iter()
                    .map(|t|Some(jack.register_port(&t.name, MidiOut).unwrap()))
                    .collect::<Vec<_>>();
                (midi_in, midi_outs)
            };

            {
                let mut app = app.write().unwrap();
                let jack = app.jack.as_ref().unwrap();
                for name in app.midi_ins.iter() {
                    for port in jack.client().ports(Some(name), None, PortFlags::empty()).iter() {
                        if let Some(port) = jack.client().port_by_name(port) {
                            jack.client().connect_ports(&port, &midi_in)?;
                        }
                    }
                }
                app.midi_in = Some(Arc::new(midi_in));
                for (index, track) in app.tracks.iter_mut().enumerate() {
                    track.midi_out = midi_outs[index].take();
                }
                for track in app.tracks.iter() {
                    track.connect_first_device()?;
                    track.connect_last_device(&app)?;
                }
            }

            Ok(())

        }))?;
    run(app)?;
    Ok(())
}
