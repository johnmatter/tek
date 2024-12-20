use crate::*;
use super::*;
pub struct GrooveboxTui {
    pub sequencer: SequencerTui,
    pub sampler:   SamplerTui,
    pub split:     u16,
    pub focus:     GrooveboxFocus
}
from_jack!(|jack|GrooveboxTui {
    let mut sequencer = SequencerTui::try_from(jack)?;
    sequencer.status = false;
    let midi_in_1   = jack.read().unwrap().register_port("in1",  MidiIn::default())?;
    let midi_out    = jack.read().unwrap().register_port("out",  MidiOut::default())?;
    let midi_in_2   = jack.read().unwrap().register_port("in2",  MidiIn::default())?;
    let audio_in_1  = jack.read().unwrap().register_port("inL",  AudioIn::default())?;
    let audio_in_2  = jack.read().unwrap().register_port("inR",  AudioIn::default())?;
    let audio_out_1 = jack.read().unwrap().register_port("out1", AudioOut::default())?;
    let audio_out_2 = jack.read().unwrap().register_port("out2", AudioOut::default())?;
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
