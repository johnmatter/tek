use crate::{*, api::ClockCommand::{Play, Pause}};
use KeyCode::{Tab, BackTab, Char};
use SequencerCommand::*;
use PhraseCommand::*;
use PhrasePoolCommand::*;

/// Create app state from JACK handle.
impl TryFrom<&Arc<RwLock<JackClient>>> for SequencerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        let clock = ClockModel::from(jack);
        let phrase = Arc::new(RwLock::new(Phrase::new(
            "New",
            true,
            4 * clock.timebase.ppq.get() as usize,
            None,
            Some(ItemColor::random().into())
        )));
        Ok(Self {
            _jack:     jack.clone(),
            phrases:   PhraseListModel::from(&phrase),
            editor:    PhraseEditorModel::from(&phrase),
            player:    PhrasePlayerModel::from((&clock, &phrase)),
            clock,
            size:      Measure::new(),
            midi_buf:  vec![vec![];65536],
            note_buf:  vec![],
            perf:      PerfModel::default(),
            show_pool: true,
        })

    }
}

/// Root view for standalone `tek_sequencer`.
pub struct SequencerTui {
    _jack: Arc<RwLock<JackClient>>,
    pub(crate) clock:     ClockModel,
    pub(crate) phrases:   PhraseListModel,
    pub(crate) player:    PhrasePlayerModel,
    pub(crate) editor:    PhraseEditorModel,
    pub(crate) size:      Measure<Tui>,
    pub(crate) show_pool: bool,
    pub(crate) note_buf:  Vec<u8>,
    pub(crate) midi_buf:  Vec<Vec<Vec<u8>>>,
    pub(crate) perf:      PerfModel,
}

#[derive(Clone, Debug)]
pub enum SequencerCommand {
    Clock(ClockCommand),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
    Enqueue(Option<Arc<RwLock<Phrase>>>),
    ShowPool(bool),
}

impl Command<SequencerTui> for SequencerCommand {
    fn execute (self, state: &mut SequencerTui) -> Perhaps<Self> {
        Ok(match self {
            Self::Phrases(cmd) => {
                let mut default = |cmd: PhrasesCommand|cmd.execute(&mut state.phrases).map(|x|x.map(Phrases));
                match cmd {
                    // autoselect: automatically load selected phrase in editor
                    PhrasesCommand::Select(_) => {
                        let undo = default(cmd)?;
                        state.editor.set_phrase(Some(state.phrases.phrase()));
                        undo
                    },
                    // update color in all places simultaneously
                    PhrasesCommand::Phrase(SetColor(index, _)) => {
                        let undo = default(cmd)?;
                        state.editor.set_phrase(Some(state.phrases.phrase()));
                        undo
                    },
                    _ => default(cmd)?
                }
            },
            Self::Editor(cmd)  => {
                let default = ||cmd.execute(&mut state.editor).map(|x|x.map(Editor));
                match cmd {
                    _ => default()?
                }
            },
            Self::Clock(cmd)   => cmd.execute(state)?.map(Clock),
            Self::Enqueue(phrase) => {
                state.player.enqueue_next(phrase.as_ref());
                None
            },
            Self::ShowPool(value) => {
                state.show_pool = value;
                None
            }
        })
    }
}

impl InputToCommand<Tui, SequencerTui> for SequencerCommand {
    fn input_to_command (state: &SequencerTui, input: &TuiInput) -> Option<Self> {
        Some(match input.event() {
            // TODO: u: undo
            key_pat!(Char('u')) => { todo!("undo") },
            // TODO: Shift-U: redo
            key_pat!(Char('U')) => { todo!("redo") },
            // TODO: k: toggle on-screen keyboard
            key_pat!(Ctrl-Char('k')) => { todo!("keyboard") },
            // Tab: Toggle visibility of phrase pool column
            key_pat!(Tab) => ShowPool(!state.show_pool),
            // q: Enqueue currently edited phrase
            key_pat!(Char('q')) => Enqueue(Some(state.phrases.phrase().clone())),
            // 0: Enqueue phrase 0 (stop all)
            key_pat!(Char('0')) => Enqueue(Some(state.phrases.phrases()[0].clone())),
            // e: Toggle between editing currently playing or other phrase
            key_pat!(Char('e')) => if let Some((_, Some(playing))) = state.player.play_phrase() {
                let editing  = state.editor.phrase().as_ref().map(|p|p.read().unwrap().clone());
                let selected = state.phrases.phrase().clone();
                Editor(Show(Some(if Some(selected.read().unwrap().clone()) != editing {
                    selected
                } else {
                    playing.clone()
                })))
            } else {
                return None
            },

            // Transport: Play/pause
            key_pat!(Char(' ')) => Clock(if state.clock().is_stopped() {
                Play(None) } else { Pause(None) }),

            // Transport: Play from start or rewind to start
            key_pat!(Shift-Char(' ')) => Clock(if state.clock().is_stopped() {
                Play(Some(0)) } else { Pause(Some(0)) }),

            // For the rest, use the default keybindings of the components.
            // The ones defined above supersede them.
            _ => if let Some(command) = PhraseCommand::input_to_command(&state.editor, input) {
                Editor(command)
            } else if let Some(command) = PhrasesCommand::input_to_command(&state.phrases, input) {
                Phrases(command)
            } else {
                return None
            }
        })
    }
}

