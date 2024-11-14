use crate::*;

pub type TransportApp<E: Engine> = AppView<E, TransportView<E>, TransportViewCommand>;

impl TryFrom<&Arc<RwLock<JackClient>>> for TransportApp<Tui> {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self::new(TransportModel {
            metronome: false,
            transport: jack.read().unwrap().transport(),
            jack:      jack.clone(),
            clock:     Arc::new(Clock::from(Instant::default()))
        }.into(), None, None))
    }
}

/// Stores and displays time-related info.
#[derive(Debug)]
pub struct TransportView<E: Engine> {
    _engine:     PhantomData<E>,
    pub model:   TransportModel,
    pub focus:   TransportViewFocus,
    pub focused: bool,
    pub size:    Measure<E>,
}

impl<E: Engine> From<TransportModel> for TransportView<E> {
    fn from (model: TransportModel) -> Self {
        Self {
            _engine: Default::default(),
            focused: false,
            focus:   TransportViewFocus::PlayPause,
            size:    Measure::new(),
            model
        }
    }
}

impl Content for TransportView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        lay!(
            self.focus.wrap(self.focused, TransportViewFocus::PlayPause, &Styled(
                None,
                match *self.model.clock().playing.read().unwrap() {
                    Some(TransportState::Rolling)  => "▶ PLAYING",
                    Some(TransportState::Starting) => "READY ...",
                    Some(TransportState::Stopped)  => "⏹ STOPPED",
                    _ => unreachable!(),
                }
            ).min_xy(11, 2).push_x(1)).align_x().fill_x(),

            row!(
                self.focus.wrap(self.focused, TransportViewFocus::Bpm, &Outset::X(1u16, {
                    let bpm = self.model.clock().timebase().bpm.get();
                    row! { "BPM ", format!("{}.{:03}", bpm as usize, (bpm * 1000.0) % 1000.0) }
                })),
                //let quant = self.focus.wrap(self.focused, TransportViewFocus::Quant, &Outset::X(1u16, row! {
                    //"QUANT ", ppq_to_name(self.quant as usize)
                //})),
                self.focus.wrap(self.focused, TransportViewFocus::Sync, &Outset::X(1u16, row! {
                    "SYNC ",  pulses_to_name(self.model.clock().sync.get() as usize)
                }))
            ).align_w().fill_x(),

            self.focus.wrap(self.focused, TransportViewFocus::Clock, &{
                let time1 = self.model.clock().current.format_beat();
                let time2 = self.model.clock().current.usec.format_msu();
                row!("B" ,time1.as_str(), " T", time2.as_str()).outset_x(1)
            }).align_e().fill_x(),

        ).fill_x().bg(Color::Rgb(40, 50, 30))
    }
}

impl Audio for TransportView<Tui> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        self.model.process(client, scope)
    }
}
