use crate::*;

/// Contains all phrases in a project
pub struct PhrasePool {
    /// Phrases in the pool
    pub phrases: Vec<Arc<RwLock<Phrase>>>,
}

#[derive(Clone, PartialEq)]
pub enum PhrasePoolCommand {
    Select(usize),
    Add(usize),
    Delete(usize),
    Duplicate(usize),
    Swap(usize),
    RandomColor(usize),
    Import(String),
    Export(String),
    SetName(String),
    SetLength(String),
}
