use crate::*;
use super::*;

impl TryFrom<&Arc<RwLock<JackClient>>> for GrooveboxTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            sequencer: SequencerTui::try_from(jack)?,
            sampler:   SamplerTui::try_from(jack)?,
            focus:     GrooveboxFocus::Sampler,
        })
    }
}

pub struct GrooveboxTui {
    pub sequencer: SequencerTui,
    pub sampler:   SamplerTui,
    pub focus:     GrooveboxFocus,
}

/// Sections that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum GrooveboxFocus {
    /// The transport (toolbar) is focused
    Transport(TransportFocus),
    /// The phrase list (pool) is focused
    PhraseList,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
    /// The sample player is focused
    Sampler
}

render!(|self:GrooveboxTui|"are we groovy yet?");
audio!(|self:GrooveboxTui,_client,_process|Control::Continue);
handle!(<Tui>|self:GrooveboxTui,input|Ok(None));
