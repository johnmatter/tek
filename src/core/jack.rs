use crate::core::*;

pub type BoxedNotificationHandler =
    Box<dyn Fn(AppEvent) + Send>;

pub type BoxedProcessHandler =
    Box<dyn FnMut(&Client, &ProcessScope)-> Control + Send>;

pub type Jack<N> =
    AsyncClient<N, ClosureProcessHandler<BoxedProcessHandler>>;

pub use ::jack::{
    AsyncClient,
    AudioIn,
    AudioOut,
    Client,
    ClientOptions,
    ClientStatus,
    ClosureProcessHandler,
    Control,
    Frames,
    MidiIn,
    MidiOut,
    NotificationHandler,
    Port,
    PortFlags,
    PortId,
    PortSpec,
    ProcessHandler,
    ProcessScope,
    RawMidi,
    Transport,
    TransportState,
    TransportStatePosition
};
