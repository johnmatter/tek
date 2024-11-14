pub use tek_core::*;
pub(crate) use tek_core::midly::{*, live::LiveEvent, num::u7};
pub(crate) use std::thread::JoinHandle;
pub(crate) use std::fmt::{Debug, Formatter, Error};
pub(crate) use tek_core::jack::{
    Client, ProcessScope, Control, CycleTimes,
    Port, MidiIn, MidiOut, AudioIn, AudioOut, Unowned,
    Transport, TransportState, MidiIter, RawMidi
};

submod! {
    //api_jack

    api_arranger
    api_arranger_clip
    api_arranger_scene
    api_arranger_track

    api_clock

    //api_mixer
    //api_mixer_track

    api_phrase

    api_playhead

    //api_plugin
    //api_plugin_kind
    //api_plugin_lv2

    api_pool

    //api_sampler
    //api_sampler_sample
    //api_sampler_voice

    api_sequencer

    impls

    models
}

pub trait HasJack {
    fn jack (&self) -> &Arc<RwLock<JackClient>>;
}
