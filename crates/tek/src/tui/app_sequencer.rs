use crate::{*, api::ClockCommand::{Play, Pause}};
use super::phrase_editor::PhraseCommand::Show;
use super::app_transport::TransportCommand;
use KeyCode::{Char, Enter};
use SequencerCommand::*;
use SequencerFocus::*;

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
            focus:    FocusState::Entered(SequencerFocus::PhraseEditor)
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
    pub focus:    FocusState<SequencerFocus>,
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
    Tui::split_down(false, 2,
        TransportView::from((
            self,
            self.player.play_phrase().as_ref().map(|(_,p)|p.as_ref().map(|p|p.read().unwrap().color)).flatten(),
            if let SequencerFocus::Transport(_) = self.focus.inner() {
                true
            } else {
                false
            }
        )),
        Tui::split_left(false, 20,
            Tui::fixed_x(20, Tui::split_down(false, 4, col!([
                PhraseSelector::play_phrase(
                    &self.player, self.focused() == SequencerFocus::PhrasePlay, self.entered()
                ),
                PhraseSelector::next_phrase(
                    &self.player, self.focused() == SequencerFocus::PhraseNext, self.entered()
                ),
            ]), Tui::split_up(false, 2,
                PhraseSelector::edit_phrase(
                    &self.editor.phrase, self.focused() == SequencerFocus::PhraseEditor, self.entered()
                ),
                PhraseListView::from(self),
            ))),
            PhraseView::from(self)
        )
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
        self.entered() && self.editor_focused()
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

    PhrasePlay,
    PhraseNext,
}

impl From<&SequencerTui> for Option<TransportFocus> {
    fn from (state: &SequencerTui) -> Self {
        match state.focus.inner() {
            Transport(focus) => Some(focus),
            _ => None
        }
    }
}

impl_focus!(SequencerTui SequencerFocus [
    //&[
        //Menu,
        //Menu,
        //Menu,
        //Menu,
        //Menu,
    //],
    &[
        Transport(TransportFocus::PlayPause),
        Transport(TransportFocus::Bpm),
        Transport(TransportFocus::Sync),
        Transport(TransportFocus::Quant),
        Transport(TransportFocus::Clock),
    ],
    //&[
        //PhrasePlay,
        //PhrasePlay,
        //PhraseEditor,
        //PhraseEditor,
        //PhraseEditor,
    //],
    //&[
        //PhraseNext,
        //PhraseNext,
        //PhraseEditor,
        //PhraseEditor,
        //PhraseEditor,
    //],
    &[
        PhraseList,
        PhraseList,
        PhraseEditor,
        PhraseEditor,
        PhraseEditor,
    ],
] => [self: {
    if self.focus.is_entered() && self.focus.inner() == PhraseEditor {
        self.editor.edit_mode = PhraseEditMode::Note
    } else {
        self.editor.edit_mode = PhraseEditMode::Scroll
    }
}]);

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
                PhrasePlay           => " TO PLAY ",
                PhraseNext           => " UP NEXT ",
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
                PhraseList => if state.entered() {
                    &[
                        ("", "↕",  " pick"),
                        ("", ".,", " move"),
                        ("", "⏎",  " play"),
                        ("", "e",  " edit"),
                    ]
                } else {
                    default_help
                },
                PhraseEditor => match state.editor.edit_mode {
                    PhraseEditMode::Note   => &[
                        ("", "✣", " cursor"),
                    ],
                    PhraseEditMode::Scroll => &[
                        ("", "✣", " scroll"),
                    ],
                }
                _ => if state.entered() {
                    &[
                        ("", "Esc", " exit")
                    ]
                } else {
                    default_help
                }
            }
        }
    }
}

render!(|self: SequencerStatusBar|{
    lay!(|add|if self.width > 60 {
        add(&row!(![
            SequencerMode::from(self),
            SequencerStats::from(self),
        ]))
    } else {
        add(&col!(![
            SequencerMode::from(self),
            SequencerStats::from(self),
        ]))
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
    Focus(FocusCommand),
    Clock(ClockCommand),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
    Enqueue(Option<Arc<RwLock<Phrase>>>),
    //Clear,
    //Undo,
    //Redo,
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
            //Self::Undo  => { todo!() },
            //Self::Redo  => { todo!() },
            //Self::Clear => { todo!() },
        })
    }
}

impl InputToCommand<Tui, SequencerTui> for SequencerCommand {
    fn input_to_command (state: &SequencerTui, input: &TuiInput) -> Option<Self> {
        if state.entered() {
            to_sequencer_command(state, input)
                .or_else(||to_focus_command(input).map(SequencerCommand::Focus))
        } else {
            to_focus_command(input).map(SequencerCommand::Focus)
                .or_else(||to_sequencer_command(state, input))
        }.or_else(||Some({
            let time_zoom = state.editor.view_mode.time_zoom();
            let next_zoom = next_note_length(time_zoom);
            let prev_zoom = prev_note_length(time_zoom);
            match input.event() {
                key!(Char('-')) => SequencerCommand::Editor(PhraseCommand::SetTimeZoom(next_zoom)),
                key!(Char('_')) => SequencerCommand::Editor(PhraseCommand::SetTimeZoom(next_zoom)),
                key!(Char('=')) => SequencerCommand::Editor(PhraseCommand::SetTimeZoom(prev_zoom)),
                key!(Char('+')) => SequencerCommand::Editor(PhraseCommand::SetTimeZoom(prev_zoom)),
                key!(Char('c')) => SequencerCommand::Phrases(
                    PhrasesCommand::input_to_command(&state.phrases, input)?,
                ),
                _ => return None
            }
        }))
    }
}

pub fn to_sequencer_command (state: &SequencerTui, input: &TuiInput) -> Option<SequencerCommand> {
    let stopped = state.clock().is_stopped();
    Some(match input.event() {
        // Play/pause
        key!(Char(' ')) => Clock(if stopped { Play(None) } else { Pause(None) }),
        // Play from start/rewind to start
        key!(Shift-Char(' ')) => Clock(if stopped { Play(Some(0)) } else { Pause(Some(0)) }),
        // Edit phrase
        key!(Char('e')) => match state.focused() {
            PhrasePlay => Editor(Show(
                state.player.play_phrase().as_ref().map(|x|x.1.as_ref()).flatten().map(|x|x.clone())
            )),
            PhraseNext => Editor(Show(
                state.player.next_phrase().as_ref().map(|x|x.1.as_ref()).flatten().map(|x|x.clone())
            )),
            PhraseList => Editor(Show(
                Some(state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone())
            )),
            _ => return None,
        },
        _ => match state.focused() {
            Transport(_) => match TransportCommand::input_to_command(state, input)? {
                TransportCommand::Clock(command) => Clock(command),
                _ => return None,
            },
            PhraseEditor => Editor(
                PhraseCommand::input_to_command(&state.editor, input)?
            ),
            PhraseList => match input.event() {
                key!(Enter) => Enqueue(Some(
                    state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone()
                )),
                _ => Phrases(
                    PhrasesCommand::input_to_command(&state.phrases, input)?
                ),
            }
            _ => return None
        }
    })
}
