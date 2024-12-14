use crate::{*, api::ClockCommand::{Play, Pause}};
use KeyCode::{Tab, BackTab, Char};
use SequencerCommand::*;
use SequencerFocus::*;
use PhraseCommand::*;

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
            jack:     jack.clone(),
            phrases:  PhraseListModel::from(&phrase),
            editor:   PhraseEditorModel::from(&phrase),
            player:   PhrasePlayerModel::from((&clock, &phrase)),
            clock,
            size:     Measure::new(),
            cursor:   (0, 0),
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
    pub note_buf: Vec<u8>,
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    pub focus:    SequencerFocus,
    pub perf:     PerfModel,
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
        // Focus commands can be received but are ignored.
        //if let FocusCommand::Set(to) = self {
            //state.set_focused(to);
        //}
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

        // Enqueue currently edited phrase
        key_pat!(Char('q')) => Enqueue(Some(
            state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone()
        )),

        // 0: Enqueue phrase 0 (stop all)
        key_pat!(Char('0')) => Enqueue(Some(
            state.phrases.phrases[0].clone()
        )),

        // E: Toggle between editing currently playing or other phrase
        key_pat!(Char('e')) => if let Some((_, Some(playing_phrase))) = state.player.play_phrase() {
            let editing_phrase  = state.editor.phrase().as_ref().map(|p|p.read().unwrap().clone());
            let selected_phrase = state.phrases.phrase().clone();
            if Some(selected_phrase.read().unwrap().clone()) != editing_phrase {
                Editor(Show(Some(selected_phrase)))
            } else {
                Editor(Show(Some(playing_phrase.clone())))
            }
        } else {
            return None
        },

        // Transport: Play/pause
        key_pat!(Char(' ')) => Clock(if state.clock().is_stopped() {
            Play(None)
        } else {
            Pause(None)
        }),

        // Transport: Play from start or rewind to start
        key_pat!(Shift-Char(' ')) => Clock(if state.clock().is_stopped() {
            Play(Some(0))
        } else {
            Pause(Some(0))
        }),

        // Delegate to components:
        _ => if let Some(command) = PhraseCommand::input_to_command(&state.editor, input) {
            Editor(command)
        } else if let Some(command) = PhrasesCommand::input_to_command(&state.phrases, input) {
            Phrases(command)
        } else {
            return None
        }

    })
}

