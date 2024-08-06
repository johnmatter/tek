//! Phrase editor.
include!("lib.rs");
pub fn main () -> Usually<()> {
    tek_core::run(Arc::new(RwLock::new(crate::Sampler::new("sampler", None)?)));
    Ok(())
}
