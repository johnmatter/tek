use crate::*;

/// Root type of application.
pub type TransportApp<E: Engine> = AppView<
    E,
    TransportView<E>,
    AppViewCommand<TransportCommand>,
    TransportStatusBar
>;

/// Create app state from JACK handle.
impl TryFrom<&Arc<RwLock<JackClient>>> for TransportApp<Tui> {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self::new(TransportView {
            metronome: false,
            transport: jack.read().unwrap().transport(),
            jack:      jack.clone(),
            focused:   false,
            focus:     TransportViewFocus::PlayPause,
            size:      Measure::new(),
        }.into(), None, None))
    }
}

/// Stores and displays time-related info.
pub struct TransportView<E: Engine> {
    _engine:   PhantomData<E>,
    jack:      Arc<RwLock<JackClient>>,
    /// Playback state
    playing:   RwLock<Option<TransportState>>,
    /// Global sample and usec at which playback started
    started:   RwLock<Option<(usize, usize)>>,
    /// Current moment in time
    current:   Instant,
    /// Note quantization factor
    quant:     Quantize,
    /// Launch quantization factor
    sync:      LaunchSync,
    /// JACK transport handle.
    transport: jack::Transport,
    /// Enable metronome?
    metronome: bool,
    focus:     TransportViewFocus,
    focused:   bool,
    size:      Measure<E>,
}

impl<E: Engine> std::fmt::Debug for TransportView<E> {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("transport")
            .field("jack",      &self.jack)
            .field("metronome", &self.metronome)
            .finish()
    }
}

/// Which item of the transport toolbar is focused
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransportViewFocus {
    Bpm,
    Sync,
    PlayPause,
    Clock,
    Quant,
}

impl TransportViewFocus {
    pub fn next (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Bpm,
            Self::Bpm       => Self::Quant,
            Self::Quant     => Self::Sync,
            Self::Sync      => Self::Clock,
            Self::Clock     => Self::PlayPause,
        }
    }
    pub fn prev (&mut self) {
        *self = match self {
            Self::PlayPause => Self::Clock,
            Self::Bpm       => Self::PlayPause,
            Self::Quant     => Self::Bpm,
            Self::Sync      => Self::Quant,
            Self::Clock     => Self::Sync,
        }
    }
    pub fn wrap <'a, W: Widget<Engine = Tui>> (
        self, parent_focus: bool, focus: Self, widget: &'a W
    ) -> impl Widget<Engine = Tui> + 'a {
        let focused   = parent_focus && focus == self;
        let corners   = focused.then_some(CORNERS);
        let highlight = focused.then_some(Background(Color::Rgb(60, 70, 50)));
        lay!(corners, highlight, *widget)
    }
}

#[derive(Copy, Clone)]
pub struct TransportStatusBar;

impl Widget for TransportView<Tui> {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        TransportRef(&self, Default::default()).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        TransportRef(&self, Default::default()).render(to)
    }
}

pub struct TransportRef<'a, T: TransportViewState>(pub &'a T);

pub trait TransportViewState: Send + Sync {
    fn focus (&self) -> TransportViewFocus;
    fn focused (&self) -> bool;
    fn transport_state (&self) -> Option<TransportState>;
    fn bpm_value (&self) -> f64;
    fn sync_value (&self) -> f64;
    fn format_beat (&self) -> String;
    fn format_msu (&self) -> String;
}

impl<E: Engine> TransportViewState for TransportView<E> {
    fn focus (&self) -> TransportViewFocus {
        self.focus
    }
    fn focused (&self) -> bool {
        self.focused
    }
    fn transport_state (&self) -> Option<TransportState> {
        *self.playing().read().unwrap()
    }
    fn bpm_value (&self) -> f64 {
        self.bpm().get()
    }
    fn sync_value (&self) -> f64 {
        self.sync().get()
    }
    fn format_beat (&self) -> String {
        self.current().format_beat()
    }
    fn format_msu (&self) -> String {
        self.current().usec.format_msu()
    }
}

impl<'a, T: TransportViewState> Content for TransportRef<'a, T> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let state = self.0;
        lay!(
            state.focus().wrap(state.focused(), TransportViewFocus::PlayPause, &Styled(
                None,
                match state.transport_state() {
                    Some(TransportState::Rolling)  => "▶ PLAYING",
                    Some(TransportState::Starting) => "READY ...",
                    Some(TransportState::Stopped)  => "⏹ STOPPED",
                    _ => unreachable!(),
                }
            ).min_xy(11, 2).push_x(1)).align_x().fill_x(),

            row!(
                state.focus().wrap(state.focused(), TransportViewFocus::Bpm, &Outset::X(1u16, {
                    let bpm = state.bpm_value();
                    row! { "BPM ", format!("{}.{:03}", bpm as usize, (bpm * 1000.0) % 1000.0) }
                })),
                //let quant = state.focus().wrap(state.focused(), TransportViewFocus::Quant, &Outset::X(1u16, row! {
                    //"QUANT ", ppq_to_name(state.0.quant as usize)
                //})),
                state.focus().wrap(state.focused(), TransportViewFocus::Sync, &Outset::X(1u16, row! {
                    "SYNC ",  pulses_to_name(state.sync_value() as usize)
                }))
            ).align_w().fill_x(),

            state.focus().wrap(state.focused(), TransportViewFocus::Clock, &{
                let time1 = state.format_beat();
                let time2 = state.format_msu();
                row!("B" ,time1.as_str(), " T", time2.as_str()).outset_x(1)
            }).align_e().fill_x(),

        ).fill_x().bg(Color::Rgb(40, 50, 30))
    }
}

impl Audio for TransportView<Tui> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        PlayheadAudio(self).process(client, scope)
    }
}

impl StatusBar for TransportStatusBar {
    type State = ();
    fn hotkey_fg () -> Color {
        TuiTheme::hotkey_fg()
    }
    fn update (&mut self, state: &()) {
        todo!()
    }
}

impl Content for TransportStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        todo!();
        ""
    }
}

impl HasFocus for TransportApp<Tui> {
    type Item = AppViewFocus<TransportViewFocus>;
}

impl FocusEnter for TransportApp<Tui> {
    fn focus_enter (&mut self) {
        self.entered = true;
    }
    fn focus_exit (&mut self) {
        self.entered = false;
    }
    fn focus_entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
}

impl FocusGrid for TransportApp<Tui> {
    type Item = AppViewFocus<TransportViewFocus>;
    fn focus_cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_layout (&self) -> &[&[Self::Item]] {
        use AppViewFocus::*;
        use TransportViewFocus::*;
        &[
            &[Menu],
            &[
                Content(Bpm),
                Content(Sync),
                Content(PlayPause),
                Content(Clock),
                Content(Quant),
            ],
        ]
    }
    fn focus_update (&mut self) {
        // TODO
    }
}

impl<E: Engine> HasJack for TransportView<E> {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl<E: Engine> ClockApi for TransportView<E> {
    fn timebase (&self) -> &Arc<Timebase> {
        &self.current.timebase
    }
    fn quant (&self) -> &Quantize {
        &self.quant
    }
    fn sync (&self) -> &LaunchSync {
        &self.sync
    }
}

impl<E: Engine> PlayheadApi for TransportView<E> {
    fn current (&self) -> &Instant {
        &self.current
    }
    fn transport (&self) -> &jack::Transport {
        &self.transport
    }
    fn playing (&self) -> &RwLock<Option<TransportState>> {
        &self.playing
    }
    fn started (&self) -> &RwLock<Option<(usize, usize)>> {
        &self.started
    }
}
