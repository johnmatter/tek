use crate::*;
use tek_api::Transport;

/// Stores and displays time-related info.
#[derive(Debug)]
pub struct TransportView<E: Engine> {
    _engine: PhantomData<E>,
    pub model:   Transport,
    pub focus:   TransportViewFocus,
    pub focused: bool,
    pub size:    Measure<E>,
}

impl<E: Engine> TransportView<E> {
    pub fn new (jack: &Arc<RwLock<JackClient>>, clock: Option<&Arc<Clock>>) -> Self {
        Self {
            _engine: Default::default(),
            focused: false,
            focus:   TransportViewFocus::PlayPause,
            size:    Measure::new(),
            model:   Transport {
                metronome: false,
                transport: jack.read().unwrap().transport(),
                jack:      jack.clone(),
                clock: match clock {
                    Some(clock) => clock.clone(),
                    None => {
                        let timebase = Arc::new(Timebase::default());
                        Arc::new(Clock {
                            playing: Some(TransportState::Stopped).into(),
                            quant:   24.into(),
                            sync:    (timebase.ppq.get() * 4.).into(),
                            current: Instant::default(),
                            started: None.into(),
                        })
                    }
                },
            }
        }
    }
}

impl Content for TransportView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        lay!(
            self.focus.wrap(self.focused, TransportViewFocus::PlayPause, &Styled(
                None,
                match *self.model.clock.playing.read().unwrap() {
                    Some(TransportState::Rolling)  => "▶ PLAYING",
                    Some(TransportState::Starting) => "READY ...",
                    Some(TransportState::Stopped)  => "⏹ STOPPED",
                    _ => unreachable!(),
                }
            ).min_xy(11, 2).push_x(1)).align_x().fill_x(),

            row!(
                self.focus.wrap(self.focused, TransportViewFocus::Bpm, &Outset::X(1u16, {
                    let bpm = self.model.clock.timebase().bpm.get();
                    row! { "BPM ", format!("{}.{:03}", bpm as usize, (bpm * 1000.0) % 1000.0) }
                })),
                //let quant = self.focus.wrap(self.focused, TransportViewFocus::Quant, &Outset::X(1u16, row! {
                    //"QUANT ", ppq_to_name(self.quant as usize)
                //})),
                self.focus.wrap(self.focused, TransportViewFocus::Sync, &Outset::X(1u16, row! {
                    "SYNC ",  pulses_to_name(self.model.clock.sync.get() as usize)
                }))
            ).align_w().fill_x(),

            self.focus.wrap(self.focused, TransportViewFocus::Clock, &{
                let time1 = self.model.clock.current.format_beat();
                let time2 = self.model.clock.current.usec.format_msu();
                row!("B" ,time1.as_str(), " T", time2.as_str()).outset_x(1)
            }).align_e().fill_x(),

        ).fill_x().bg(Color::Rgb(40, 50, 30))
    }
}
