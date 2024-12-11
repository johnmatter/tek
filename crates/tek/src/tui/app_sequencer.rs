use crate::{*, api::ClockCommand::{Play, Pause}};
use KeyCode::{Tab, BackTab, Char, Enter};
use SequencerCommand::*;
use SequencerFocus::*;
use PhraseCommand::*;

/// Create app state from JACK handle.
impl TryFrom<&Arc<RwLock<JackClient>>> for SequencerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {

        let clock = ClockModel::from(jack);

        let mut phrase = Phrase::default();
        phrase.name  = "New".into();
        phrase.color = ItemColor::random().into();
        phrase.set_length(384);

        let mut phrases = PhraseListModel::default();
        let phrase = Arc::new(RwLock::new(phrase));
        phrases.phrases.push(phrase.clone());
        phrases.phrase.store(1, Ordering::Relaxed);

        let mut editor = PhraseEditorModel::default();
        editor.show_phrase(Some(phrase.clone()));

        let mut player = PhrasePlayerModel::from(&clock);
        player.play_phrase = Some((Moment::zero(&clock.timebase), Some(phrase)));

        Ok(Self {
            clock,
            phrases,
            player,
            editor,
            jack:     jack.clone(),
            size:     Measure::new(),
            cursor:   (0, 0),
            entered:  false,
            split:    20,
            midi_buf: vec![vec![];65536],
            note_buf: vec![],
            perf:     PerfModel::default(),
            focus:    SequencerFocus::PhraseEditor
        })

    }
}

/// Root view for standalone `tek_sequencer`.
pub struct SequencerTui {
    pub jack:     Arc<RwLock<JackClient>>,
    pub clock:    ClockModel,
    pub phrases:  PhraseListModel,
    pub player:   PhrasePlayerModel,
    pub editor:   PhraseEditorModel,
    pub size:     Measure<Tui>,
    pub cursor:   (usize, usize),
    pub split:    u16,
    pub entered:  bool,
    pub note_buf: Vec<u8>,
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    pub focus:    SequencerFocus,
    pub perf:     PerfModel,
}

impl JackApi for SequencerTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl Audio for SequencerTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        // Start profiling cycle
        let t0 = self.perf.get_t0();

        // Update transport clock
        if ClockAudio(self).process(client, scope) == Control::Quit {
            return Control::Quit
        }

        // Update MIDI sequencer
        if PlayerAudio(
            &mut self.player,
            &mut self.note_buf,
            &mut self.midi_buf,
        ).process(client, scope) == Control::Quit {
            return Control::Quit
        }

        // Update sequencer playhead indicator
        //self.now().set(0.);
        //if let Some((ref started_at, Some(ref playing))) = self.player.play_phrase {
            //let phrase = phrase.read().unwrap();
            //if *playing.read().unwrap() == *phrase {
                //let pulse = self.current().pulse.get();
                //let start = started_at.pulse.get();
                //let now   = (pulse - start) % phrase.length as f64;
                //self.now().set(now);
            //}
        //}
        // End profiling cycle
        self.perf.update(t0, scope);

        Control::Continue
    }
}

render!(|self: SequencerTui|lay!([self.size, Tui::split_up(false, 1,
    Tui::fill_xy(SequencerStatusBar::from(self)),
    Tui::split_left(false, 20,
        Tui::fixed_x(20, Tui::split_down(false, 4, col!([
            PhraseSelector::play_phrase(&self.player, false, true),
            PhraseSelector::next_phrase(&self.player, false, true),
        ]), Tui::split_up(false, 2,
            PhraseSelector::edit_phrase(&self.editor.phrase, self.focused() == SequencerFocus::PhraseEditor, true),
            PhraseListView::from(self),
        ))),
        col!([
            Tui::fixed_y(2, TransportView::from((
                self,
                self.player.play_phrase().as_ref().map(|(_,p)|p.as_ref().map(|p|p.read().unwrap().color)).flatten(),
                if let SequencerFocus::Transport(_) = self.focus {
                    true
                } else {
                    false
                }
            ))),
            PhraseView::from(self)
        ]),
    )
)]));

impl HasClock for SequencerTui {
    fn clock (&self) -> &ClockModel {
        &self.clock
    }
}

impl HasPhrases for SequencerTui {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases.phrases
    }
}

impl HasEditor for SequencerTui {
    fn editor (&self) -> &PhraseEditorModel {
        &self.editor
    }
    fn editor_focused (&self) -> bool {
        self.focused() == SequencerFocus::PhraseEditor
    }
    fn editor_entered (&self) -> bool {
        true
    }
}

