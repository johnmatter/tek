#![allow(unused)]
#![allow(clippy::unit_arg)]
#![feature(adt_const_params)]
#![feature(associated_type_defaults)]
#![feature(if_let_guard)]
#![feature(impl_trait_in_assoc_type)]
#![feature(type_alias_impl_trait)]
#![feature(trait_alias)]
mod cli;           pub use self::cli::*;
mod audio;         pub use self::audio::*;
mod device;        pub use self::device::*;
mod keys;          pub use self::keys::*;
mod keys_clip;     pub use self::keys_clip::*;
mod keys_ins;      pub use self::keys_ins::*;
mod keys_outs;     pub use self::keys_outs::*;
mod keys_scene;    pub use self::keys_scene::*;
mod keys_track;    pub use self::keys_track::*;
mod model;         pub use self::model::*;
mod model_track;   pub use self::model_track::*;
mod model_scene;   pub use self::model_scene::*;
mod model_select;  pub use self::model_select::*;
mod view;          pub use self::view::*;
mod view_arranger; pub use self::view_arranger::*;
mod view_clock;    pub use self::view_clock::*;
mod view_color;    pub use self::view_color::*;
mod view_iter;     pub use self::view_iter::*;
mod view_memo;     pub use self::view_memo::*;
mod view_meter;    pub use self::view_meter::*;
mod view_sizes;    pub use self::view_sizes::*;
/// Standard result type.
pub type Usually<T> = std::result::Result<T, Box<dyn std::error::Error>>;
/// Standard optional result type.
pub type Perhaps<T> = std::result::Result<Option<T>, Box<dyn std::error::Error>>;
pub use ::tek_time::{self, *};
pub use ::tek_jack::{self, *, jack::*};
pub use ::tek_midi::{self, *, midly::{MidiMessage, num::*, live::*}};
pub use ::tek_sampler::{self, *};
pub use ::tek_plugin::{self, *};
pub use ::tek_tui::{
    *, tek_edn::*, tek_input::*, tek_output::*,
    ratatui, ratatui::{prelude::{Color::{self, *}, Style, Stylize, Buffer, Modifier}, buffer::Cell},
    crossterm, crossterm::event::{
        Event, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, KeyCode::{self, *},
    },
};
pub(crate) use std::sync::{Arc, RwLock, atomic::{AtomicBool, Ordering::Relaxed}};
// ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
//██Let me play the world's tiniest piano for you. ██
//█▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀█
//█▙▙█▙▙▙█▙▙█▙▙▙█▙▙█▙▙▙█▙▙█▙▙▙█▙▙█▙▙▙█▙▙█▙▙▙█▙▙█▙▙▙██
//█▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄█
//███████████████████████████████████████████████████
//█                      ▀ ▀ ▀                      █
