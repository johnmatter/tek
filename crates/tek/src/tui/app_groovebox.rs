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
            split:   16,
            focus:   GrooveboxFocus::Sequencer,
        })
    }
}

pub struct GrooveboxTui {
    pub sequencer: SequencerTui,
    pub sampler:   SamplerTui,
    pub split:     u16,
    pub focus:     GrooveboxFocus
}

pub enum GrooveboxFocus {
    Sequencer,
    Sampler
}

audio!(|self:GrooveboxTui,_client,_process|Control::Continue);

render!(<Tui>|self:GrooveboxTui|Bsp::n(
    Fixed::h(2, SequencerStatusBar::from(&self.sequencer)),
    Fill::h(Bsp::s(&self.sequencer, &self.sampler)),
));

pub enum GrooveboxCommand {
    Sequencer(SequencerCommand),
    Sampler(SamplerCommand),
}

handle!(<Tui>|self:GrooveboxTui,input|GrooveboxCommand::execute_with_state(self, input));

input_to_command!(GrooveboxCommand: <Tui>|state:GrooveboxTui,input|match input.event() {
    // load sample
    key_pat!(Char('l')) => GrooveboxCommand::Sampler(SamplerCommand::Import(FileBrowserCommand::Begin)),
    _ => match state.focus {
        GrooveboxFocus::Sequencer =>
            GrooveboxCommand::Sequencer(SequencerCommand::input_to_command(&state.sequencer, input)?),
        GrooveboxFocus::Sampler   =>
            GrooveboxCommand::Sampler(SamplerCommand::input_to_command(&state.sampler, input)?),
    }
});

command!(|self:GrooveboxCommand,state:GrooveboxTui|match self {
    GrooveboxCommand::Sequencer(command) =>
        command.execute(&mut state.sequencer)?.map(GrooveboxCommand::Sequencer),
    GrooveboxCommand::Sampler(command) =>
        command.execute(&mut state.sampler)?.map(GrooveboxCommand::Sampler),
});
