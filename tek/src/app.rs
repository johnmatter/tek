use crate::*;
#[derive(Default)]
pub struct App {
    //jack:     Arc<RwLock<JackConnection>>,
    //view:     EdnView<TuiOut, &'a Self>,
    //pool:     Option<PoolModel>,
    //editor:   Option<MidiEditor>,
    //player:   Option<MidiPlayer>,
    //compact:  AtomicBool,
    //size:     Measure<TuiOut>,
    //perf:     PerfModel,
    //note_buf: Vec<u8>,
    //midi_buf: Vec<Vec<Vec<u8>>>

    pub jack:       Arc<RwLock<JackConnection>>,
    pub edn:        String,
    pub clock:      Clock,
    pub color:      ItemPalette,
    pub editing:    AtomicBool,
    pub pool:       Option<PoolModel>,
    pub editor:     Option<MidiEditor>,
    pub player:     Option<MidiPlayer>,
    pub sampler:    Option<Sampler>,
    pub midi_buf:   Vec<Vec<Vec<u8>>>,
    pub midi_ins:   Vec<JackPort<MidiIn>>,
    pub midi_outs:  Vec<JackPort<MidiOut>>,
    pub audio_ins:  Vec<JackPort<AudioIn>>,
    pub audio_outs: Vec<JackPort<AudioOut>>,
    pub note_buf:   Vec<u8>,
    pub tracks:     Vec<ArrangerTrack>,
    pub scenes:     Vec<ArrangerScene>,
    pub selected:   ArrangerSelection,
    pub splits:     Vec<u16>,
    pub size:       Measure<TuiOut>,
    pub perf:       PerfModel,
}
impl EdnViewData<TuiOut> for &App {}
impl App {
    pub fn sequencer (
        jack:       &Arc<RwLock<JackConnection>>,
        pool:       PoolModel,
        editor:     MidiEditor,
        player:     Option<MidiPlayer>,
        midi_froms: &[PortConnection],
        midi_tos:   &[PortConnection],
    ) -> Self {
        Self {
            edn:      include_str!("sequencer.edn").to_string(),
            jack:     jack.clone(),
            pool:     Some(pool),
            editor:   Some(editor),
            player:   player,
            editing:  false.into(),
            midi_buf: vec![vec![];65536],
            color:    ItemPalette::random(),
            ..Default::default()
        }
    }
    pub fn groovebox (
        jack:        &Arc<RwLock<JackConnection>>,
        pool:        PoolModel,
        editor:      MidiEditor,
        player:      Option<MidiPlayer>,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        sampler:     Sampler,
        audio_froms: &[&[PortConnection]],
        audio_tos:   &[&[PortConnection]],
    ) -> Self {
        Self {
            edn:     include_str!("groovebox.edn").to_string(),
            sampler: Some(sampler),
            ..Self::sequencer(
                jack, pool, editor,
                player, midi_froms, midi_tos
            )
        }
    }
    pub fn arranger (
        jack:        &Arc<RwLock<JackConnection>>,
        pool:        PoolModel,
        editor:      MidiEditor,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        sampler:     Sampler,
        audio_froms: &[&[PortConnection]],
        audio_tos:   &[&[PortConnection]],
        scenes:      usize,
        tracks:      usize,
        track_width: usize,
    ) -> Self {
        Self {
            edn: include_str!("arranger.edn").to_string(),
            ..Self::groovebox(
                jack, pool, editor,
                None, midi_froms, midi_tos,
                sampler, audio_froms, audio_tos
            )
        }
    }
}
render!(TuiOut: (self: App) => self.size.of(EdnView::from_source(self, self.edn.as_ref())));

/// Root view for standalone `tek_sequencer`.
pub struct Sequencer {
    pub _jack: Arc<RwLock<JackConnection>>,

    pub pool:   PoolModel,
    pub editor: MidiEditor,
    pub player: MidiPlayer,

    pub transport: bool,
    pub selectors: bool,
    pub compact:   bool,

    pub size:      Measure<TuiOut>,
    pub status:    bool,
    pub note_buf:  Vec<u8>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub perf:      PerfModel,
}

pub struct Groovebox {
    pub _jack: Arc<RwLock<JackConnection>>,
    pub player:  MidiPlayer,
    pub pool:    PoolModel,
    pub editor:  MidiEditor,
    pub sampler: Sampler,

    pub compact:  bool,
    pub size:     Measure<TuiOut>,
    pub status:   bool,
    pub note_buf: Vec<u8>,
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    pub perf:     PerfModel,
}

/// Root view for standalone `tek_arranger`
pub struct Arranger {
    pub jack:      Arc<RwLock<JackConnection>>,
    pub midi_ins:  Vec<JackPort<MidiIn>>,
    pub midi_outs: Vec<JackPort<MidiOut>>,
    pub clock:     Clock,
    pub pool:      PoolModel,
    pub tracks:    Vec<ArrangerTrack>,
    pub scenes:    Vec<ArrangerScene>,
    pub splits:    [u16;2],
    pub selected:  ArrangerSelection,
    pub color:     ItemPalette,
    pub size:      Measure<TuiOut>,
    pub note_buf:  Vec<u8>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub editor:    MidiEditor,
    pub editing:   AtomicBool,
    pub perf:      PerfModel,
    pub compact:   bool,
}
