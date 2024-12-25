use crate::*;
use super::*;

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
    Fill::wh(Align::se(Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats()))),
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
            single(" ▲▼▶◀", " cell"),
            double(("p", "put"), ("g", "get")),
            double(("q", "enqueue"), ("e", "edit")),
            single(" wsad", " note"),
            double(("a", "append"), ("s", "set"),),
            double((",.", "length"), ("<>", "triplet"),),
            double(("[]", "phrase"), ("{}", "order"),),
        ]))
    }
    fn stats <'a> (&'a self) -> impl Render<Tui> + use<'a> {
        row!([&self.cpu, &self.res, &self.size])
    }
}
