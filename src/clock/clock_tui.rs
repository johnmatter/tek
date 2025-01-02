use crate::*;
use ClockCommand::{Play, Pause, SetBpm, SetQuant, SetSync};
use FocusCommand::{Next, Prev};
use KeyCode::{Enter, Left, Right, Char};

/// Transport clock app.
pub struct TransportTui {
    pub jack:  Arc<RwLock<JackConnection>>,
    pub clock: Clock,
}
has_clock!(|self: TransportTui|&self.clock);
audio!(|self: TransportTui, client, scope|ClockAudio(self).process(client, scope));
handle!(<Tui>|self: TransportTui, from|TransportCommand::execute_with_state(self, from));
render!(Tui: (self: TransportTui) => TransportView {
    compact: false,
    clock:   &self.clock
});
impl TransportTui {
    pub fn new (jack: &Arc<RwLock<JackConnection>>) -> Usually<Self> {
        Ok(Self {
            jack:   jack.clone(),
            clock:  Clock::from(jack),
        })
    }
}

pub struct TransportView<'a> { pub compact: bool, pub clock: &'a Clock }
impl<'a> TransportView<'a> {
    pub fn new (compact: bool, clock: &'a Clock) -> Self {
        Self { compact, clock }
    }
}
render!(Tui: (self: TransportView<'a>) => Outer(
    Style::default().fg(TuiTheme::g(255)).bg(TuiTheme::g(0))
).enclose(row!(
    BeatStats::new(self.compact, self.clock), " ",
    PlayPause { compact: self.compact, playing: self.clock.is_rolling() }, " ",
    OutputStats::new(self.compact, self.clock),
)));

struct Field<'a>(ItemPalette, &'a str, &'a str);
render!(Tui: (self: Field<'a>) => row!(
    Tui::bg(self.0.darkest.rgb, Tui::fg(self.0.darker.rgb, "▐")),
    Tui::bg(self.0.darker.rgb,  Tui::fg(self.0.lighter.rgb,
        Tui::bold(true, format!("{}", self.1)))),
    Tui::bg(self.0.darkest.rgb, Tui::fg(self.0.darker.rgb, "▌")),
    Tui::bg(self.0.darkest.rgb, Tui::fg(self.0.lightest.rgb,
        Tui::bold(true, format!("{} ", self.2))))));

pub struct PlayPause { pub compact: bool, pub playing: bool }
render!(Tui: (self: PlayPause) => Tui::bg(
    if self.playing{Color::Rgb(0,128,0)}else{Color::Rgb(128,64,0)},
    Tui::either(self.compact,
        Thunk::new(||Fixed::x(9, Tui::either(self.playing,
            Tui::fg(Color::Rgb(0, 255, 0),   " PLAYING "),
            Tui::fg(Color::Rgb(255, 128, 0), " STOPPED ")))),
        Thunk::new(||Fixed::x(5, Tui::either(self.playing,
            Tui::fg(Color::Rgb(0, 255, 0),   Bsp::s(" 🭍🭑🬽 ", " 🭞🭜🭘 ",)),
            Tui::fg(Color::Rgb(255, 128, 0), Bsp::s(" ▗▄▖ ", " ▝▀▘ ",))))))));

pub struct BeatStats { compact: bool, bpm: String, beat: String, time: String, }
impl BeatStats {
    fn new (compact: bool, clock: &Clock) -> Self {
        let (beat, time) = clock.started.read().unwrap().as_ref().map(|started|{
            let current_usec = clock.global.usec.get() - started.usec.get();
            (
                clock.timebase.format_beats_1(clock.timebase.usecs_to_pulse(current_usec)),
                format!("{:.3}s", current_usec/1000000.)
            )
        }).unwrap_or_else(||("-.-.--".to_string(), "-.---s".to_string()));
        Self { compact, bpm: format!("{:.3}", clock.timebase.bpm.get()), beat, time }
    }
}
render!(Tui: (self: BeatStats) => Tui::either(self.compact,
    row!(
        Field(TuiTheme::g(128).into(), "BPM",  &self.bpm),
        Field(TuiTheme::g(128).into(), "Beat", &self.beat),
        Field(TuiTheme::g(128).into(), "Time", &self.time),
    ),
    col!(
        Bsp::e(Tui::fg(TuiTheme::g(255), &self.bpm), " BPM"),
        Bsp::e("Beat ", Tui::fg(TuiTheme::g(255), &self.beat)),
        Bsp::e("Time ", Tui::fg(TuiTheme::g(255), &self.time)),
    )));

