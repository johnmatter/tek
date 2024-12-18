use crate::*;
use super::*;
use KeyCode::Char;
pub struct GrooveboxTui {
    pub sequencer: SequencerTui,
    pub sampler:   SamplerTui,
    pub split:     u16,
    pub focus:     GrooveboxFocus
}
from_jack!(|jack|GrooveboxTui {
    let mut sequencer = SequencerTui::try_from(jack)?;
    sequencer.status = false;
    Self {
        sequencer,
        sampler: SamplerTui::try_from(jack)?,
        split:   16,
        focus:   GrooveboxFocus::Sampler,
    }
});
pub enum GrooveboxFocus {
    Sequencer,
    Sampler
}
audio!(|self:GrooveboxTui,_client,_process|Control::Continue);
render!(<Tui>|self:GrooveboxTui|Bsp::n(
    Fixed::h(2, SequencerStatus::from(&self.sequencer)),
    Fill::h(Bsp::s(&self.sequencer, &self.sampler)),
));
pub enum GrooveboxCommand {
    Sequencer(SequencerCommand),
    Sampler(SamplerCommand),
}
handle!(<Tui>|self:GrooveboxTui,input|GrooveboxCommand::execute_with_state(self, input));
input_to_command!(GrooveboxCommand: <Tui>|state:GrooveboxTui,input|match input.event() {
    _ => match state.focus {
        GrooveboxFocus::Sequencer => GrooveboxCommand::Sequencer(
            SequencerCommand::input_to_command(&state.sequencer, input)?),
        GrooveboxFocus::Sampler   => GrooveboxCommand::Sampler(
            SamplerCommand::input_to_command(&state.sampler, input)?),
    }
});
command!(|self:GrooveboxCommand,state:GrooveboxTui|match self {
    GrooveboxCommand::Sequencer(command) =>
        command.execute(&mut state.sequencer)?.map(GrooveboxCommand::Sequencer),
    GrooveboxCommand::Sampler(command) =>
        command.execute(&mut state.sampler)?.map(GrooveboxCommand::Sampler),
});
