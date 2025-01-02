use crate::*;
use super::*;
use KeyCode::{Char, Delete, Tab, Up, Down, Left, Right};
use ClockCommand::{Play, Pause};
use GrooveboxCommand as Cmd;
use MidiEditCommand::*;
use PhrasePoolCommand::*;

pub struct Groovebox {
    _jack: Arc<RwLock<JackConnection>>,

    pub player:    MidiPlayer,
    pub pool:      PoolModel,
    pub editor:    MidiEditor,
    pub sampler:   Sampler,

    pub compact:   bool,
    pub size:      Measure<Tui>,
    pub status:    bool,
    pub note_buf:  Vec<u8>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub perf:      PerfModel,
}
impl Groovebox {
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
        })
    }
}
has_clock!(|self: Groovebox|self.player.clock());
audio!(|self: Groovebox, client, scope|{
    let t0 = self.perf.get_t0();
    if Control::Quit == ClockAudio(&mut self.player).process(client, scope) {
        return Control::Quit
    }
    if Control::Quit == PlayerAudio(
        &mut self.player, &mut self.note_buf, &mut self.midi_buf
    ).process(client, scope) {
        return Control::Quit
    }
    if Control::Quit == SamplerAudio(&mut self.sampler).process(client, scope) {
        return Control::Quit
    }
    // TODO move these to editor and sampler:
    for RawMidi { time, bytes } in self.player.midi_ins[0].iter(scope) {
        if let LiveEvent::Midi { message, .. } = LiveEvent::parse(bytes).unwrap() {
            match message {
                MidiMessage::NoteOn { ref key, .. } => {
                    self.editor.set_note_point(key.as_int() as usize);
                },
                MidiMessage::Controller { controller, value } => {
                    if let Some(sample) = &self.sampler.mapped[self.editor.note_point()] {
                        sample.write().unwrap().handle_cc(controller, value)
                    }
                }
                _ => {}
            }
        }
    }
    self.perf.update(t0, scope);
    Control::Continue
});

render!(Tui: (self: Groovebox) => self.size.of(Bsp::s(
    self.toolbar_view(),
    Bsp::s(
        self.selector_view(),
        Bsp::n(self.sample_view(),
            Bsp::n(self.status_view(),
            Bsp::w(
                self.pool_view(),
                Fill::xy(Bsp::e(
                    self.sampler_view(),
                    &self.editor
                )))))))));

impl Groovebox {
    fn toolbar_view (&self) -> impl Content<Tui> + use<'_> {
        Fill::x(Fixed::y(2, lay!(
            Align::w(Meter("L/", self.sampler.input_meter[0])),
            Align::e(Meter("R/", self.sampler.input_meter[1])),
            Align::x(Tui::bg(TuiTheme::g(32), TransportView::new(true, &self.player.clock))),
        )))
    }
    fn status_view (&self) -> impl Content<Tui> + use<'_> {
        let note_pt = self.editor.note_point();
        lay!(
            Align::w(Fixed::y(1, SamplerStatus(&self.sampler, note_pt))),
            Align::x(Fixed::y(1, MidiEditStatus(&self.editor))),
        )
    }
    fn sampler_view (&self) -> impl Content<Tui> + use<'_> {
        let sampler_w = if !self.compact { 11 } else { 4 };
        let sampler_y = if self.compact { 1 } else { 0 };
        Fixed::x(sampler_w, Push::y(sampler_y, Fill::y(
            SampleList::new(self.compact, &self.sampler, &self.editor))))
    }
    fn sample_view (&self) -> impl Content<Tui> + use<'_> {
        let note_pt = self.editor.note_point();
        let sample_h = if self.compact { 0 } else { 5 };
        Max::y(sample_h, Fill::xy(
            SampleViewer::from_sampler(&self.sampler, note_pt)))
    }
    fn pool_view (&self) -> impl Content<Tui> + use<'_> {
        let w = self.size.w();
        let pool_w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        Fixed::x(if self.compact { 5 } else { pool_w },
            PoolView(self.compact, &self.pool))
    }
    fn selector_view (&self) -> impl Content<Tui> + use<'_> {
        lay!(
            Align::w(MidiEditClip(&self.editor)),
            Align::e(Bsp::e(
                ClipSelected::play_phrase(&self.player),
                ClipSelected::next_phrase(&self.player)
            ))
        )
    }
}

pub enum GrooveboxCommand {
    Compact(bool),
    History(isize),
    Clock(ClockCommand),
    Pool(PoolCommand),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
    Sampler(SamplerCommand),
}

handle!(<Tui>|self: Groovebox, input|GrooveboxCommand::execute_with_state(self, input.event()));
keymap!(KEYS_GROOVEBOX = |state: Groovebox, input: Event| GrooveboxCommand {
    // Tab: Toggle compact mode
    key(Tab) => Cmd::Compact(!state.compact),
    // q: Enqueue currently edited phrase
    key(Char('q')) => Cmd::Enqueue(Some(state.pool.phrase().clone())),
    // 0: Enqueue phrase 0 (stop all)
    key(Char('0')) => Cmd::Enqueue(Some(state.pool.phrases()[0].clone())),
    // TODO: k: toggle on-screen keyboard
    ctrl(key(Char('k'))) => todo!("keyboard"),
    // Transport: Play from start or rewind to start
    ctrl(key(Char(' '))) => Cmd::Clock(
        if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }
    ),
    // Shift-R: toggle recording
    shift(key(Char('R'))) => Cmd::Sampler(if state.sampler.recording.is_some() {
        SamplerCommand::RecordFinish
    } else {
        SamplerCommand::RecordBegin(u7::from(state.editor.note_point() as u8))
    }),
    // Shift-Del: delete sample
    shift(key(Delete)) => Cmd::Sampler(
        SamplerCommand::SetSample(u7::from(state.editor.note_point() as u8), None)
    ),
    // e: Toggle between editing currently playing or other phrase
    shift(key(Char('e'))) => if let Some((_, Some(playing))) = state.player.play_phrase() {
        let editing  = state.editor.phrase().as_ref().map(|p|p.read().unwrap().clone());
        let selected = state.pool.phrase().clone();
        Cmd::Editor(Show(Some(if Some(selected.read().unwrap().clone()) != editing {
            selected
        } else {
            playing.clone()
        })))
    } else {
        return None
    },
}, if let Some(command) = MidiEditCommand::input_to_command(&state.editor, input) {
    Cmd::Editor(command)
} else if let Some(command) = PoolCommand::input_to_command(&state.pool, input) {
    Cmd::Pool(command)
} else {
    return None
});

command!(|self: GrooveboxCommand, state: Groovebox|match self {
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
    Self::Sampler(cmd)     => cmd.delegate(&mut state.sampler, Self::Sampler)?,
    Self::Editor(cmd)      => cmd.delegate(&mut state.editor,  Self::Editor)?,
    Self::Clock(cmd)       => cmd.delegate(state,              Self::Clock)?,
    Self::History(delta)   => { todo!("undo/redo") },
    Self::Compact(compact) => if state.compact != compact {
        state.compact = compact;
        Some(Self::Compact(!compact))
    } else {
        None
    },
});