pub struct OutputStats { compact: bool, sample_rate: String, buffer_size: String, latency: String, }
impl OutputStats {
    fn new (compact: bool, clock: &Clock) -> Self {
        let rate  = clock.timebase.sr.get();
        let chunk = clock.chunk.load(Relaxed);
        Self {
            compact,
            sample_rate: if compact {
                format!("{:.1}kHz", rate / 1000.)
            } else {
                format!("{:.0}Hz", rate)
            },
            buffer_size: format!("{chunk}"),
            latency:     format!("{:.3}ms", chunk as f64 / rate * 1000.),
        }
    }
}
render!(Tui: (self: OutputStats) => Tui::either(self.compact,
    row!(
        Field(TuiTheme::g(128).into(), "SR",  &self.sample_rate),
        Field(TuiTheme::g(128).into(), "Buf", &self.buffer_size),
        Field(TuiTheme::g(128).into(), "Lat", &self.latency),
    ),
    col!(
        Bsp::e(Tui::fg(TuiTheme::g(255), format!("{}", self.sample_rate)), " sample rate"),
        Bsp::e(Tui::fg(TuiTheme::g(255), format!("{}", self.buffer_size)), " sample buffer"),
        Bsp::e(Tui::fg(TuiTheme::g(255), format!("{:.3}ms", self.latency)), " latency"),
    )));

#[derive(Clone, Debug, PartialEq)]
pub enum TransportCommand {
    Clock(ClockCommand),
}

command!(|self:TransportCommand,state:TransportTui|match self {
    //Self::Focus(cmd) => cmd.execute(state)?.map(Self::Focus),
    Self::Clock(cmd) => cmd.execute(state)?.map(Self::Clock),
    _ => unreachable!(),
});
impl InputToCommand<Tui, TransportTui> for TransportCommand {
    fn input_to_command (state: &TransportTui, input: &TuiIn) -> Option<Self> {
        use TransportCommand::*;
        Some(match input.event() {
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
            _ => return None
        })
    }
}
fn to_bpm_command (input: &TuiIn, bpm: f64) -> Option<TransportCommand> {
    use TransportCommand::*;
    Some(match input.event() {
        key_pat!(Char(',')) => Clock(SetBpm(bpm - 1.0)),
        key_pat!(Char('.')) => Clock(SetBpm(bpm + 1.0)),
        key_pat!(Char('<')) => Clock(SetBpm(bpm - 0.001)),
        key_pat!(Char('>')) => Clock(SetBpm(bpm + 0.001)),
        _ => return None,
    })
}
fn to_quant_command (input: &TuiIn, quant: &Quantize) -> Option<TransportCommand> {
    use TransportCommand::*;
    Some(match input.event() {
        key_pat!(Char(',')) => Clock(SetQuant(quant.prev())),
        key_pat!(Char('.')) => Clock(SetQuant(quant.next())),
        key_pat!(Char('<')) => Clock(SetQuant(quant.prev())),
        key_pat!(Char('>')) => Clock(SetQuant(quant.next())),
        _ => return None,
    })
}
fn to_sync_command (input: &TuiIn, sync: &LaunchSync) -> Option<TransportCommand> {
    use TransportCommand::*;
    Some(match input.event() {
        key_pat!(Char(',')) => Clock(SetSync(sync.prev())),
        key_pat!(Char('.')) => Clock(SetSync(sync.next())),
        key_pat!(Char('<')) => Clock(SetSync(sync.prev())),
        key_pat!(Char('>')) => Clock(SetSync(sync.next())),
        _ => return None,
    })
}
fn to_seek_command (input: &TuiIn) -> Option<TransportCommand> {
    use TransportCommand::*;
    Some(match input.event() {
        key_pat!(Char(',')) => todo!("transport seek bar"),
        key_pat!(Char('.')) => todo!("transport seek bar"),
        key_pat!(Char('<')) => todo!("transport seek beat"),
        key_pat!(Char('>')) => todo!("transport seek beat"),
        _ => return None,
    })
}
