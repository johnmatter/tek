/// Define and reexport submodules.
#[macro_export] macro_rules! submod {
    ($($name:ident)*) => { $(mod $name; pub use self::$name::*;)* };
}

submod!( handle keymap midi render run time );

/// Standard result type.
pub type Usually<T> = Result<T, Box<dyn Error>>;

/// A UI component.
pub trait Component: Render + Handle {
    /// Perform type erasure for collecting heterogeneous components.
    fn boxed (self) -> Box<dyn Component> where Self: Sized + 'static {
        Box::new(self)
    }
}

/// Anything that implements `Render` + `Handle` can be used as a UI component.
impl<T: Render + Handle> Component for T {}

/// A UI component that may be associated with a JACK client by the `Jack` factory.
pub trait Device: Render + Handle + Process + Send + Sync {
    /// Perform type erasure for collecting heterogeneous devices.
    fn boxed (self) -> Box<dyn Device> where Self: Sized + 'static {
        Box::new(self)
    }
}

/// All things that implement the required traits can be treated as `Device`.
impl<T: Render + Handle + Process + Send + Sync> Device for T {}

// Reexport macros:
pub use crate::{submod, render, handle, process, phrase, keymap, key, ports};

// Reexport JACK proto-lib:
pub use crate::jack::*;

// Various stdlib dependencies:
pub use std::error::Error;
pub use std::io::{stdout, Stdout, Write};
pub use std::thread::{spawn, JoinHandle};
pub use std::time::Duration;
pub use std::collections::BTreeMap;
pub use std::sync::{Arc, Mutex, MutexGuard};
pub use std::sync::atomic::{Ordering, AtomicBool, AtomicUsize};
pub use std::sync::mpsc::{channel, Sender, Receiver};

// Various non-stdlib dependencies:
pub use microxdg::XdgApp;
pub use ratatui::prelude::*;
pub use midly::{MidiMessage, live::LiveEvent, num::u7};
pub use crossterm::{ExecutableCommand, QueueableCommand};
pub use crossterm::event::{Event, KeyEvent, KeyCode, KeyModifiers};
