use crate::*;
use ClockCommand::{Play, Pause};
use KeyCode::{Tab, Char};
use SequencerCommand as Cmd;
use MidiEditCommand::*;
use PhrasePoolCommand::*;
/// Root view for standalone `tek_sequencer`.
pub struct Sequencer {
    _jack: Arc<RwLock<JackConnection>>,

    pub pool:   PoolModel,
    pub editor: MidiEditor,
    pub player: MidiPlayer,

    pub transport: bool,
    pub selectors: bool,
    pub compact:   bool,

    pub clock:     Clock,
    pub size:      Measure<TuiOut>,
    pub status:    bool,
    pub note_buf:  Vec<u8>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub perf:      PerfModel,
}
impl Sequencer {
    pub fn new (jack: &Arc<RwLock<JackConnection>>) -> Usually<Self> {
        let clock = Clock::from(jack);
        let phrase = Arc::new(RwLock::new(MidiClip::new(
            "Clip", true, 4 * clock.timebase.ppq.get() as usize,
            None, Some(ItemColor::random().into())
        )));
        Ok(Self {
            _jack: jack.clone(),

            pool:   PoolModel::from(&phrase),
            editor: MidiEditor::from(&phrase),
            player: MidiPlayer::from((&clock, &phrase)),

            compact:   true,
            transport: true,
            selectors: true,
            size:      Measure::new(),
            midi_buf:  vec![vec![];65536],
            note_buf:  vec![],
            perf:      PerfModel::default(),
            status:    true,
            clock,
        })
    }
}
render!(TuiOut: (self: Sequencer) => self.size.of(
    Bsp::s(self.toolbar_view(),
    Bsp::n(self.selector_view(),
    Bsp::n(self.status_view(),
    Bsp::w(self.pool_view(), Fill::xy(&self.editor)))))));
