use crate::*;
use std::cmp::PartialEq;

/// Root level object for standalone `tek_sequencer`
pub struct SequencerView<E: Engine> {
    /// Controls the JACK transport.
    pub transport: TransportView<E>,
    /// Width of phrase pool
    pub split:     u16,
    /// Pool of all phrases available to the sequencer
    pub phrases:   PhrasePoolView<E>,
    /// Phrase editor view
    pub editor:    PhraseEditor<E>,
    /// Phrase player
    pub player:    MIDIPlayer,
}

impl Content for SequencerView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Stack::down(move|add|{
            add(&self.transport)?;
            add(&self.phrases
                .split(Direction::Right, 20, &self.editor as &dyn Widget<Engine = Tui>)
                .min_y(20))
        })
    }
}
