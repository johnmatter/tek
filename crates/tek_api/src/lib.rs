pub use tek_core::*;
pub(crate) use tek_core::midly::{*, live::LiveEvent, num::u7};
pub(crate) use std::thread::JoinHandle;
pub(crate) use std::fmt::{Debug, Formatter, Error};
pub(crate) use tek_core::jack::{
    Client, ProcessScope, Control, CycleTimes,
    Port, MidiIn, MidiOut, AudioIn, AudioOut, Unowned,
    TransportState, MidiIter, RawMidi
};

submod! {
    //api_jack

    arrange
    arrange_cmd

    clock

    mixer
    mixer_track

    phrase

    plugin
    plugin_kind
    plugin_lv2

    pool

    sampler
    sampler_sample
    sampler_voice

    sequencer

    status

    transport
    transport_cmd
}

pub trait JackModelApi {
    fn jack (&self) -> &Arc<RwLock<JackClient>>;
}

pub trait ClockModelApi {
    fn clock (&self) -> &Arc<Clock>;
    fn is_stopped (&self) -> bool {
        *self.clock().playing.read().unwrap() == Some(TransportState::Stopped)
    }
}

