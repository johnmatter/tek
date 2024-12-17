use crate::*;
use super::*;

impl TryFrom<&Arc<RwLock<JackClient>>> for GrooveboxTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        let mut sequencer = SequencerTui::try_from(jack)?;
        sequencer.status = false;
        Ok(Self {
            sequencer,
            sampler: SamplerTui::try_from(jack)?,
            split:   16
        })
    }
}

pub struct GrooveboxTui {
    pub sequencer: SequencerTui,
    pub sampler:   SamplerTui,
    pub split:     u16,
}

pub enum GrooveboxCommand {
    Sequencer(SequencerCommand),
    Sampler(SamplerCommand),
}

render!(|self:GrooveboxTui|Bsp::s(Tui::fixed_y(self.split, &self.sequencer), &self.sampler));
audio!(|self:GrooveboxTui,_client,_process|Control::Continue);
handle!(<Tui>|self:GrooveboxTui,input|GrooveboxCommand::execute_with_state(self, input));
command!(|self:GrooveboxCommand,state:GrooveboxTui|todo!());
input_to_command!(GrooveboxCommand: <Tui>|state:GrooveboxTui,input|todo!());
