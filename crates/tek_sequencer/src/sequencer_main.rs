//! Phrase editor.
include!("lib.rs");
pub fn main () -> Usually<()> {
    Tui::run(Arc::new(RwLock::new(crate::Sequencer::from_args()))).map(|_|())
}
