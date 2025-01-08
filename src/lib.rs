#![allow(unused)]
#![allow(clippy::unit_arg)]
#![feature(adt_const_params)]
#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_assoc_type)]
#![feature(associated_type_defaults)]

pub use ::tek_tui::{self, tek_edn, tek_input, tek_output};
pub(crate) use ::tek_tui::{
    *,
    tek_edn::*,
    tek_input::*,
    tek_output::*,
    crossterm::{
        self,
        event::{
            Event, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers,
            KeyCode::{self, *},
        }
    },
    ratatui::{
        self,
        prelude::{Color, Style, Stylize, Buffer, Modifier},
        buffer::Cell,
    }
};
pub use ::tek_jack;
pub(crate) use ::tek_jack::{*, jack::{*, contrib::*}};

pub(crate) use std::cmp::{Ord, Eq, PartialEq};
pub(crate) use std::collections::BTreeMap;
pub(crate) use std::error::Error;
pub(crate) use std::ffi::OsString;
pub(crate) use std::fmt::{Debug, Display, Formatter};
pub(crate) use std::io::{Stdout, stdout};
pub(crate) use std::marker::PhantomData;
pub(crate) use std::ops::{Add, Sub, Mul, Div, Rem};
pub(crate) use std::path::PathBuf;
pub(crate) use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::{self, *}};
pub(crate) use std::sync::{Arc, Mutex, RwLock};
pub(crate) use std::thread::{spawn, JoinHandle};
pub(crate) use std::time::Duration;

pub mod arranger;  pub use self::arranger::*;
pub mod file;      pub use self::file::*;
pub mod focus;     pub use self::focus::*;
pub mod groovebox; pub use self::groovebox::*;
pub mod meter;     pub use self::meter::*;
pub mod mixer;     pub use self::mixer::*;
pub mod piano;     pub use self::piano::*;
pub mod plugin;    pub use self::plugin::*;
pub mod pool;      pub use self::pool::*;
pub mod sampler;   pub use self::sampler::*;
pub mod sequencer; pub use self::sequencer::*;

pub use ::midly::{self, num::u7};
pub(crate) use ::midly::{
    Smf,
    MidiMessage,
    TrackEventKind,
    live::LiveEvent,
};

testmod! { test }

/// Define test modules.
#[macro_export] macro_rules! testmod {
    ($($name:ident)*) => { $(#[cfg(test)] mod $name;)* };
}

#[derive(Default)]
pub struct BigBuffer {
    pub width:   usize,
    pub height:  usize,
    pub content: Vec<Cell>
}

impl BigBuffer {
    pub fn new (width: usize, height: usize) -> Self {
        Self { width, height, content: vec![Cell::default(); width*height] }
    }
    pub fn get (&self, x: usize, y: usize) -> Option<&Cell> {
        let i = self.index_of(x, y);
        self.content.get(i)
    }
    pub fn get_mut (&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        let i = self.index_of(x, y);
        self.content.get_mut(i)
    }
    pub fn index_of (&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
}

from!(|size:(usize, usize)| BigBuffer = Self::new(size.0, size.1));