impl Sequencer {
    fn toolbar_view (&self) -> impl Content<TuiOut> + use<'_> {
        Fill::x(Fixed::y(2, Align::x(TransportView::new(true, &self.player.clock))))
    }
    fn status_view (&self) -> impl Content<TuiOut> + use<'_> {
        row!(
            When(self.selectors, Bsp::e(
                self.player.play_status(),
                self.player.next_status(),
            )),
            self.editor.clip_status(),
            self.editor.edit_status(),
        )
    }
    fn selector_view (&self) -> impl Content<TuiOut> + use<'_> {
        row!(
            self.player.play_status(),
            self.player.next_status(),
            self.editor.clip_status(),
            self.editor.edit_status(),
        )
    }
    fn pool_view (&self) -> impl Content<TuiOut> + use<'_> {
        let w = self.size.w();
        let phrase_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        let pool_w = if self.pool.visible { phrase_w } else { 0 };
        let pool = Pull::y(1, Fill::y(Align::e(PoolView(self.pool.visible, &self.pool))));
        Fixed::x(pool_w, Align::e(Fill::y(PoolView(self.compact, &self.pool))))
    }
}
audio!(|self:Sequencer, client, scope|{
    // Start profiling cycle
    let t0 = self.perf.get_t0();
    // Update transport clock
    if Control::Quit == ClockAudio(self).process(client, scope) {
        return Control::Quit
    }
    // Update MIDI sequencer
    if Control::Quit == PlayerAudio(
        &mut self.player, &mut self.note_buf, &mut self.midi_buf
    ).process(client, scope) {
        return Control::Quit
    }
    // End profiling cycle
    self.perf.update(t0, scope);
    Control::Continue
});
has_size!(<TuiOut>|self:Sequencer|&self.size);
has_clock!(|self:Sequencer|&self.clock);
has_phrases!(|self:Sequencer|self.pool.phrases);
has_editor!(|self:Sequencer|self.editor);
handle!(TuiIn: |self:Sequencer,input|SequencerCommand::execute_with_state(self, input.event()));
#[derive(Clone, Debug)] pub enum SequencerCommand {
    Compact(bool),
    History(isize),
    Clock(ClockCommand),
    Pool(PoolCommand),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
}
keymap!(KEYS_SEQUENCER = |state: Sequencer, input: Event| SequencerCommand {
    // TODO: k: toggle on-screen keyboard
    ctrl(key(Char('k'))) => { todo!("keyboard") },
    // Transport: Play/pause
    key(Char(' ')) => Cmd::Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),
    // Transport: Play from start or rewind to start
    shift(key(Char(' '))) => Cmd::Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),
    // u: undo
    key(Char('u')) => Cmd::History(-1),
    // Shift-U: redo
    key(Char('U')) => Cmd::History( 1),
    // Tab: Toggle compact mode
    key(Tab) => Cmd::Compact(!state.compact),
    // q: Enqueue currently edited phrase
    key(Char('q')) => Cmd::Enqueue(Some(state.pool.phrase().clone())),
    // 0: Enqueue phrase 0 (stop all)
    key(Char('0')) => Cmd::Enqueue(Some(state.phrases()[0].clone())),
    // e: Toggle between editing currently playing or other phrase
    key(Char('e'))  => if let Some((_, Some(playing))) = state.player.play_phrase() {
        let editing  = state.editor.phrase().as_ref().map(|p|p.read().unwrap().clone());
        let selected = state.pool.phrase().clone();
        Cmd::Editor(Show(Some(if Some(selected.read().unwrap().clone()) != editing {
            selected
        } else {
            playing.clone()
        })))
    } else {
        return None
    }
}, if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    Cmd::Editor(command)
} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    Cmd::Pool(command)
} else {
    return None
});
command!(|self: SequencerCommand, state: Sequencer|match self {
    Self::Enqueue(phrase) => {
        state.player.enqueue_next(phrase.as_ref());
        None
    },
    Self::Pool(cmd) => match cmd {
        // autoselect: automatically load selected phrase in editor
        PoolCommand::Select(_) => {
            let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            state.editor.set_phrase(Some(state.pool.phrase()));
            undo
        },
        // update color in all places simultaneously
        PoolCommand::Phrase(SetColor(index, _)) => {
            let undo = cmd.delegate(&mut state.pool, Self::Pool)?;
            state.editor.set_phrase(Some(state.pool.phrase()));
            undo
        },
        _ => cmd.delegate(&mut state.pool, Self::Pool)?
    },
    Self::Editor(cmd) => cmd.delegate(&mut state.editor,  Self::Editor)?,
    Self::Clock(cmd)  => cmd.delegate(state, Self::Clock)?,
    Self::History(delta) => {
        todo!("undo/redo")
    },
    Self::Compact(compact) => if state.compact != compact {
        state.compact = compact;
        Some(Self::Compact(!compact))
    } else {
        None
    },
});

/// Status bar for sequencer app
#[derive(Clone)]
pub struct SequencerStatus {
    pub(crate) width:   usize,
    pub(crate) cpu:     Option<Arc<str>>,
    pub(crate) size:    Arc<str>,
    pub(crate) playing: bool,
}
from!(|state:&Sequencer|SequencerStatus = {
    let samples = state.clock.chunk.load(Relaxed);
    let rate    = state.clock.timebase.sr.get();
    let buffer  = samples as f64 / rate;
    let width   = state.size.w();
    Self {
        width,
        playing: state.clock.is_rolling(),
        cpu:  state.perf.percentage().map(|cpu|format!("│{cpu:.01}%").into()),
        size: format!("{}x{}│", width, state.size.h()).into(),
    }
});
render!(TuiOut: (self: SequencerStatus) => Fixed::y(2, lay!(
    Self::help(),
    Fill::xy(Align::se(Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), self.stats()))),
)));
impl SequencerStatus {
    fn help () -> impl Content<TuiOut> {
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
    fn stats (&self) -> impl Content<TuiOut> + use<'_> {
        row!(&self.cpu, &self.size)
    }
}

