use crate::*;
use super::*;
use KeyCode::{Char, Delete, Tab, Up, Down, Left, Right};

pub struct GrooveboxTui {
    pub size:      Measure<Tui>,
    pub sequencer: SequencerTui,
    pub sampler:   SamplerTui,
    pub split:     u16,
    pub focus:     GrooveboxFocus
}

from_jack!(|jack|GrooveboxTui {
    let mut sequencer = SequencerTui::try_from(jack)?;
    sequencer.status    = false;
    sequencer.transport = false;
    sequencer.selectors = false;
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
        focus:   GrooveboxFocus::Sequencer,
        size:    Measure::new(),
    }
});

pub enum GrooveboxFocus {
    Sequencer,
    Sampler
}

audio!(|self:GrooveboxTui,_client,_process|Control::Continue);
has_clock!(|self:GrooveboxTui|&self.sequencer.clock);
render!(<Tui>|self:GrooveboxTui|{
    let w         = self.size.w();
    let phrase_w  = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
    let pool_w    = if self.sequencer.phrases.visible { phrase_w } else { 0 };
    let sampler_w = 24;
    Fill::wh(lay!([
        &self.size,
        Fill::wh(Align::s(Fixed::h(2, GrooveboxStatus::from(self)))),
        Tui::shrink_y(2, col!([
            Fixed::h(2, row!([
                Fixed::wh(5, 2, PlayPause(self.clock().is_rolling())),
                Fixed::h(2, TransportView::from((self, self.sequencer.player.play_phrase().as_ref().map(|(_,p)|
                   p.as_ref().map(|p|p.read().unwrap().color)
               ).flatten().clone(), true))),
            ])),
            Tui::push_x(sampler_w, Fixed::h(1, row!([
                PhraseSelector::play_phrase(&self.sequencer.player),
                PhraseSelector::next_phrase(&self.sequencer.player),
            ]))),
            row!([
                Tui::pull_y(1, Tui::shrink_y(0, Fill::h(Fixed::w(sampler_w, &self.sampler)))),
                Tui::split_n(false, 1,
                    MidiEditStatus(&self.sequencer.editor),
                    Tui::split_w(false, pool_w,
                        Tui::pull_y(1, Fill::h(Align::e(PoolView(&self.sequencer.phrases)))),
                        Fill::wh(&self.sequencer.editor)
                    )
                ),
            ]),
        ]))
    ]))
});

pub enum GrooveboxCommand {
    Sequencer(SequencerCommand),
    Sampler(SamplerCommand),
}

handle!(<Tui>|self: GrooveboxTui, input|GrooveboxCommand::execute_with_state(self, input));

input_to_command!(GrooveboxCommand: <Tui>|state: GrooveboxTui,input|match input.event() {
    key_pat!(Up) | key_pat!(Down) | key_pat!(Left) | key_pat!(Right) |
    key_pat!(Shift-Char('L')) =>
        SamplerCommand::input_to_command(&state.sampler, input).map(Self::Sampler)?,
    _ =>
        SequencerCommand::input_to_command(&state.sequencer, input).map(Self::Sequencer)?,
});

command!(|self:GrooveboxCommand,state:GrooveboxTui|match self {
    GrooveboxCommand::Sequencer(command) =>
        command.execute(&mut state.sequencer)?.map(GrooveboxCommand::Sequencer),
    GrooveboxCommand::Sampler(command) =>
        command.execute(&mut state.sampler)?.map(GrooveboxCommand::Sampler),
});
