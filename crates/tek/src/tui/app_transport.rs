use crate::*;
use crate::api::ClockCommand::{Play, Pause, SetBpm, SetQuant, SetSync};
use TransportCommand::{Focus, Clock};
use FocusCommand::{Next, Prev};
use KeyCode::{Enter, Left, Right, Char};

/// Transport clock app.
pub struct TransportTui {
    pub jack:   Arc<RwLock<JackClient>>,
    pub clock:  ClockModel,
    pub size:   Measure<Tui>,
    pub cursor: (usize, usize),
    pub focus:  FocusState<TransportFocus>,
}

/// Create app state from JACK handle.
impl TryFrom<&Arc<RwLock<JackClient>>> for TransportTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            jack:   jack.clone(),
            clock:  ClockModel::from(jack),
            size:   Measure::new(),
            cursor: (0, 0),
            focus:  FocusState::Entered(TransportFocus::PlayPause)
        })
    }
}

impl std::fmt::Debug for TransportTui {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("TransportTui")
            .field("jack",   &self.jack)
            .field("size",   &self.size)
            .field("cursor", &self.cursor)
            .finish()
    }
}

impl HasClock for TransportTui {
    fn clock (&self) -> &ClockModel {
        &self.clock
    }
}

impl Audio for TransportTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        ClockAudio(self).process(client, scope)
    }
}

render!(|self: TransportTui|TransportView::from((self, None, true)));

pub struct TransportView {
    bg: Color,
    focused: bool,

    sr:  String,
    bpm: String,
    ppq: String,
    beat: String,

    global_sample: String,
    global_second: String,

    started: bool,

    current_sample: f64,
    current_second: f64,
}

impl<T: HasClock> From<(&T, Option<ItemPalette>, bool)> for TransportView {
    fn from ((state, color, focused): (&T, Option<ItemPalette>, bool)) -> Self {
        let clock = state.clock();
        let sr  = format!("{:.1}k", clock.timebase.sr.get() / 1000.0);
        let bpm = format!("{:.3}",  clock.timebase.bpm.get());
        let ppq = format!("{:.0}",  clock.timebase.ppq.get());
        let color = color.unwrap_or(ItemPalette::from(ItemColor::from(TuiTheme::g(32))));
        let bg  = if focused { color.light.rgb } else { color.dark.rgb };
        if let Some(started) = clock.started.read().unwrap().as_ref() {
            let current_sample = (clock.global.sample.get() - started.sample.get())/1000.;
            let current_usec   = clock.global.usec.get() - started.usec.get();
            let current_second = current_usec/1000000.;
            Self {
                bg,
                focused,
                sr,
                bpm,
                ppq,
                started: true,
                global_sample:  format!("{:.0}k", started.sample.get()/1000.),
                global_second:  format!("{:.1}s", started.usec.get()/1000.),
                current_sample,
                current_second,
                beat: clock.timebase.format_beats_0(
                    clock.timebase.usecs_to_pulse(current_usec)
                ),
            }
        } else {
            Self {
                bg,
                focused,
                sr,
                bpm,
                ppq,
                started: false,
                global_sample:  format!("{:.0}k", clock.global.sample.get()/1000.),
                global_second:  format!("{:.1}s", clock.global.usec.get()/1000000.),
                current_sample: 0.0,
                current_second: 0.0,
                beat: format!("000.0.00")
            }
        }
    }
}


render!(|self: TransportView|{

    struct Field<'a>(&'a str, &'a str);
    render!(|self: Field<'a>|row!([
        Tui::fg(Color::Rgb(200, 200, 200), self.0),
        " ",
        Tui::bold(true, Tui::fg(Color::Rgb(220, 220, 220), self.1)),
    ]));

    struct PlayPause(bool);
    render!(|self: PlayPause|Tui::bg(
        if self.0{Color::Rgb(0,128,0)}else{Color::Rgb(128,64,0)},
        Tui::outset_x(1, Tui::fixed_x(9, col!(|add|if self.0 {
            add(&Tui::fg(Color::Rgb(0, 255, 0), col!(["▶ PLAYING", "▒ ▒ ▒ ▒ ▒"])))
        } else {
            add(&Tui::fg(Color::Rgb(255, 128, 0), col!(["▒ ▒ ▒ ▒ ▒", "⏹ STOPPED"])))
        })))
    ));

    Tui::bg(self.bg, Tui::fill_x(row!([
        PlayPause(self.started), " ",
        col!([
            Field("Beat", self.beat.as_str()),
            Field("BPM ", self.bpm.as_str()),
        ]),
        "  ",
        col!([
            Field("Time  ", format!("{:.1}s", self.current_second).as_str()),
            Field("Sample", format!("{:.0}k", self.current_sample).as_str()),
        ]),
    ])))

});

impl HasFocus for TransportTui {
    type Item = TransportFocus;
    fn focused (&self) -> Self::Item {
        self.focus.inner()
    }
    fn set_focused (&mut self, to: Self::Item) {
        self.focus.set_inner(to)
    }
}

/// Which item of the transport toolbar is focused
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportFocus {
    Bpm,
    Sync,
    PlayPause,
    Clock,
    Quant,
}

impl From<&TransportTui> for Option<TransportFocus> {
    fn from (state: &TransportTui) -> Self {
        Some(state.focus.inner())
    }
}

