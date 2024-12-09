pub use ratatui;
pub use jack;
pub use midly;
pub use clap;
pub use std::sync::{Arc, Mutex, LockResult, RwLock, RwLockReadGuard, RwLockWriteGuard};
pub use std::collections::BTreeMap;
pub use once_cell::sync::Lazy;
pub use std::sync::atomic::{Ordering, AtomicBool, AtomicUsize, AtomicU16};
pub use std::rc::Rc;
pub use std::cell::{Cell, RefCell};
pub use std::marker::PhantomData;
pub(crate) use std::error::Error;
pub(crate) use atomic_float::*;
pub(crate) use palette::{*, convert::*, okhsl::*};
use std::ops::{Add, Sub, Mul, Div, Rem};
use std::cmp::{Ord, Eq, PartialEq};
use std::fmt::{Debug, Display};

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

submod! {
    //tui
    audio
    color
    collect
    command
    edn
    engine
    focus
    input
    output
    pitch
    space
    time
}

testmod! {
    test
}

/// Standard result type.
pub type Usually<T> = Result<T, Box<dyn Error>>;

/// Standard optional result type.
pub type Perhaps<T> = Result<Option<T>, Box<dyn Error>>;
