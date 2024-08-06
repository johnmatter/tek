pub(crate) use tek_core::*;
pub(crate) use tek_core::ratatui::prelude::*;
pub(crate) use tek_jack::*;
pub(crate) use std::sync::RwLockWriteGuard;
submod! { chain chain_view }
pub fn main () -> Usually<()> {
    tek_core::run(Arc::new(RwLock::new(crate::Chain::new("todo")?)))?;
    Ok(())
}
