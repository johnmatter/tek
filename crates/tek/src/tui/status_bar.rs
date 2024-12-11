use crate::*;

pub trait StatusBar: Render<Tui> {
    type State: Send + Sync;
    fn hotkey_fg () -> Color where Self: Sized;
    fn update (&mut self, state: &Self::State) where Self: Sized;
    fn command (commands: &[[impl Render<Tui>;3]])
        -> impl Render<Tui> + '_
    where
        Self: Sized
    {
        let hotkey_fg = Self::hotkey_fg();
        row!([a, b, c] in commands.iter() => {
            row!([a, Tui::fg(hotkey_fg, Tui::bold(true, b)), c])
        })
        //Tui::reduce(commands.iter(), |prev, [a, b, c]|
            //Tui::to_east(prev,
            //Tui::to_east(a,
            //Tui::to_east(Tui::fg(hotkey_fg, Tui::bold(true, b)),
            //c))))
    }

    fn with <'a> (state: &'a Self::State, content: impl Render<Tui>) -> impl Render<Tui>
        where Self: Sized, &'a Self::State: Into<Self>
    {
        Tui::to_north(state.into(), content)
    }
}

/// Status bar for sequencer app
#[derive(Clone)]
pub struct SequencerStatusBar {
    pub(crate) width: usize,
    pub(crate) cpu:   Option<String>,
    pub(crate) size:  String,
    pub(crate) res:   String,
    pub(crate) mode:  &'static str,
    pub(crate) help:  &'static [(&'static str, &'static str, &'static str)]
}

impl StatusBar for SequencerStatusBar {
    type State = SequencerTui;
    fn hotkey_fg () -> Color {
        TuiTheme::HOTKEY_FG
    }
    fn update (&mut self, _: &SequencerTui) {
        todo!()
    }
}

impl From<&SequencerTui> for SequencerStatusBar {
    fn from (state: &SequencerTui) -> Self {
        use super::app_transport::TransportFocus::*;
        use super::app_sequencer::SequencerFocus::*;
        let samples = state.clock.chunk.load(Ordering::Relaxed);
        let rate    = state.clock.timebase.sr.get() as f64;
        let buffer  = samples as f64 / rate;
        let width   = state.size.w();
        let default_help = &[("", "⏎",  " enter"), ("", "✣", " navigate")];
        Self {
            width,
            cpu:  state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
            size: format!("{}x{}│", width, state.size.h()),
            res:  format!("│{}s│{:.1}kHz│{:.1}ms│", samples, rate / 1000., buffer * 1000.),
            mode: match state.focused() {
                Transport(PlayPause) => " PLAY/PAUSE ",
                Transport(Bpm)       => " TEMPO ",
                Transport(Sync)      => " LAUNCH SYNC ",
                Transport(Quant)     => " REC QUANT ",
                Transport(Clock)     => " SEEK ",
                //PhrasePlay           => " TO PLAY ",
                //PhraseNext           => " UP NEXT ",
                PhraseList           => " PHRASES ",
                PhraseEditor         => match state.editor.edit_mode {
                    PhraseEditMode::Note   => " EDIT MIDI ",
                    PhraseEditMode::Scroll => " VIEW MIDI ",
                },
            },
            help: match state.focused() {
                Transport(PlayPause) => &[
                    ("", "⏎", " play/pause"),
                    ("", "✣", " navigate"),
                ],
                Transport(Bpm) => &[
                    ("", ".,", " inc/dec"),
                    ("", "><", " fine"),
                ],
                Transport(Sync) => &[
                    ("", ".,", " inc/dec"),
                ],
                Transport(Quant) => &[
                    ("", ".,", " inc/dec"),
                ],
                Transport(Clock) => &[
                    ("", ".,", " by beat"),
                    ("", "<>", " by time"),
                ],
                PhraseList => &[
                    ("", "↕",  " pick"),
                    ("", ".,", " move"),
                    ("", "⏎",  " play"),
                    ("", "e",  " edit"),
                ],
                PhraseEditor => match state.editor.edit_mode {
                    PhraseEditMode::Note   => &[
                        ("", "✣", " cursor"),
                    ],
                    PhraseEditMode::Scroll => &[
                        ("", "✣", " scroll"),
                    ],
                },
                _ => default_help,
            }
        }
    }
}

render!(|self: SequencerStatusBar|{
    lay!(|add|if self.width > 60 {
        add(&Tui::fill_x(Tui::fixed_y(1, lay!([
            Tui::fill_x(Tui::at_w(SequencerMode::from(self))),
            Tui::fill_x(Tui::at_e(SequencerStats::from(self))),
        ]))))
    } else {
        add(&Tui::fill_x(col!(![
            Tui::fill_x(Tui::center_x(SequencerMode::from(self))),
            Tui::fill_x(Tui::center_x(SequencerStats::from(self))),
        ])))
    })
});

struct SequencerMode {
    mode: &'static str,
    help: &'static [(&'static str, &'static str, &'static str)]
}
impl From<&SequencerStatusBar> for SequencerMode {
    fn from (state: &SequencerStatusBar) -> Self {
        Self {
            mode: state.mode,
            help: state.help,
        }
    }
}
render!(|self: SequencerMode|{
    let black  = TuiTheme::g(0);
    let light  = TuiTheme::g(50);
    let white  = TuiTheme::g(255);
    let orange = TuiTheme::orange();
    let yellow = TuiTheme::yellow();
    row!([
        Tui::bg(orange, Tui::fg(black, Tui::bold(true, self.mode))),
        Tui::bg(light,  Tui::fg(white, row!((prefix, hotkey, suffix) in self.help.iter() => {
            row!([" ", prefix, Tui::fg(yellow, *hotkey), suffix])
        })))
    ])
});

struct SequencerStats<'a> {
    cpu:   &'a Option<String>,
    size:  &'a String,
    res:   &'a String,
}
impl<'a> From<&'a SequencerStatusBar> for SequencerStats<'a> {
    fn from (state: &'a SequencerStatusBar) -> Self {
        Self {
            cpu:  &state.cpu,
            size: &state.size,
            res:  &state.res,
        }
    }
}
render!(|self:SequencerStats<'a>|{
    let orange = TuiTheme::orange();
    let dark   = TuiTheme::g(25);
    let cpu    = &self.cpu;
    let res    = &self.res;
    let size   = &self.size;
    Tui::bg(dark, row!([
        Tui::fg(orange, cpu),
        Tui::fg(orange, res),
        Tui::fg(orange, size),
    ]))
});
