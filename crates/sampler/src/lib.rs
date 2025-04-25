#![feature(let_chains)]

pub(crate) use ::tek_jack::{*, jack::*};
pub(crate) use ::tek_midi::{*, midly::{*, live::*, num::*}};
pub(crate) use ::tengri::{dsl::*, input::*, output::*, tui::{*, ratatui::prelude::*}};
pub(crate) use std::sync::{Arc, RwLock, atomic::{AtomicUsize, Ordering::Relaxed}};
pub(crate) use std::fs::File;
pub(crate) use std::path::PathBuf;
pub(crate) use std::error::Error;
pub(crate) use std::ffi::OsString;
pub(crate) use symphonia::{
    core::{
        formats::Packet,
        codecs::{Decoder, CODEC_TYPE_NULL},
        //errors::Error as SymphoniaError,
        io::MediaSourceStream,
        probe::Hint,
        audio::SampleBuffer,
    },
    default::get_codecs,
};
pub(crate) use ratatui::{prelude::Rect, widgets::{Widget, canvas::{Canvas, Line}}};

mod sampler_api;    pub use self::sampler_api::*;
mod sampler_data;   pub use self::sampler_data::*;
mod sampler_audio;  pub use self::sampler_audio::*;
mod sampler_browse; pub use self::sampler_browse::*;
mod sampler_midi;   pub use self::sampler_midi::*;
mod sampler_model;  pub use self::sampler_model::*;
mod sampler_view;   pub use self::sampler_view::*;

#[cfg(test)] #[test] fn test_sampler () {
    // TODO!
    let sample = Sample::new("test", 0, 0, vec![]);
}
