mod clock;         pub use self::clock::*;
mod clock_tui;     pub use self::clock_tui::*;
mod microsecond;   pub use self::microsecond::*;
mod moment;        pub use self::moment::*;
mod note_duration; pub use self::note_duration::*;
mod perf;          pub use self::perf::*;
mod pulse;         pub use self::pulse::*;
mod sample_count;  pub use self::sample_count::*;
mod sample_rate;   pub use self::sample_rate::*;
mod timebase;      pub use self::timebase::*;
mod unit;          pub use self::unit::*;

pub(crate) use ::tek_jack::{*, jack::{*, contrib::*}};
pub(crate) use std::sync::{Arc, Mutex, RwLock, atomic::{AtomicUsize, Ordering::*}};
pub(crate) use std::ops::{Add, Sub, Mul, Div, Rem};
pub use ::atomic_float; pub(crate) use atomic_float::*;
pub(crate) use ::tek_tui::{
    *,
    tek_output::*,
    tek_input::*,
    tek_edn::*,
    ratatui::prelude::*,
    crossterm::event::*,
};

#[cfg(test)] #[test] fn test_time () -> Usually<()> {
    // TODO!
    Ok(())
}
