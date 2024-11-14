use crate::*;

pub type SequencerApp<E: Engine> = AppView<E, SequencerView<E>, SequencerViewCommand>;

impl TryFrom<&Arc<RwLock<JackClient>>> for SequencerApp<Tui> {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        let clock = Arc::new(Clock::from(Instant::default()));
        Ok(Self::new(SequencerModel {
            phrases:   vec![],
            player:    MIDIPlayer::new(jack, &clock, "preview")?,
            transport: TransportModel {
                metronome: false,
                transport: jack.read().unwrap().transport(),
                jack:      jack.clone(),
                clock:     clock.clone()
            },
        }.into(), None, None))
    }
}

impl<E: Engine> From<SequencerModel> for SequencerView<E> {
    fn from (model: SequencerModel) -> Self {
        Self {
            split:     20,
            transport: TransportView::from(&model.transport),
            phrases:   PhrasePoolView::from(&model.phrases),
            editor:    PhraseEditor::new(),
            model,
        }
    }
}

/// Root level object for standalone `tek_sequencer`.
pub struct SequencerView<E: Engine> {
    pub model:     SequencerModel,
    /// Displays the JACK transport.
    pub transport: TransportView<E>,
    /// Displays the phrase pool
    pub phrases:   PhrasePoolView<E>,
    /// Displays the phrase editor
    pub editor:    PhraseEditor<E>,
    /// Width of phrase pool
    pub split:     u16,
}

impl Content for SequencerView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        col!(
            self.transport,
            Split::right(20,
                widget(&self.phrases),
                widget(&self.editor)
            ).min_y(20)
        )
    }
}

impl Audio for SequencerView<Tui> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        self.model.process(client, scope)
    }
}
