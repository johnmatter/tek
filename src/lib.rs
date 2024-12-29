#![allow(unused)]
#![allow(clippy::unit_arg)]

pub mod core; pub use self::core::*;

pub mod time; pub(crate) use self::time::*;
pub use self::time::HasClock;

pub mod space; pub(crate) use self::space::*;
pub use self::space::Measure;

pub mod tui; pub(crate) use self::tui::*;
pub use tui::*;

pub mod jack; pub(crate) use self::jack::*;
pub use self::jack::*;

pub mod midi; pub(crate) use self::midi::*;

pub mod meter; pub(crate) use self::meter::*;

pub mod piano_h; pub(crate) use self::piano_h::*; 

pub mod transport; pub(crate) use self::transport::*;
pub use self::transport::TransportTui;

pub mod sequencer; pub(crate) use self::sequencer::*;
pub use self::sequencer::SequencerTui;

pub mod arranger; pub(crate) use self::arranger::*;
pub use self::arranger::ArrangerTui;

pub mod sampler; pub(crate) use self::sampler::*;
pub use self::sampler::{SamplerTui, Sampler, Sample, Voice};

pub mod mixer; pub(crate) use self::mixer::*;
pub use self::mixer::{Mixer, MixerTrack, MixerTrackDevice};

pub mod plugin; pub(crate) use self::plugin::*;
pub use self::plugin::*;

pub mod groovebox; pub(crate) use self::groovebox::*;
pub use self::groovebox::GrooveboxTui;

pub mod pool; pub(crate) use self::pool::*;
pub use self::pool::PoolModel;

pub mod status; pub(crate) use self::status::*;

pub use ::better_panic; pub(crate) use better_panic::{Settings, Verbosity};

pub use ::atomic_float; pub(crate) use atomic_float::*;

pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::sync::atomic::Ordering;
pub(crate) use std::sync::atomic::{AtomicBool, AtomicUsize};
pub(crate) use std::collections::BTreeMap;
pub(crate) use std::marker::PhantomData;
pub(crate) use std::thread::{spawn, JoinHandle};
pub(crate) use std::path::PathBuf;
pub(crate) use std::ffi::OsString;
pub(crate) use std::time::Duration;
pub(crate) use std::io::{Stdout, stdout};
pub(crate) use std::ops::{Add, Sub, Mul, Div, Rem};
pub(crate) use std::cmp::{Ord, Eq, PartialEq};
pub(crate) use std::fmt::{Debug, Display, Formatter};

pub use ::crossterm;
pub(crate) use crossterm::{ExecutableCommand};
pub(crate) use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, enable_raw_mode, disable_raw_mode};
pub(crate) use crossterm::event::{KeyCode, KeyModifiers, KeyEvent, KeyEventKind, KeyEventState};

pub use ::ratatui; pub(crate) use ratatui::{
    prelude::{Style, Buffer},
    style::{Stylize, Modifier},
    backend::{Backend, CrosstermBackend, ClearType}
};

pub use ::midly::{self, num::u7}; pub(crate) use ::midly::{
    Smf,
    MidiMessage,
    TrackEventKind,
    live::LiveEvent,
};

pub use ::palette; pub(crate) use ::palette::{
    *,
    convert::*,
    okhsl::*
};

testmod! { test }
