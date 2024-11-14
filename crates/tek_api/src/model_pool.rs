use crate::*;

/// Contains all phrases in a project
#[derive(Debug)]
pub struct PhrasePoolModel {
    /// Phrases in the pool
    pub phrases: Vec<Arc<RwLock<Phrase>>>,
}

impl HasPhrases for PhrasePoolModel {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}
