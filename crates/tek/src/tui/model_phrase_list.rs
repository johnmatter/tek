use crate::*;
use super::*;

#[derive(Debug)]
pub struct PhraseListModel {
    /// Collection of phrases
    pub(crate) phrases: Vec<Arc<RwLock<Phrase>>>,
    /// Selected phrase
    pub(crate) phrase:  AtomicUsize,
    /// Scroll offset
    pub(crate) scroll:  usize,
    /// Mode switch
    pub(crate) mode:    Option<PhrasesMode>,
}

impl Default for PhraseListModel {
    fn default () -> Self {
        Self {
            phrases: vec![RwLock::new(Phrase::default()).into()],
            phrase:  0.into(),
            scroll:  0,
            mode:    None,
        }
    }
}

impl PhraseListModel {
    pub(crate) fn phrase_index (&self) -> usize {
        self.phrase.load(Ordering::Relaxed)
    }
    pub(crate) fn set_phrase_index (&self, value: usize) {
        self.phrase.store(value, Ordering::Relaxed);
    }
    pub(crate) fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.mode
    }
    pub(crate) fn phrases_mode_mut (&mut self) -> &mut Option<PhrasesMode> {
        &mut self.mode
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

pub trait HasPhraseList: HasPhrases {
    fn phrases_focused (&self) -> bool;
    fn phrases_entered (&self) -> bool;
    fn phrases_mode (&self) -> &Option<PhrasesMode>;
    fn phrase_index (&self) -> usize;
}

impl HasPhraseList for SequencerTui {
    fn phrases_focused (&self) -> bool {
        self.focused() == SequencerFocus::PhraseList
    }
    fn phrases_entered (&self) -> bool {
        self.entered() && self.phrases_focused()
    }
    fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.phrases.mode
    }
    fn phrase_index (&self) -> usize {
        self.phrases.phrase.load(Ordering::Relaxed)
    }
}

impl HasPhraseList for ArrangerTui {
    fn phrases_focused (&self) -> bool {
        self.focused() == ArrangerFocus::Phrases
    }
    fn phrases_entered (&self) -> bool {
        self.entered() && self.phrases_focused()
    }
    fn phrases_mode (&self) -> &Option<PhrasesMode> {
        &self.phrases.mode
    }
    fn phrase_index (&self) -> usize {
        self.phrases.phrase.load(Ordering::Relaxed)
    }
}
