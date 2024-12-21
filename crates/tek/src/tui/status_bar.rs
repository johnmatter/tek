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
    let samples = state.clock.chunk.load(Ordering::Relaxed);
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
from!(|state:&ArrangerTui|SequencerStatus = {
    let samples = state.clock.chunk.load(Ordering::Relaxed);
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
            double(("  ✣", "cursor"),  ("C-✣", "scroll"),  ),
            double(("a",   "append"),  ("s",   "set note"),),
            double((",.",  "note"),    ("<>",  "triplet"), ),
            double(("[]",  "phrase"),  ("{}",  "order"),   ),
            double(("q",   "enqueue"), ("e",   "edit"),    ),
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

//impl Bar for ArrangerStatus {
    //type State = (ArrangerFocus, ArrangerSelection, bool);
    //fn hotkey_fg () -> Color where Self: Sized {
        //TuiTheme::HOTKEY_FG
    //}
    //fn update (&mut self, (focused, selected, entered): &Self::State) {
        //*self = match focused {
            ////ArrangerFocus::Menu => { todo!() },
            //ArrangerFocus::Transport(_) => ArrangerStatus::Transport,
            //ArrangerFocus::Arranger   => match selected {
                //ArrangerSelection::Mix        => ArrangerStatus::ArrangerMix,
                //ArrangerSelection::Track(_)   => ArrangerStatus::ArrangerTrack,
                //ArrangerSelection::Scene(_)   => ArrangerStatus::ArrangerScene,
                //ArrangerSelection::Clip(_, _) => ArrangerStatus::ArrangerClip,
            //},
            //ArrangerFocus::Phrases      => ArrangerStatus::PhrasePool,
            //ArrangerFocus::PhraseEditor => match entered {
                //true  => ArrangerStatus::PhraseEdit,
                //false => ArrangerStatus::PhraseView,
            //},
        //}
    //}
//}

//render!(<Tui>|self: ArrangerStatus|{

    //let label = match self {
        //Self::Transport     => "TRANSPORT",
        //Self::ArrangerMix   => "PROJECT",
        //Self::ArrangerTrack => "TRACK",
        //Self::ArrangerScene => "SCENE",
        //Self::ArrangerClip  => "CLIP",
        //Self::PhrasePool    => "SEQ LIST",
        //Self::PhraseView    => "VIEW SEQ",
        //Self::PhraseEdit    => "EDIT SEQ",
    //};

    //let status_bar_bg = TuiTheme::status_bar_bg();

    //let mode_bg = TuiTheme::mode_bg();
    //let mode_fg = TuiTheme::mode_fg();
    //let mode    = Tui::fg(mode_fg, Tui::bg(mode_bg, Tui::bold(true, format!(" {label} "))));

    //let commands = match self {
        //Self::ArrangerMix => Self::command(&[
            //["", "c",     "olor"],
            //["", "<>",    "resize"],
            //["", "+-",    "zoom"],
            //["", "n",     "ame/number"],
            //["", "Enter", " stop all"],
        //]),
        //Self::ArrangerClip => Self::command(&[
            //["",   "g",    "et"],
            //["",   "s",    "et"],
            //["",   "a",    "dd"],
            //["",   "i",    "ns"],
            //["",   "d",    "up"],
            //["",   "e",    "dit"],
            //["",   "c",    "olor"],
            //["re", "n",    "ame"],
            //["",   ",.",   "select"],
            //["", "Enter",  " launch"],
        //]),
        //Self::ArrangerTrack => Self::command(&[
            //["re", "n",     "ame"],
            //["",   ",.",    "resize"],
            //["",   "<>",    "move"],
            //["",   "i",     "nput"],
            //["",   "o",     "utput"],
            //["",   "m",     "ute"],
            //["",   "s",     "olo"],
            //["",   "Del",   "ete"],
            //["",   "Enter", " stop"],
        //]),
        //Self::ArrangerScene => Self::command(&[
            //["re", "n",     "ame"],
            //["",   "Del",   "ete"],
            //["",   "Enter", " launch"],
        //]),
        //Self::PhrasePool => Self::command(&[
            //["",     "a",   "ppend"],
            //["",     "i",   "nsert"],
            //["",     "d",   "uplicate"],
            //["",     "Del", "ete"],
            //["",     "c",   "olor"],
            //["re",   "n",   "ame"],
            //["leng", "t",   "h"],
            //["",     ",.",  "move"],
            //["",     "+-",  "resize view"],
        //]),
        //Self::PhraseView => Self::command(&[
            //["", "enter",            " edit"],
            //["", "arrows/pgup/pgdn", " scroll"],
            //["", "+=",               "zoom"],
        //]),
        //Self::PhraseEdit => Self::command(&[
            //["", "esc", " exit"],
            //["", "a",   "ppend"],
            //["", "s",   "et"],
            //["", "][",  "length"],
            //["", "+-",  "zoom"],
        //]),
        //_ => Self::command(&[])
    //};

    ////let commands = commands.iter().reduce(String::new(), |s, (a, b, c)| format!("{s} {a}{b}{c}"));
    //Tui::bg(status_bar_bg, Fill::w(row!([mode, commands])))

//});

/// Status bar for arranger app
#[derive(Copy, Clone, Debug)]
pub enum ArrangerStatus {
    Transport,
    ArrangerMix,
    ArrangerTrack,
    ArrangerScene,
    ArrangerClip,
    PhrasePool,
    PhraseView,
    PhraseEdit,
}
