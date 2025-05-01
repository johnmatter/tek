use crate::*;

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

mod sampler_api;    pub use self::sampler_api::*;
mod sampler_audio;  pub use self::sampler_audio::*;
mod sampler_browse; pub use self::sampler_browse::*;
mod sampler_midi;   pub use self::sampler_midi::*;
mod sampler_model;  pub use self::sampler_model::*;

mod sampler_data;
mod sampler_view;

#[cfg(test)] #[test] fn test_sampler () {
    // TODO!
    let sample = Sample::new("test", 0, 0, vec![]);
}
