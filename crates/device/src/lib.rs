#![feature(let_chains)]

pub(crate) use std::cmp::Ord;
pub(crate) use std::fmt::{Debug, Formatter};
pub(crate) use std::thread::JoinHandle;
pub(crate) use std::sync::{Arc, RwLock, atomic::{AtomicUsize, Ordering::Relaxed}};
pub(crate) use std::fs::File;
pub(crate) use std::path::PathBuf;
pub(crate) use std::error::Error;
pub(crate) use std::ffi::OsString;

pub(crate) use ::tengri::{dsl::*, input::*, output::*, tui::{*, ratatui::prelude::*}};
pub(crate) use ::tek_engine::*;
pub(crate) use ::tek_engine::midi::{u7, LiveEvent, MidiMessage};
pub(crate) use ::tek_engine::jack::{Control, ProcessScope, MidiWriter, RawMidi};
pub(crate) use ratatui::{prelude::Rect, widgets::{Widget, canvas::{Canvas, Line}}};

#[cfg(feature = "clock")] mod clock;
#[cfg(feature = "clock")] pub use self::clock::*;

#[cfg(feature = "sequencer")] mod sequencer;
#[cfg(feature = "sequencer")] pub use self::sequencer::*;

#[cfg(feature = "sampler")] mod sampler;
#[cfg(feature = "sampler")] pub use self::sampler::*;

#[cfg(feature = "lv2")] mod lv2;
#[cfg(feature = "lv2")] pub use self::lv2::*;

#[cfg(feature = "sf2")] mod sf2;
#[cfg(feature = "sf2")] pub use self::sf2::*;

#[cfg(feature = "vst2")] mod vst2;
#[cfg(feature = "vst2")] pub use self::vst2::*;

#[cfg(feature = "vst3")] mod vst3;
#[cfg(feature = "vst3")] pub use self::vst3::*;

#[cfg(feature = "clap")] mod clap;
#[cfg(feature = "clap")] pub use self::clap::*;

#[derive(Debug)]
pub enum Device {
    #[cfg(feature = "sequencer")] Sequencer(MidiPlayer),
    #[cfg(feature = "sampler")]   Sampler(Sampler),
    #[cfg(feature = "plugin")]    Plugin(Plugin),
    #[cfg(feature = "lv2")]       Lv2,  // TODO
    #[cfg(feature = "vst2")]      Vst2, // TODO
    #[cfg(feature = "vst3")]      Vst3, // TODO
    #[cfg(feature = "clap")]      Clap, // TODO
    #[cfg(feature = "sf2")]       Sf2,  // TODO
}

impl Device {
    pub fn name (&self) -> &str {
        match self {
            Self::Sampler(sampler) => sampler.name.as_ref(),
            _ => todo!(),
        }
    }
}
