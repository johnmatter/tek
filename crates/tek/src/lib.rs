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

pub(crate) use ratatui;
pub(crate) use ratatui::{
    prelude::{Style, Color, Buffer},
    style::{Stylize, Modifier},
    backend::{Backend, CrosstermBackend, ClearType}
};

pub(crate) use jack;
pub(crate) use jack::{
    Client, ProcessScope, Control, CycleTimes,
    Port, PortSpec, MidiIn, MidiOut, AudioIn, AudioOut, Unowned,
    Transport, TransportState, MidiIter, RawMidi,
    contrib::ClosureProcessHandler,
};

pub(crate) use midly;
pub(crate) use midly::{
    Smf,
    MidiMessage,
    TrackEventKind,
    live::LiveEvent,
    num::u7
};

pub(crate) use palette::{
    *,
    convert::*,
    okhsl::*
};

pub(crate) use clap::{self, Parser};

pub(crate) use crossterm::{ExecutableCommand};
pub(crate) use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, enable_raw_mode, disable_raw_mode};
pub(crate) use crossterm::event::{KeyCode, KeyModifiers, KeyEvent, KeyEventKind, KeyEventState};
pub(crate) use better_panic::{Settings, Verbosity};

pub(crate) use atomic_float::*;

use std::ops::{Add, Sub, Mul, Div, Rem};
use std::cmp::{Ord, Eq, PartialEq};
use std::fmt::{Debug, Display};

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

mod core;   pub(crate) use core::*;
mod layout; pub(crate) use layout::*;
mod api;    pub(crate) use api::*;
mod tui;    pub(crate) use tui::*;

testmod! {
    test
}
