use crate::*;
use super::*;

impl TryFrom<&Arc<RwLock<JackClient>>> for GrooveboxTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            sequencer: SequencerTui::try_from(jack)?,
            sampler:   SamplerTui::try_from(jack)?,
            split:     20
        })
    }
}

pub struct GrooveboxTui {
    pub sequencer: SequencerTui,
    pub sampler:   SamplerTui,
    pub split:     u16,
}

render!(|self:GrooveboxTui|Bsp::n(Tui::fixed_y(self.split, &self.sampler), &self.sequencer));
audio!(|self:GrooveboxTui,_client,_process|Control::Continue);
handle!(<Tui>|self:GrooveboxTui,input|Ok(None));
