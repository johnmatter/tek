use crate::*;
use super::*;
use KeyCode::Char;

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

render!(<Tui>|self:GrooveboxTui|Bsp::n(
    Fixed::h(2, SequencerStatusBar::from(&self.sequencer)),
    Bsp::s(Fixed::h(self.split, &self.sequencer), &self.sampler),
));
audio!(|self:GrooveboxTui,_client,_process|Control::Continue);
handle!(<Tui>|self:GrooveboxTui,input|GrooveboxCommand::execute_with_state(self, input));
input_to_command!(GrooveboxCommand: <Tui>|state:GrooveboxTui,input|match input.event() {
    // load sample
    key_pat!(Char('l')) => GrooveboxCommand::Sampler(SamplerCommand::Import),
    _ => GrooveboxCommand::Sequencer(SequencerCommand::input_to_command(&state.sequencer, input)?),
});
command!(|self:GrooveboxCommand,state:GrooveboxTui|match self {
    GrooveboxCommand::Sequencer(command) =>
        command.execute(&mut state.sequencer)?.map(GrooveboxCommand::Sequencer),
    GrooveboxCommand::Sampler(command) =>
        command.execute(&mut state.sampler)?.map(GrooveboxCommand::Sampler),
});
