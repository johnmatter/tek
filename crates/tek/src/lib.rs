pub mod core;   pub(crate) use self::core::*;
pub mod layout; pub(crate) use self::layout::*;
pub mod api;    pub(crate) use self::api::*;
pub mod tui;    pub(crate) use self::tui::*;
pub mod edn;    pub(crate) use self::edn::*;
pub mod jack;   pub(crate) use self::jack::*;
pub mod midi;   pub(crate) use self::midi::*;
pub mod time;   pub(crate) use self::time::*;
pub mod space;  pub(crate) use self::space::*;

/// Standard result type.
pub type Usually<T> = Result<T, Box<dyn Error>>;

/// Standard optional result type.
pub type Perhaps<T> = Result<Option<T>, Box<dyn Error>>;

/// Define and reexport submodules.
#[macro_export] macro_rules! submod {
    ($($name:ident)*) => { $(mod $name; pub use self::$name::*;)* };
}

/// Define public modules.
#[macro_export] macro_rules! pubmod {
    ($($name:ident)*) => { $(pub mod $name;)* };
}

/// Define test modules.
#[macro_export] macro_rules! testmod {
    ($($name:ident)*) => { $(#[cfg(test)] mod $name;)* };
}

testmod! { test }

pub(crate) use clap::{self, Parser};

pub use ::better_panic;
pub(crate) use better_panic::{Settings, Verbosity};

pub use ::atomic_float;
pub(crate) use atomic_float::*;

pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::sync::atomic::{Ordering, AtomicBool, AtomicUsize};
pub(crate) use std::collections::BTreeMap;
pub(crate) use std::marker::PhantomData;
pub(crate) use std::thread::{spawn, JoinHandle};
pub(crate) use std::path::PathBuf;
pub(crate) use std::ffi::OsString;
pub(crate) use std::time::Duration;
pub(crate) use std::io::{Stdout, stdout};
pub(crate) use std::error::Error;
pub(crate) use std::ops::{Add, Sub, Mul, Div, Rem};
pub(crate) use std::cmp::{Ord, Eq, PartialEq};
pub(crate) use std::fmt::{Debug, Display};

pub use ::crossterm;
pub(crate) use crossterm::{ExecutableCommand};
pub(crate) use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, enable_raw_mode, disable_raw_mode};
pub(crate) use crossterm::event::{KeyCode, KeyModifiers, KeyEvent, KeyEventKind, KeyEventState};

pub use ::ratatui;
pub(crate) use ratatui::{
    prelude::{Style, Color, Buffer},
    style::{Stylize, Modifier},
    backend::{Backend, CrosstermBackend, ClearType}
};

pub use ::jack as libjack;
pub(crate) use ::jack::{
    contrib::ClosureProcessHandler,
    Client, AsyncClient, ClientOptions, ClientStatus,
    ProcessScope, Control, CycleTimes,
    Port, PortId,
    PortSpec, MidiIn, MidiOut, AudioIn, AudioOut, Unowned,
    Transport, TransportState, MidiIter, RawMidi,
    Frames,
    NotificationHandler,
};

pub use ::midly;
pub(crate) use ::midly::{
    Smf,
    MidiMessage,
    TrackEventKind,
    live::LiveEvent,
    num::u7
};

pub use ::palette;
pub(crate) use ::palette::{
    *,
    convert::*,
    okhsl::*
};
