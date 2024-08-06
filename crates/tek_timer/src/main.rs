pub(crate) use tek_core::*;
pub(crate) use tek_core::ratatui::prelude::*;
pub(crate) use tek_core::crossterm::event::{KeyCode, KeyModifiers};
pub(crate) use tek_jack::jack::*;
pub(crate) use std::sync::{Arc, atomic::Ordering};
pub(crate) use atomic_float::AtomicF64;
submod! {
    timebase
    ticks
    transport
    transport_focus
}
/// Application entrypoint.
pub fn main () -> Usually<()> {
    run(Arc::new(RwLock::new(TransportToolbar::standalone())))?;
    Ok(())
}
