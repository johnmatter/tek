use crate::*;

impl TryFrom<&Arc<RwLock<JackClient>>> for SequencerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        let clock = Arc::new(Clock::from(Instant::default()));
        Ok(Self::new(SequencerView {
            phrases:   vec![],
            metronome: false,
            transport: jack.read().unwrap().transport(),
            jack:      jack.clone(),
            focused:   false,
            focus:     TransportViewFocus::PlayPause,
            size:      Measure::new(),
            phrases:   vec![],
            editor:    PhraseEditor::new(),
        }.into(), None, None))
    }
}

/// Root view for standalone `tek_sequencer`.
pub struct SequencerTui {
    jack:         Arc<RwLock<JackClient>>,
    playing:      RwLock<Option<TransportState>>,
    started:      RwLock<Option<(usize, usize)>>,
    current:      Instant,
    quant:        Quantize,
    sync:         LaunchSync,
    transport:    jack::Transport,
    metronome:    bool,
    phrases:      Vec<Arc<RwLock<Phrase>>>,
    view_phrase:  usize,
    split:        u16,
    /// Start time and phrase being played
    play_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    next_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    monitoring:   bool,
    /// Write input to sequence.
    recording:    bool,
    /// Overdub input to sequence.
    overdub:      bool,
    /// Send all notes off
    reset:        bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    midi_inputs:  Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    midi_outputs: Vec<Port<MidiOut>>,
    /// MIDI output buffer
    midi_note:    Vec<u8>,
    /// MIDI output buffer
    midi_chunk:   Vec<Vec<Vec<u8>>>,
    /// Notes currently held at input
    notes_in:     Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    notes_out:    Arc<RwLock<[bool; 128]>>,
}

/// Sections in the sequencer app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SequencerFocus {
    /// The transport (toolbar) is focused
    Transport,
    /// The phrase list (pool) is focused
    PhrasePool,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

/// Status bar for sequencer app
#[derive(Copy, Clone)]
pub enum SequencerStatusBar {
    Transport,
    PhrasePool,
    PhraseEditor,
}

impl Content for SequencerTui {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        col!(
            widget(&TransportRefView(self)),
            Split::right(20,
                widget(&self.phrases),
                widget(&self.editor)
            ).min_y(20)
        )
    }
}

impl Audio for SequencerTui {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        self.model.process(client, scope)
    }
}

impl StatusBar for SequencerStatusBar {
    type State = ();
    fn hotkey_fg () -> Color {
        TuiTheme::hotkey_fg()
    }
    fn update (&mut self, state: &()) {
        todo!()
    }
}

impl Content for SequencerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        todo!();
        ""
    }
}

impl HasFocus for SequencerTui {
    type Item = AppViewFocus<SequencerFocus>;
}

impl FocusEnter for SequencerTui {
    fn focus_enter (&mut self) {
        let focused = self.focused();
        if !self.entered {
            self.entered = true;
            // TODO
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            // TODO
        }
    }
    fn focus_entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
}

impl FocusGrid for SequencerTui {
    type Item = AppViewFocus<SequencerFocus>;
    fn focus_cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_layout (&self) -> &[&[Self::Item]] {
        use AppViewFocus::*;
        use SequencerFocus::*;
        &[
            &[Menu,                Menu                 ],
            &[Content(Transport),  Content(Transport)   ],
            &[Content(PhrasePool), Content(PhraseEditor)],
        ]
    }
    fn focus_update (&mut self) {
        // TODO
    }
}

impl JackApi for SequencerTui {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.jack
    }
}

impl HasPhrases for SequencerTui {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl HasPhrase for SequencerTui {
    fn reset (&self) -> bool {
        self.reset
    } 
    fn reset_mut (&mut self) -> &mut bool {
        &mut self.reset
    } 
    fn phrase (&self) -> &Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
        todo!()
    }
    fn phrase_mut (&self) -> &mut Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
        todo!()
    }
    fn next_phrase (&self) -> &Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
        todo!()
    }
    fn next_phrase_mut (&mut self) -> &mut Option<(Instant, Option<Arc<RwLock<Phrase>>>)> {
        todo!()
    }
}

impl MidiInputApi for SequencerTui {
    fn midi_ins(&self) -> &Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn midi_ins_mut(&self) -> &mut Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn recording(&self) -> bool {
        todo!()
    }
    fn recording_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn monitoring(&self) -> bool {
        todo!()
    }
    fn monitoring_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn overdub(&self) -> bool {
        todo!()
    }
    fn overdub_mut(&mut self) -> &mut bool {
        todo!()
    }
    fn notes_in(&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl MidiOutputApi for SequencerTui {
    fn midi_outs (&self) -> &Vec<Port<jack::MidiOut>> {
        todo!()
    }
    fn midi_outs_mut (&mut self) -> &mut Vec<Port<jack::MidiOut>> {
        todo!()
    }
    fn midi_note (&mut self) -> &mut Vec<u8> {
        todo!()
    }
    fn notes_out (&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl ClockApi for SequencerTui {
    fn timebase (&self) -> &Arc<Timebase> {
        todo!()
    }
    fn quant (&self) -> &Quantize {
        todo!()
    }
    fn sync (&self) -> &LaunchSync {
        todo!()
    }
}

impl PlayheadApi for SequencerTui {
    fn current(&self) -> &Instant {
        todo!()
    }
    fn transport(&self) -> &Transport {
        todo!()
    }
    fn playing(&self) -> &RwLock<Option<TransportState>> {
        todo!()
    }
    fn started(&self) -> &RwLock<Option<(usize, usize)>> {
        todo!()
    }
}

impl PlayerApi for SequencerTui {}

impl TransportViewState for SequencerTui {
    fn focus (&self) -> TransportViewFocus {
        self.focus
    }
    fn focused (&self) -> bool {
        self.focused
    }
    fn transport_state (&self) -> Option<TransportState> {
        *self.playing().read().unwrap()
    }
    fn bpm_value (&self) -> f64 {
        self.bpm().get()
    }
    fn sync_value (&self) -> f64 {
        self.sync().get()
    }
    fn format_beat (&self) -> String {
        self.current().format_beat()
    }
    fn format_msu (&self) -> String {
        self.current().usec.format_msu()
    }
}