audio!(|self:SequencerTui, client, scope|{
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

render!(|self: SequencerTui|{
    let w           = self.size.w();
    let phrase_w    = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
    let pool_w      = if self.show_pool { phrase_w } else { 0 };
    let pool        = Tui::fill_y(Tui::at_e(PhraseListView(&self.phrases)));
    let with_pool   = move|x|Tui::split_w(false, pool_w, pool, x);
    let with_status = |x|Tui::split_n(false, 2, SequencerStatusBar::from(self), x);
    let with_bar    = |x|Tui::split_n(false, 3, PhraseEditStatus(&self.editor), x);
    let with_size   = |x|lay!([self.size, x]);
    let editor      = with_bar(with_pool(Tui::fill_xy(&self.editor)));
    let color       = self.player.play_phrase().as_ref().map(|(_,p)|p.as_ref().map(|p|p.read().unwrap().color)).flatten().clone();
    let play        = Tui::fixed_xy(5, 2, PlayPause(self.clock.is_rolling()));
    let transport   = Tui::fixed_y(2, TransportView::from((self, color, true)));
    let toolbar     = row!([play, col!([
        PhraseSelector::play_phrase(&self.player),
        PhraseSelector::next_phrase(&self.player),
    ]), transport]);
    with_size(with_status(col!([ toolbar, editor, ])))
});

has_size!(<Tui>|self:SequencerTui|&self.size);
has_clock!(|self:SequencerTui|&self.clock);
has_phrases!(|self:SequencerTui|self.phrases.phrases);
has_editor!(|self:SequencerTui|self.editor);

pub struct PhraseSelector {
    pub(crate) title: &'static str,
    pub(crate) name:  String,
    pub(crate) color: ItemPalette,
    pub(crate) time:  String,
}

// TODO: Display phrases always in order of appearance
render!(|self: PhraseSelector|Tui::fixed_xy(24, 1, row!([
    Tui::fg(self.color.lighter.rgb, Tui::bold(true, &self.title)),
    Tui::fg_bg(self.color.lighter.rgb, self.color.base.rgb, row!([
        format!("{:8}", &self.name[0..8.min(self.name.len())]),
        Tui::bg(self.color.dark.rgb, &self.time),
    ])),
])));

impl PhraseSelector {
    // beats elapsed
    pub fn play_phrase <T: HasPlayPhrase + HasClock> (state: &T) -> Self {
        let (name, color) = if let Some((_, Some(phrase))) = state.play_phrase() {
            let Phrase { ref name, color, .. } = *phrase.read().unwrap();
            (name.clone(), color)
        } else {
            ("".to_string(), ItemPalette::from(TuiTheme::g(64)))
        };
        let time = if let Some(elapsed) = state.pulses_since_start_looped() {
            format!("+{:>}", state.clock().timebase.format_beats_0(elapsed))
        } else {
            String::from("        ")
        };
        Self { title: "  Now|", time, name, color, }
    }
    // beats until switchover
    pub fn next_phrase <T: HasPlayPhrase> (state: &T) -> Self {
        let (time, name, color) = if let Some((t, Some(phrase))) = state.next_phrase() {
            let Phrase { ref name, color, .. } = *phrase.read().unwrap();
            let time = {
                let target  = t.pulse.get();
                let current = state.clock().playhead.pulse.get();
                if target > current {
                    let remaining = target - current;
                    format!("-{:>}", state.clock().timebase.format_beats_0(remaining))
                } else {
                    String::new()
                }
            };
            (time, name.clone(), color)
        } else if let Some((_, Some(phrase))) = state.play_phrase() {
            let phrase = phrase.read().unwrap();
            if phrase.loop_on {
                ("       ".into(), phrase.name.clone(), phrase.color.clone())
            } else {
                ("       ".into(), "        ".into(), TuiTheme::g(64).into())
            }
        } else {
            ("        ".into(), "        ".into(), TuiTheme::g(64).into())
        };
        Self { title: " Next|", time, name, color, }
    }
    pub fn edit_phrase (phrase: &Option<Arc<RwLock<Phrase>>>) -> Self {
        let (time, name, color) = if let Some(phrase) = phrase {
            let phrase = phrase.read().unwrap();
            (format!("{}", phrase.length), phrase.name.clone(), phrase.color)
        } else {
            ("".to_string(), "       ".to_string(), ItemPalette::from(TuiTheme::g(64)))
        };
        Self { title: "Editing:", time, name, color }
    }
}

impl HasPhraseList for SequencerTui {
    fn phrases_focused (&self) -> bool {
        true
    }
    fn phrases_entered (&self) -> bool {
        true
    }
    fn phrases_mode (&self) -> &Option<PhraseListMode> {
        &self.phrases.mode
    }
    fn phrase_index (&self) -> usize {
        self.phrases.phrase.load(Ordering::Relaxed)
    }
}

impl Handle<Tui> for SequencerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerCommand::execute_with_state(self, i)
    }
}

/// Status bar for sequencer app
#[derive(Clone)]
pub struct SequencerStatusBar {
    pub(crate) width:   usize,
    pub(crate) cpu:     Option<String>,
    pub(crate) size:    String,
    pub(crate) res:     String,
    pub(crate) playing: bool,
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
    }
}

render!(|self: SequencerStatusBar|Tui::fixed_y(2, lay!([
    {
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
    },
    Tui::fill_xy(Tui::at_se({
        Tui::fg_bg(TuiTheme::orange(), TuiTheme::g(25), row!([
            &self.cpu,
            &self.res,
            &self.size,
        ]))
    })),
])));
