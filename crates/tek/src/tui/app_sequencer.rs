use crate::{*, api::ClockCommand::{Play, Pause}};
use KeyCode::{Tab, BackTab, Char, Enter, Esc};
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

        let mut player = PhrasePlayerModel::from(&clock);
        player.play_phrase = Some((Moment::zero(&clock.timebase), Some(phrase.clone())));

        Ok(Self {
            jack:     jack.clone(),
            clock,
            phrases,
            player,
            editor:   PhraseEditorModel::from(&phrase),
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

impl Audio for SequencerTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        // Start profiling cycle
        let t0 = self.perf.get_t0();
        // Update transport clock
        if ClockAudio(self)
            .process(client, scope) == Control::Quit
        {
            return Control::Quit
        }
        // Update MIDI sequencer
        if PlayerAudio(&mut self.player, &mut self.note_buf, &mut self.midi_buf)
            .process(client, scope) == Control::Quit
        {
            return Control::Quit
        }
        // End profiling cycle
        self.perf.update(t0, scope);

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
        Control::Continue
    }
}

render!(|self: SequencerTui|{

    let content = lay!([self.size, Tui::split_up(false, 1,
        Tui::fill_xy(SequencerStatusBar::from(self)),
        Tui::split_right(false, if self.size.w() > 60 { 20 } else if self.size.w() > 40 { 15 } else { 10 },
            Tui::fixed_x(20, Tui::split_down(false, 4, col!([
                PhraseSelector::play_phrase(&self.player),
                PhraseSelector::next_phrase(&self.player),
            ]), Tui::split_up(false, 2,
                PhraseSelector::edit_phrase(&self.editor.phrase.read().unwrap()),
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
                self.editor
            ]),
        )
    )]);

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
    content
});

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

impl HasEditor for SequencerTui {
    fn editor (&self) -> &PhraseEditorModel {
        &self.editor
    }
    fn editor_focused (&self) -> bool {
        false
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

        // Switch between editor and list
        key!(Tab) | key!(BackTab) | key!(Shift-Tab) | key!(Shift-BackTab) => match state.focus {
            PhraseEditor => SequencerCommand::Focus(FocusCommand::Set(PhraseList)),
            _ => SequencerCommand::Focus(FocusCommand::Set(PhraseEditor)),
        }

        // Enqueue currently edited phrase
        key!(Char('q')) =>
            Enqueue(Some(state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone())),

        // E: Toggle between editing currently playing or other phrase
        key!(Char('e')) => if let Some((_, Some(playing_phrase))) = state.player.play_phrase() {
            let editing_phrase  = state.editor.phrase()
                .read().unwrap().as_ref()
                .map(|p|p.read().unwrap().clone());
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
        key!(Char(' ')) =>
            Clock(if state.clock().is_stopped() { Play(None) } else { Pause(None) }),

        // Transport: Play from start or rewind to start
        key!(Shift-Char(' ')) =>
            Clock(if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),

        // Editor: zoom
        key!(Char('z')) | key!(Char('-')) | key!(Char('_'))| key!(Char('=')) | key!(Char('+')) =>
            Editor(PhraseCommand::input_to_command(&state.editor, input)?),

        // List: select phrase to edit, change color
        key!(Char('[')) | key!(Char(']')) | key!(Char('c')) | key!(Shift-Char('A')) | key!(Shift-Char('D')) =>
            Phrases(PhrasesCommand::input_to_command(&state.phrases, input)?),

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
