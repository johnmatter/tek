use crate::*;

pub struct PhraseEditStatus<'a>(pub &'a PhraseEditorModel);
render!(<Tui>|self:PhraseEditStatus<'a>|{
    let (color, name, length, looped) = if let Some(phrase) = self.0.phrase().as_ref().map(|p|p.read().unwrap()) {
        (phrase.color, phrase.name.clone(), phrase.length, phrase.looped)
    } else {
        (ItemPalette::from(TuiTheme::g(64)), String::new(), 0, false)
    };
    let bg = color.darkest.rgb;
    let fg = color.lightest.rgb;
    let field = move|x, y|row!([
        Tui::fg_bg(color.lighter.rgb, color.darker.rgb, Tui::bold(true, x)),
        Tui::fg_bg(color.light.rgb, color.darker.rgb, Tui::bold(true, "│")),
        Fill::w(Tui::fg_bg(color.lightest.rgb, color.dark.rgb, &y)),
    ]);
    Fill::w(Tui::fg_bg(fg, bg, row!([
        Fixed::wh(26, 3, col!(![
            field("   Edit", format!("{name}")),
            field(" Length", format!("{length}")),
            field("   Loop", format!("{looped}"))])),
        Fixed::wh(30, 3, col!(![
            field(" Time", format!("{}/{}-{} ({}*{}) {}",
                self.0.time_point(), self.0.time_start().get(), self.0.time_end(),
                self.0.time_axis().get(), self.0.time_zoom().get(),
                if self.0.time_lock().get() { "[lock]" } else { "      " })),
            field(" Note", format!("{} ({}) {} | {}-{} ({})",
                to_note_name(self.0.note_point()), self.0.note_point(), self.0.note_len(),
                to_note_name(self.0.note_lo().get()), to_note_name(self.0.note_hi()),
                self.0.note_axis().get()))]))])))});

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
            double(("▲▼▶◀", "cursor"),  ("Ctrl", "scroll"),  ),
            double(("a",    "append"),  ("s",    "set note"),),
            double((",.",   "length"),  ("<>",   "triplet"), ),
            double(("[]",   "phrase"),  ("{}",   "order"),   ),
            double(("q",    "enqueue"), ("e",    "edit"),    ),
            double(("c",    "color"),   ("",     ""),),
        ]))
    }
    fn stats <'a> (&'a self) -> impl Render<Tui> + use<'a> {
        row!([&self.cpu, &self.res, &self.size])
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
            single(" wsad", " cell"),
            double(("p", "put"), ("g", "get")),
            double(("q", "enqueue"), ("e", "edit")),
            single(" ▲▼▶◀", " note"),
            double(("a", "append"), ("s", "set"),),
            double((",.", "length"), ("<>", "triplet"),),
            double(("[]", "phrase"), ("{}", "order"),),
        ]))
    }
    fn stats <'a> (&'a self) -> impl Render<Tui> + use<'a> {
        row!([&self.cpu, &self.res, &self.size])
    }
}
