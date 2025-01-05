use crate::*;
use super::*;
use KeyCode::{Char, Delete, Tab, Up, Down, Left, Right};
use ClockCommand::{Play, Pause};
use GrooveboxCommand as Cmd;
use MidiEditCommand::*;
use PhrasePoolCommand::*;

mod groovebox_audio;   pub use self::groovebox_audio::*;
mod groovebox_command; pub use self::groovebox_command::*;
mod groovebox_tui;     pub use self::groovebox_tui::*;

pub struct Groovebox<'a> {
    _jack: Arc<RwLock<JackConnection>>,
    pub view: EdnView<'a, Tui, Self>,

    pub player: MidiPlayer,
    pub pool: PoolModel,
    pub editor: MidiEditor,
    pub sampler: Sampler,

    pub compact: bool,
    pub size: Measure<Tui>,
    pub status: bool,
    pub note_buf: Vec<u8>,
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    pub perf: PerfModel,
}

impl<'a> Groovebox<'a> {
    pub fn new (
        jack:       &Arc<RwLock<JackConnection>>,
        midi_from:  &[impl AsRef<str>],
        midi_to:    &[impl AsRef<str>],
        audio_from: &[&[impl AsRef<str>];2],
        audio_to:   &[&[impl AsRef<str>];2],
    ) -> Usually<Self> {
        let sampler = crate::sampler::Sampler::new(jack, &"sampler", midi_from, audio_from, audio_to)?;
        let mut player = crate::midi::MidiPlayer::new(jack, &"sequencer", &midi_from, &midi_to)?;
        jack.read().unwrap().client().connect_ports(&player.midi_outs[0], &sampler.midi_in)?;
        let phrase = Arc::new(RwLock::new(MidiClip::new(
            "Clip", true, 4 * player.clock.timebase.ppq.get() as usize,
            None, Some(ItemColor::random().into())
        )));
        player.play_phrase = Some((Moment::zero(&player.clock.timebase), Some(phrase.clone())));
        Ok(Self {
            player,
            sampler,
            _jack:    jack.clone(),

            pool:     crate::pool::PoolModel::from(&phrase),
            editor:   crate::midi::MidiEditor::from(&phrase),

            compact:  true,
            status:   true,
            size:     Measure::new(),
            midi_buf: vec![vec![];65536],
            note_buf: vec![],
            perf:     PerfModel::default(),
            
            view: EdnView::new(include_str!("groovebox/groovebox.edn"))?,
        })
    }
}

has_clock!(|self: Groovebox<'a>|self.player.clock());

impl<'a> EdnLayout<'a, Tui> for Groovebox<'a> {
    fn get_bool (&self, item: &EdnItem<&str>) -> bool { todo!() }
    fn get_unit (&self, item: &EdnItem<&str>) -> u16 {
        use EdnItem::*;
        match item {
            Sym(":sample-h")  => if self.compact { 0 } else { 5 },
            Sym(":samples-w") => if self.compact { 4 } else { 11 },
            Sym(":samples-y") => if self.compact { 1 } else { 0 },
            Sym(":pool-w")    => if self.compact { 5 } else {
                let w = self.size.w(); 
                if w > 60 { 20 } else if w > 40 { 15 } else { 10 }
            },
            _ => 0
        }
    }
    fn get_content (&'a self, item: &EdnItem<&str>) -> Box<EdnRender<'a, Tui>> {
        use EdnItem::*;
        match item {
            Sym(":input-meter-l") => Box::new(Meter("L/", self.sampler.input_meter[0])),
            Sym(":input-meter-r") => Box::new(Meter("R/", self.sampler.input_meter[1])),

            Sym(":transport") => Box::new(TransportView::new(true, &self.player.clock)),
            Sym(":clip-play") => Box::new(ClipSelected::play_phrase(&self.player)),
            Sym(":clip-next") => Box::new(ClipSelected::next_phrase(&self.player)),
            Sym(":clip-edit") => Box::new(MidiEditClip(&self.editor)),
            Sym(":edit-stat") => Box::new(MidiEditStatus(&self.editor)),
            Sym(":pool-view") => Box::new(PoolView(self.compact, &self.pool)),
            Sym(":midi-view") => Box::new(&self.editor),

            Sym(":sample-view") => Box::new(SampleViewer::from_sampler(
                &self.sampler, self.editor.note_point())),
            Sym(":sample-stat") => Box::new(SamplerStatus(
                &self.sampler, self.editor.note_point())),
            Sym(":samples-view") => Box::new(SampleList::new(
                self.compact, &self.sampler, &self.editor)),

            _ => Box::new(())
        }
    }
}

/// Status bar for sequencer app
#[derive(Clone)]
pub struct GrooveboxStatus {
    pub(crate) width:   usize,
    pub(crate) cpu:     Option<String>,
    pub(crate) size:    String,
    pub(crate) playing: bool,
}
from!(|state: &Groovebox<'_>|GrooveboxStatus = {
    let samples = state.clock().chunk.load(Relaxed);
    let rate    = state.clock().timebase.sr.get();
    let buffer  = samples as f64 / rate;
    let width   = state.size.w();
    Self {
        width,
        playing: state.clock().is_rolling(),
        cpu:     state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
        size:    format!("{}x{}│", width, state.size.h()),
    }
});
render!(Tui: (self: GrooveboxStatus) => Fixed::y(2, lay!(
    Self::help(),
    Fill::xy(Align::se(Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats()))),
)));
impl GrooveboxStatus {
    fn help () -> impl Content<Tui> {
        let single = |binding, command|row!(" ", col!(
            Tui::fg(TuiTheme::yellow(), binding),
            command
        ));
        let double = |(b1, c1), (b2, c2)|col!(
            row!("  ", Tui::fg(TuiTheme::yellow(), b1), " ", c1,),
            row!("  ", Tui::fg(TuiTheme::yellow(), b2), " ", c2,),
        );
        Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(50), row!(
            single("SPACE", "play/pause"),
            double(("▲▼▶◀", "cursor"),  ("Ctrl", "scroll"),  ),
            double(("a",    "append"),  ("s",    "set note"),),
            double((",.",   "length"),  ("<>",   "triplet"), ),
            double(("[]",   "phrase"),  ("{}",   "order"),   ),
            double(("q",    "enqueue"), ("e",    "edit"),    ),
            double(("c",    "color"),   ("",     ""),),
        ))
    }
    fn stats (&self) -> impl Content<Tui> + use<'_> {
        row!(&self.cpu, &self.size)
    }
}