impl FocusWrap<TransportFocus> for TransportFocus {
    fn wrap <'a, W: Render<Tui>> (self, focus: TransportFocus, content: &'a W)
        -> impl Render<Tui> + 'a
    {
        let focused   = focus == self;
        let corners   = focused.then_some(CORNERS);
        //let highlight = focused.then_some(Tui::bg(Color::Rgb(60, 70, 50)));
        lay!([corners, /*highlight,*/ *content])
    }
}

impl FocusWrap<TransportFocus> for Option<TransportFocus> {
    fn wrap <'a, W: Render<Tui>> (self, focus: TransportFocus, content: &'a W)
        -> impl Render<Tui> + 'a
    {
        let focused   = Some(focus) == self;
        let corners   = focused.then_some(CORNERS);
        //let highlight = focused.then_some(Background(Color::Rgb(60, 70, 50)));
        lay!([corners, /*highlight,*/ *content])
    }
}

#[derive(Copy, Clone)]
pub struct TransportStatusBar;

impl StatusBar for TransportStatusBar {
    type State = ();
    fn hotkey_fg () -> Color {
        TuiTheme::HOTKEY_FG
    }
    fn update (&mut self, _: &()) {
        todo!()
    }
}

render!(|self: TransportStatusBar|"todo");

impl Handle<Tui> for TransportTui {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        TransportCommand::execute_with_state(self, from)
    }
}

pub trait TransportControl<T>: HasClock + HasFocus<Item = T> {
    fn transport_focused (&self) -> Option<TransportFocus>;
}

impl TransportControl<TransportFocus> for TransportTui {
    fn transport_focused (&self) -> Option<TransportFocus> {
        Some(self.focus.inner())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TransportCommand {
    Focus(FocusCommand<TransportFocus>),
    Clock(ClockCommand),
}

impl Command<TransportTui> for TransportCommand {
    fn execute (self, state: &mut TransportTui) -> Perhaps<Self> {
        Ok(match self {
            Self::Focus(cmd) => cmd.execute(state)?.map(Self::Focus),
            Self::Clock(cmd) => cmd.execute(state)?.map(Self::Clock),
        })
    }
}

impl Command<TransportTui> for FocusCommand<TransportFocus> {
    fn execute (self, state: &mut TransportTui) -> Perhaps<FocusCommand<TransportFocus>> {
        if let FocusCommand::Set(to) = self {
            state.set_focused(to);
        }
        Ok(None)
    }
}

impl InputToCommand<Tui, TransportTui> for TransportCommand {
    fn input_to_command (state: &TransportTui, input: &TuiInput) -> Option<Self> {
        to_transport_command(state, input)
            .or_else(||to_focus_command(input).map(TransportCommand::Focus))
    }
}

pub fn to_transport_command <T, U> (state: &T, input: &TuiInput) -> Option<TransportCommand>
where
    T: TransportControl<U>,
    U: Into<Option<TransportFocus>>,
{
    Some(match input.event() {
        key_pat!(Left)  => Focus(Prev),
        key_pat!(Right) => Focus(Next),
        key_pat!(Char(' ')) => Clock(if state.clock().is_stopped() {
            Play(None)
        } else {
            Pause(None)
        }),
        key_pat!(Shift-Char(' ')) => Clock(if state.clock().is_stopped() {
            Play(Some(0))
        } else {
            Pause(Some(0))
        }),
        _ => match state.transport_focused().unwrap() {
            TransportFocus::Bpm => match input.event() {
                key_pat!(Char(',')) => Clock(SetBpm(state.clock().bpm().get() - 1.0)),
                key_pat!(Char('.')) => Clock(SetBpm(state.clock().bpm().get() + 1.0)),
                key_pat!(Char('<')) => Clock(SetBpm(state.clock().bpm().get() - 0.001)),
                key_pat!(Char('>')) => Clock(SetBpm(state.clock().bpm().get() + 0.001)),
                _ => return None,
            },
            TransportFocus::Quant => match input.event() {
                key_pat!(Char(',')) => Clock(SetQuant(state.clock().quant.prev())),
                key_pat!(Char('.')) => Clock(SetQuant(state.clock().quant.next())),
                key_pat!(Char('<')) => Clock(SetQuant(state.clock().quant.prev())),
                key_pat!(Char('>')) => Clock(SetQuant(state.clock().quant.next())),
                _ => return None,
            },
            TransportFocus::Sync => match input.event() {
                key_pat!(Char(',')) => Clock(SetSync(state.clock().sync.prev())),
                key_pat!(Char('.')) => Clock(SetSync(state.clock().sync.next())),
                key_pat!(Char('<')) => Clock(SetSync(state.clock().sync.prev())),
                key_pat!(Char('>')) => Clock(SetSync(state.clock().sync.next())),
                _ => return None,
            },
            TransportFocus::Clock => match input.event() {
                key_pat!(Char(',')) => todo!("transport seek bar"),
                key_pat!(Char('.')) => todo!("transport seek bar"),
                key_pat!(Char('<')) => todo!("transport seek beat"),
                key_pat!(Char('>')) => todo!("transport seek beat"),
                _ => return None,
            },
            TransportFocus::PlayPause => match input.event() {
                key_pat!(Enter) => Clock(
                    if state.clock().is_stopped() {
                        Play(None)
                    } else {
                        Pause(None)
                    }
                ),
                key_pat!(Shift-Enter) => Clock(
                    if state.clock().is_stopped() {
                        Play(Some(0))
                    } else {
                        Pause(Some(0))
                    }
                ),
                _ => return None,
            },
        }
    })
}
