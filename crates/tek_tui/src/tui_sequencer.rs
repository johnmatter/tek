use crate::*;
use std::cmp::PartialEq;

/// Root level object for standalone `tek_sequencer`
pub struct SequencerApp<E: Engine> {
    /// JACK client handle (needs to not be dropped for standalone mode to work).
    pub jack:         Arc<RwLock<JackClient>>,
    /// Controls the JACK transport.
    pub transport:    Option<Arc<RwLock<TransportToolbar<E>>>>,
    /// Global timebase
    pub clock:        Arc<TransportTime>,
    /// Pool of all phrases available to the sequencer
    pub phrases:      Arc<RwLock<PhrasePool<E>>>,
    /// Phrase editor view
    pub editor:       PhraseEditor<E>,
    /// Phrase player
    pub player:       PhrasePlayer,
    /// Which view is focused
    pub focus_cursor: (usize, usize),
    /// Whether the currently focused item is entered
    pub entered:      bool,
}

impl Content for SequencerApp<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Stack::down(move|add|{
            add(&self.transport)?;
            add(&self.phrases.clone()
                .split(Direction::Right, 20, &self.editor as &dyn Widget<Engine = Tui>)
                .min_y(20))
        })
    }
}

/// JACK process callback for sequencer app
impl Audio for SequencerApp {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if let Some(ref transport) = self.transport {
            transport.write().unwrap().process(client, scope);
        }
        self.player.process(client, scope);
        Control::Continue
    }
}