impl HasFocus for SequencerTui {
    type Item = SequencerFocus;
    /// Get the currently focused item.
    fn focused (&self) -> Self::Item {
        self.focus
    }
    /// Get the currently focused item.
    fn set_focused (&mut self, to: Self::Item) {
        self.focus = to
    }
}

/// Sections in the sequencer app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SequencerFocus {
    /// The transport (toolbar) is focused
    Transport(TransportFocus),
    /// The phrase list (pool) is focused
    PhraseList,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

impl Into<Option<TransportFocus>> for SequencerFocus {
    fn into (self) -> Option<TransportFocus> {
        if let Self::Transport(transport) = self {
            Some(transport)
        } else {
            None
        }
    }
}

impl From<&SequencerTui> for Option<TransportFocus> {
    fn from (state: &SequencerTui) -> Self {
        match state.focus {
            Transport(focus) => Some(focus),
            _ => None
        }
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

impl Handle<Tui> for SequencerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerCommand::execute_with_state(self, i)
    }
}

#[derive(Clone, Debug)]
pub enum SequencerCommand {
    Focus(FocusCommand<SequencerFocus>),
    Clock(ClockCommand),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
    Enqueue(Option<Arc<RwLock<Phrase>>>),
}

impl Command<SequencerTui> for SequencerCommand {
    fn execute (self, state: &mut SequencerTui) -> Perhaps<Self> {
        Ok(match self {
            Self::Focus(cmd)   => cmd.execute(state)?.map(Focus),
            Self::Phrases(cmd) => cmd.execute(&mut state.phrases)?.map(Phrases),
            Self::Editor(cmd)  => cmd.execute(&mut state.editor)?.map(Editor),
            Self::Clock(cmd)   => cmd.execute(state)?.map(Clock),
            Self::Enqueue(phrase) => {
                state.player.enqueue_next(phrase.as_ref());
                None
            },
        })
    }
}

impl Command<SequencerTui> for FocusCommand<SequencerFocus> {
    fn execute (self, state: &mut SequencerTui) -> Perhaps<FocusCommand<SequencerFocus>> {
        if let FocusCommand::Set(to) = self {
            state.set_focused(to);
        }
        Ok(None)
    }
}

impl InputToCommand<Tui, SequencerTui> for SequencerCommand {
    fn input_to_command (state: &SequencerTui, input: &TuiInput) -> Option<Self> {
        to_sequencer_command(state, input)
            .or_else(||to_focus_command(input).map(Focus))
    }
}

pub fn to_sequencer_command (state: &SequencerTui, input: &TuiInput) -> Option<SequencerCommand> {
    use super::app_transport::TransportCommand;
    Some(match input.event() {

        // Transport: Play/pause
        key!(Char(' ')) =>
            Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),

        // Transport: Play from start or rewind to start
        key!(Shift-Char(' ')) =>
            Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),

        // Editor: zoom
        key!(Char('z')) | key!(Char('-')) | key!(Char('_'))| key!(Char('=')) | key!(Char('+')) =>
            Editor(PhraseCommand::input_to_command(&state.editor, input)?),

        // List: select phrase to edit, change color
        key!(Char('[')) | key!(Char(']')) | key!(Char('c')) =>
            Phrases(PhrasesCommand::input_to_command(&state.phrases, input)?),

        // Enqueue currently edited phrase
        key!(Enter) =>
            Enqueue(Some(state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone())),

        // Switch between editor and list
        key!(Tab) | key!(BackTab) | key!(Shift-Tab) | key!(Shift-BackTab) => match state.focus {
            PhraseEditor => SequencerCommand::Focus(FocusCommand::Set(PhraseList)),
            _ => SequencerCommand::Focus(FocusCommand::Set(PhraseList)),
        }

        // Delegate to focused control:
        _ => match state.focus {
            PhraseEditor => Editor(PhraseCommand::input_to_command(&state.editor, input)?),
            PhraseList   => Phrases(PhrasesCommand::input_to_command(&state.phrases, input)?),
            Transport(_) => match to_transport_command(state, input)? {
                TransportCommand::Clock(command) => Clock(command),
                _ => return None,
            },
        }

    })
}

impl TransportControl<SequencerFocus> for SequencerTui {
    fn transport_focused (&self) -> Option<TransportFocus> {
        match self.focus {
            SequencerFocus::Transport(focus) => Some(focus),
            _ => None
        }
    }
}
