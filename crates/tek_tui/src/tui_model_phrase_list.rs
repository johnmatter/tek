use crate::*;

#[derive(Debug)]
pub struct PhrasesModel {
    /// Collection of phrases
    pub(crate) phrases: Vec<Arc<RwLock<Phrase>>>,
    /// Selected phrase
    pub(crate) phrase:  AtomicUsize,
    /// Scroll offset
    pub(crate) scroll:  usize,
    /// Mode switch
    pub(crate) mode:    Option<PhrasesMode>,
}

impl Default for PhrasesModel {
    fn default () -> Self {
        Self {
            phrases: vec![RwLock::new(Phrase::default()).into()],
            phrase:  0.into(),
            scroll:  0,
            mode:    None,
        }
    }
}

/// Modes for phrase pool
#[derive(Debug, Clone)]
pub enum PhrasesMode {
    /// Renaming a pattern
    Rename(usize, String),
    /// Editing the length of a pattern
    Length(usize, usize, PhraseLengthFocus),
    /// Load phrase from disk
    Import(usize, FileBrowser),
    /// Save phrase to disk
    Export(usize, FileBrowser),
}
