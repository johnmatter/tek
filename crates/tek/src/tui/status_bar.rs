use crate::*;

pub trait Bar: Render<Tui> {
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
    }

    fn with <'a> (state: &'a Self::State, content: impl Render<Tui>) -> impl Render<Tui>
        where Self: Sized, &'a Self::State: Into<Self>
    {
        Bsp::n(state.into(), content)
    }
}

/// Status bar for sequencer app
#[derive(Clone)]
pub struct SequencerStatus {
    pub(crate) width:   usize,
    pub(crate) cpu:     Option<String>,
    pub(crate) size:    String,
    pub(crate) res:     String,
    pub(crate) playing: bool,
}
from!(|state:&SequencerTui|SequencerStatus = {
    let samples = state.clock.chunk.load(Relaxed);
    let rate    = state.clock.timebase.sr.get() as f64;
    let buffer  = samples as f64 / rate;
    let width   = state.size.w();
    Self {
        width,
        playing: state.clock.is_rolling(),
        cpu:  state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
        size: format!("{}x{}│", width, state.size.h()),
        res:  format!("│{}s│{:.1}kHz│{:.1}ms│", samples, rate / 1000., buffer * 1000.),
    }
});
render!(<Tui>|self: SequencerStatus|Fixed::h(2, lay!([
    Self::help(),
    Fill::wh(Align::se({Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats())})),
])));
impl SequencerStatus {
    fn help () -> impl Render<Tui> {
        let single = |binding, command|row!([" ", col!([
            Tui::fg(TuiTheme::yellow(), binding),
            command
        ])]);
        let double = |(b1, c1), (b2, c2)|col!([
            row!(["  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,]),
            row!(["  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,]),
        ]);
        Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!([
            single("SPACE", "play/pause"),
            double(("▲▼▶◀", "cursor"),  ("C-✣", "scroll"),  ),
            double(("a",    "append"),  ("s",   "set note"),),
            double((",.",   "length"),  ("<>",  "triplet"), ),
            double(("[]",   "phrase"),  ("{}",  "order"),   ),
            double(("q",    "enqueue"), ("e",   "edit"),    ),
            double(("c",    "color"),   ("",   ""),),
        ]))
    }
    fn stats <'a> (&'a self) -> impl Render<Tui> + use<'a> {
        row!([&self.cpu, &self.res, &self.size])
    }
}
impl Bar for SequencerStatus {
    type State = SequencerTui;
    fn hotkey_fg () -> Color {
        TuiTheme::HOTKEY_FG
    }
    fn update (&mut self, _: &SequencerTui) {
        todo!()
    }
}

/// Status bar for arranger app
#[derive(Clone)]
pub struct ArrangerStatus {
    pub(crate) width:   usize,
    pub(crate) cpu:     Option<String>,
    pub(crate) size:    String,
    pub(crate) res:     String,
    pub(crate) playing: bool,
}
from!(|state:&ArrangerTui|ArrangerStatus = {
    let samples = state.clock.chunk.load(Relaxed);
    let rate    = state.clock.timebase.sr.get() as f64;
    let buffer  = samples as f64 / rate;
    let width   = state.size.w();
    Self {
        width,
        playing: state.clock.is_rolling(),
        cpu:  state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
        size: format!("{}x{}│", width, state.size.h()),
        res:  format!("│{}s│{:.1}kHz│{:.1}ms│", samples, rate / 1000., buffer * 1000.),
    }
});
render!(<Tui>|self: ArrangerStatus|Fixed::h(2, lay!([
    Self::help(),
    Fill::wh(Align::se({Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats())})),
])));
impl ArrangerStatus {
    fn help () -> impl Render<Tui> {
        let single = |binding, command|row!([" ", col!([
            Tui::fg(TuiTheme::yellow(), binding),
            command
        ])]);
        let double = |(b1, c1), (b2, c2)|col!([
            row!(["  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,]),
            row!(["  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,]),
        ]);
        Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!([
            single("SPACE", "play/pause"),
            single(" Ctrl", " scroll"),
            single(" wsad", " cell"),
            double(("q", "enqueue"), ("e", "edit")),
            single(" ▲▼▶◀", " note"),
            double(("a", "append"), ("s", "set note"),),
            double((",.", "length"), ("<>", "triplet"),),
            double(("[]", "phrase"), ("{}", "order"),),
        ]))
    }
    fn stats <'a> (&'a self) -> impl Render<Tui> + use<'a> {
        row!([&self.cpu, &self.res, &self.size])
    }
}
impl Bar for ArrangerStatus {
    type State = ArrangerTui;
    fn hotkey_fg () -> Color {
        TuiTheme::HOTKEY_FG
    }
    fn update (&mut self, _: &ArrangerTui) {
        todo!()
    }
}
