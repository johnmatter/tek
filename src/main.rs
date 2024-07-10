//#[global_allocator]
//static A: rlsf::SmallGlobalTlsf = rlsf::SmallGlobalTlsf::new();
//#![feature(fn_traits)]
//#![feature(unboxed_closures)]
#![allow(macro_expanded_macro_exports_accessed_by_absolute_paths)]

extern crate clap;
extern crate jack as _jack;
extern crate crossterm;

mod core; crate::core::submod! { cli config control model view jack edn }

use crate::{core::*, model::*};

/// Application entrypoint.
pub fn main () -> Usually<()> {
    let mut app = App::new(include_str!("../demos/project.edn"))?;
    app.connect_to_midi_ins(&["nanoKEY Studio.*capture.*"])?;
    app.connect_to_audio_outs(&["Komplete.+:playback_FL", "Komplete.+:playback_FR"])?;
    run(app.activate()?).map(|_|())
}