audio!(|self:SequencerTui,client,scope|{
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

render!(|self: SequencerTui|lay!([self.size, Tui::split_n(false, 3,
    Tui::fill_xy(col!([
        PhraseEditStatus(&self.editor),
        SequencerStatusBar::from(self)
    ])),
    Tui::split_e(false, if self.size.w() > 60 {
        20
    } else if self.size.w() > 40 {
        15
    } else {
        10
    }, Tui::fixed_x(20, col!([
        PhraseSelector::play_phrase(&self.player),
        PhraseSelector::next_phrase(&self.player),
        PhraseListView::from(self),
    ])), col!([
        Tui::fixed_y(2, TransportView::from((
            self,
            self.player.play_phrase().as_ref().map(|(_,p)|p.as_ref().map(|p|p.read().unwrap().color)).flatten().clone(),
            if let SequencerFocus::Transport(_) = self.focus {
                true
            } else {
                false
            }
        ))),
        Tui::fill_xy(&self.editor)
    ]),
    )
)]));

pub struct PhraseSelector {
    pub(crate) title: &'static str,
    pub(crate) name:  String,
    pub(crate) color: ItemPalette,
    pub(crate) time:  String,
}

// TODO: Display phrases always in order of appearance
render!(|self: PhraseSelector|Tui::fixed_y(2, col!([
    lay!(move|add|{
        add(&Tui::push_x(1, Tui::fg(TuiTheme::g(240), self.title)))?;
        add(&Tui::bg(self.color.base.rgb, Tui::fill_x(Tui::inset_x(1, Tui::fill_x(Tui::at_e(
            Tui::fg(self.color.lightest.rgb, &self.time)))))))?;
        Ok(())
    }),
    Tui::bg(self.color.base.rgb,
        Tui::fg(self.color.lightest.rgb,
            Tui::bold(true, self.name.clone()))),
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
            String::from("")
        };
        Self { title: "Now:", time, name, color, }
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
        } else {
            ("".into(), "".into(), TuiTheme::g(64).into())
        };
        Self { title: "Next:", time, name, color, }
    }
    pub fn edit_phrase (phrase: &Option<Arc<RwLock<Phrase>>>) -> Self {
        let (time, name, color) = if let Some(phrase) = phrase {
            let phrase = phrase.read().unwrap();
            (format!("{}", phrase.length), phrase.name.clone(), phrase.color)
        } else {
            ("".to_string(), "".to_string(), ItemPalette::from(TuiTheme::g(64)))
        };
        Self { title: "Editing:", time, name, color }
    }
}

impl TransportControl<SequencerFocus> for SequencerTui {
    fn transport_focused (&self) -> Option<TransportFocus> {
        match self.focus {
            SequencerFocus::Transport(focus) => Some(focus),
            _ => None
        }
    }
}

has_clock!(|self:SequencerTui|&self.clock);
has_phrases!(|self:SequencerTui|self.phrases.phrases);
has_editor!(|self:SequencerTui|self.editor);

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

impl Handle<Tui> for SequencerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerCommand::execute_with_state(self, i)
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
        let samples = state.clock.chunk.load(Ordering::Relaxed);
        let rate    = state.clock.timebase.sr.get() as f64;
        let buffer  = samples as f64 / rate;
        let width   = state.size.w();
        Self {
            width,
            cpu:  state.perf.percentage().map(|cpu|format!("│{cpu:.01}%")),
            size: format!("{}x{}│", width, state.size.h()),
            res:  format!("│{}s│{:.1}kHz│{:.1}ms│", samples, rate / 1000., buffer * 1000.),
            mode: " SEQUENCER ",
            help: &[
                ("",   "SPACE",  " play/pause"),
                ("",   "✣",      " cursor"),
                ("",   "Ctrl-✣", " scroll"),
                ("",   ".,",     " length"),
                ("",   "><",     " triplet"),
                ("",   "[]",     " phrase"),
                ("",   "{}",     " order"),
                ("en", "q",      "ueue"),
                ("",   "e",      "dit"),
                ("",   "a",      "dd note"),
                ("",   "A",      "dd phrase"),
                ("",   "D",      "uplicate phrase"),
            ]
        }
    }
}

render!(|self: SequencerStatusBar|{
    lay!(|add|if self.width > 40 {
        add(&Tui::fill_x(Tui::fixed_y(1, lay!([
            Tui::fill_x(Tui::at_w(SequencerModeline::from(self))),
            Tui::fill_x(Tui::at_e(SequencerStats::from(self))),
        ]))))
    } else {
        add(&Tui::fill_x(Tui::fixed_y(2, col!(![
            Tui::fill_x(Tui::center_x(SequencerModeline::from(self))),
            Tui::fill_x(Tui::center_x(SequencerStats::from(self))),
        ]))))
    })
});

struct SequencerModeline {
    mode: &'static str,
    help: &'static [(&'static str, &'static str, &'static str)]
}
impl From<&SequencerStatusBar> for SequencerModeline {
    fn from (state: &SequencerStatusBar) -> Self {
        Self {
            mode: state.mode,
            help: state.help,
        }
    }
}
render!(|self: SequencerModeline|{
    let black  = TuiTheme::g(0);
    let light  = TuiTheme::g(50);
    let white  = TuiTheme::g(255);
    let orange = TuiTheme::orange();
    let yellow = TuiTheme::yellow();
    row!([
        //Tui::bg(orange, Tui::fg(black, Tui::bold(true, self.mode))),
        Tui::bg(light,  Tui::fg(white, row!((prefix, hotkey, suffix) in self.help.iter() => {
            row!([" ", prefix, Tui::fg(yellow, *hotkey), suffix])
        })))
    ])
});

struct SequencerStats<'a> {
    cpu:  &'a Option<String>,
    size: &'a String,
    res:  &'a String,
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
