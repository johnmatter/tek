//! Multi-track mixer
include!("lib.rs");
pub fn main () -> Usually<()> {
    Tui::run(Arc::new(RwLock::new(crate::Mixer::from_args()?)))?;
    Ok(())
}
