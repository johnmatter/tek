use crate::*;
#[derive(Default)] pub struct App {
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
            edn:      include_str!("../edn/sequencer.edn").to_string(),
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
            edn:     include_str!("../edn/groovebox.edn").to_string(),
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
            edn: include_str!("../edn/arranger.edn").to_string(),
            ..Self::groovebox(
                jack, pool, editor,
                None, midi_froms, midi_tos,
                sampler, audio_froms, audio_tos
            )
        }
    }
}
has_size!(<TuiOut>|self: App|&self.size);
has_clock!(|self: App|&self.clock);
has_clips!(|self: App|self.pool.clips);
has_editor!(|self: App|self.editor);

#[derive(Debug)] pub struct ArrangerTrack {
    /// Name of track
    pub name:   Arc<str>,
    /// Preferred width of track column
    pub width:  usize,
    /// Identifying color of track
    pub color:  ItemPalette,
    /// MIDI player state
    pub player: MidiPlayer,
}
has_clock!(|self:ArrangerTrack|self.player.clock());
has_player!(|self:ArrangerTrack|self.player);
#[derive(Default)] pub struct ArrangerScene {
    /// Name of scene
    pub(crate) name:  Arc<str>,
    /// Clips in scene, one per track
    pub(crate) clips: Vec<Option<Arc<RwLock<MidiClip>>>>,
    /// Identifying color of scene
    pub(crate) color: ItemPalette,
}
#[derive(PartialEq, Clone, Copy, Debug, Default)]
/// Represents the current user selection in the arranger
pub enum ArrangerSelection {
    /// The whole mix is selected
    #[default] Mix,
    /// A track is selected.
    Track(usize),
    /// A scene is selected.
    Scene(usize),
    /// A clip (track × scene) is selected.
    Clip(usize, usize),
}
/// Focus identification methods
impl ArrangerSelection {
    pub fn is_mix   (&self) -> bool { matches!(self, Self::Mix) }
    pub fn is_track (&self) -> bool { matches!(self, Self::Track(_)) }
    pub fn is_scene (&self) -> bool { matches!(self, Self::Scene(_)) }
    pub fn is_clip  (&self) -> bool { matches!(self, Self::Clip(_, _)) }
    pub fn description (
        &self,
        tracks: &[ArrangerTrack],
        scenes: &[ArrangerScene],
    ) -> Arc<str> {
        format!("Selected: {}", match self {
            Self::Mix => "Everything".to_string(),
            Self::Track(t) => tracks.get(*t).map(|track|format!("T{t}: {}", &track.name))
                .unwrap_or_else(||"T??".into()),
            Self::Scene(s) => scenes.get(*s).map(|scene|format!("S{s}: {}", &scene.name))
                .unwrap_or_else(||"S??".into()),
            Self::Clip(t, s) => match (tracks.get(*t), scenes.get(*s)) {
                (Some(_), Some(scene)) => match scene.clip(*t) {
                    Some(clip) => format!("T{t} S{s} C{}", &clip.read().unwrap().name),
                    None       => format!("T{t} S{s}: Empty")
                },
                _ => format!("T{t} S{s}: Empty"),
            }
        }).into()
    }
    pub fn track (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(t, _) => Some(*t),
            Track(t)   => Some(*t),
            _ => None
        }
    }
    pub fn scene (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(_, s) => Some(*s),
            Scene(s)   => Some(*s),
            _ => None
        }
    }
}

#[derive(Default)] pub struct Sequencer {
    pub jack:      Arc<RwLock<JackConnection>>,
    pub compact:   bool,
    pub editor:    MidiEditor,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub note_buf:  Vec<u8>,
    pub perf:      PerfModel,
    pub player:    MidiPlayer,
    pub pool:      PoolModel,
    pub selectors: bool,
    pub size:      Measure<TuiOut>,
    pub status:    bool,
    pub transport: bool,
}
has_size!(<TuiOut>|self:Sequencer|&self.size);
has_clock!(|self:Sequencer|&self.player.clock);
has_clips!(|self:Sequencer|self.pool.clips);
has_editor!(|self:Sequencer|self.editor);
has_player!(|self:Sequencer|self.player);

#[derive(Default)] pub struct Groovebox {
    pub jack:     Arc<RwLock<JackConnection>>,
    pub compact:  bool,
    pub editor:   MidiEditor,
    pub midi_buf: Vec<Vec<Vec<u8>>>,
    pub note_buf: Vec<u8>,
    pub perf:     PerfModel,
    pub player:   MidiPlayer,
    pub pool:     PoolModel,
    pub sampler:  Sampler,
    pub size:     Measure<TuiOut>,
    pub status:   bool,
}
has_clock!(|self: Groovebox|self.player.clock());

#[derive(Default)] pub struct Arranger {
    pub clock:     Clock,
    pub color:     ItemPalette,
    pub compact:   bool,
    pub editing:   AtomicBool,
    pub editor:    MidiEditor,
    pub jack:      Arc<RwLock<JackConnection>>,
    pub midi_buf:  Vec<Vec<Vec<u8>>>,
    pub midi_ins:  Vec<JackPort<MidiIn>>,
    pub midi_outs: Vec<JackPort<MidiOut>>,
    pub note_buf:  Vec<u8>,
    pub perf:      PerfModel,
    pub pool:      PoolModel,
    pub scenes:    Vec<ArrangerScene>,
    pub selected:  ArrangerSelection,
    pub size:      Measure<TuiOut>,
    pub splits:    [u16;2],
    pub tracks:    Vec<ArrangerTrack>,
}
has_clock!(|self: Arranger|&self.clock);
has_clips!(|self: Arranger|self.pool.clips);
has_editor!(|self: Arranger|self.editor);
