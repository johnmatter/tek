pub use ::jack::{*, contrib::{*, ClosureProcessHandler}};
    //contrib::ClosureProcessHandler,
    //NotificationHandler,
    //Client, AsyncClient, ClientOptions, ClientStatus,
    //ProcessScope, Control, Frames,
    //Port, PortId, PortSpec, PortFlags,
    //Unowned, MidiIn, MidiOut, AudioIn, AudioOut,
//};

pub(crate) use ConnectName::*;
pub(crate) use ConnectScope::*;
pub(crate) use ConnectStatus::*;
pub(crate) use std::sync::{Arc, RwLock};

mod jack_client;  pub use self::jack_client::*;
mod jack_device;  pub use self::jack_device::*;
mod jack_handler; pub use self::jack_handler::*;
mod jack_port;    pub use self::jack_port::*;
