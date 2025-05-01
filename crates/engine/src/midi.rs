pub(crate) use std::sync::{Arc, RwLock, atomic::{AtomicUsize, AtomicBool, Ordering::Relaxed}};
pub(crate) use std::path::PathBuf;
pub(crate) use std::fmt::Debug;

pub use ::midly;
pub(crate) use ::midly::{*, num::*, live::*};

pub(crate) use ::tek_time::*;
pub(crate) use ::tek_jack::{*, jack::*};
pub(crate) use ::tengri::input::*;
pub(crate) use ::tengri::output::*;
pub(crate) use ::tengri::dsl::*;
pub(crate) use ::tengri::tui::*;
pub(crate) use ::tengri::tui::ratatui::style::{Style, Stylize, Color};

mod clip;  pub use self::clip::*;
mod mode;  pub use self::mode::*;
mod note;  pub use self::note::*;
mod piano; pub use self::piano::*;
mod pool;  pub use self::pool::*;
mod port;  pub use self::port::*;
