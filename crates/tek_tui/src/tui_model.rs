use crate::*;

pub struct TransportModel {
    /// JACK transport handle.
    pub(crate) transport:  Arc<Transport>,
    /// Playback state
    pub(crate) playing:    Arc<RwLock<Option<TransportState>>>,
    /// Global sample and usec at which playback started
    pub(crate) started:    Arc<RwLock<Option<(usize, usize)>>>,
    /// Current moment in time
    pub(crate) current:    Arc<Instant>,
    /// Note quantization factor
    pub(crate) quant:      Arc<Quantize>,
    /// Launch quantization factor
    pub(crate) sync:       Arc<LaunchSync>,
    /// Enable metronome?
    pub(crate) metronome:  bool,
    /// Selected transport component
    pub(crate) focus:      TransportFocus,
    /// Whether the transport is focused
    pub(crate) is_focused: bool,
}

impl From<jack::Transport> for TransportModel {
    fn from (transport: Transport) -> Self {
        Self {
            current:    Instant::default().into(),
            focus:      TransportFocus::PlayPause,
            is_focused: true,
            metronome:  false,
            playing:    RwLock::new(None).into(),
            quant:      Quantize::default().into(),
            started:    RwLock::new(None).into(),
            sync:       LaunchSync::default().into(),
            transport:  transport.into(),
        }
    }
}

/// Contains state for playing a phrase
#[derive(Debug)]
pub struct PhrasePlayerModel {
    /// Playback state
    pub(crate) playing: Arc<RwLock<Option<TransportState>>>,
    /// Global sample and usec at which playback started
    pub(crate) started: Arc<RwLock<Option<(usize, usize)>>>,
    /// Current moment in time
    pub(crate) current: Arc<Instant>,
    /// Note quantization factor
    pub(crate) quant:   Arc<Quantize>,
    /// Launch quantization factor
    pub(crate) sync:    Arc<LaunchSync>,

    /// Start time and phrase being played
    pub(crate) play_phrase: Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    pub(crate) next_phrase: Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    pub(crate) monitoring:  bool,
    /// Write input to sequence.
    pub(crate) recording:   bool,
    /// Overdub input to sequence.
    pub(crate) overdub:     bool,
    /// Send all notes off
    pub(crate) reset:       bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    pub(crate) midi_ins:    Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    pub(crate) midi_outs:   Vec<Port<MidiOut>>,
    /// Notes currently held at input
    pub(crate) notes_in:    Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out:   Arc<RwLock<[bool; 128]>>,
}

impl Default for PhrasePlayerModel {
    fn default () -> Self {
        Self {
            playing:     RwLock::new(None).into(),
            started:     RwLock::new(None).into(),
            current:     Instant::default().into(),
            quant:       Quantize::default().into(),
            sync:        LaunchSync::default().into(),
            midi_ins:    vec![],
            midi_outs:   vec![],
            reset:       true,
            recording:   false,
            monitoring:  false,
            overdub:     false,
            play_phrase: None,
            next_phrase: None,
            notes_in:    RwLock::new([false;128]).into(),
            notes_out:   RwLock::new([false;128]).into(),
        }
    }
}

impl From<&TransportModel> for PhrasePlayerModel {
    fn from (transport: &TransportModel) -> Self {
        Self {
            playing: transport.playing.clone(),
            started: transport.started.clone(),
            current: transport.current.clone(),
            quant:   transport.quant.clone(),
            sync:    transport.sync.clone(),
            ..Default::default()
        }
    }
}

/// Contains state for viewing and editing a phrase
pub struct PhraseEditorModel {
    /// Phrase being played
    pub(crate) phrase:    Option<Arc<RwLock<Phrase>>>,
    /// Length of note that will be inserted, in pulses
    pub(crate) note_len:  usize,
    /// The full piano keys are rendered to this buffer
    pub(crate) keys:      Buffer,
    /// The full piano roll is rendered to this buffer
    pub(crate) buffer:    BigBuffer,
    /// Cursor/scroll/zoom in pitch axis
    pub(crate) note_axis: RwLock<FixedAxis<usize>>,
    /// Cursor/scroll/zoom in time axis
    pub(crate) time_axis: RwLock<ScaledAxis<usize>>,
    /// Whether this widget is focused
    pub(crate) focused:   bool,
    /// Whether note enter mode is enabled
    pub(crate) entered:   bool,
    /// Display mode
    pub(crate) mode:      bool,
    /// Notes currently held at input
    pub(crate) notes_in:  Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out: Arc<RwLock<[bool; 128]>>,
    /// Current position of global playhead
    pub(crate) now:       Arc<Pulse>,
    /// Width and height of notes area at last render
    pub(crate) size:      Measure<Tui>
}

impl Default for PhraseEditorModel {
    fn default () -> Self {
        Self {
            phrase:    None,
            note_len:  24,
            keys:      keys_vert(),
            buffer:    Default::default(),
            focused:   false,
            entered:   false,
            mode:      false,
            notes_in:  RwLock::new([false;128]).into(),
            notes_out: RwLock::new([false;128]).into(),
            now:       Pulse::default().into(),
            size:      Measure::new(),
            note_axis: RwLock::new(FixedAxis  {
                start: 12,
                point: Some(36),
                clamp: Some(127)
            }),
            time_axis: RwLock::new(ScaledAxis {
                start: 00,
                point: Some(00),
                clamp: Some(000),
                scale: 24
            }),
        }
    }
}

#[derive(Debug)]
pub struct PhrasesModel {
    /// Collection of phrases
    pub(crate) phrases: Vec<Arc<RwLock<Phrase>>>,
    /// Selected phrase
    pub(crate) phrase:  AtomicUsize,
    /// Scroll offset
    pub(crate) scroll:  usize,
    /// Mode switch
    pub(crate) mode:    Option<PhrasesMode>,
    /// Whether this widget is focused
    pub(crate) focused: bool,
    /// Whether this widget is entered
    pub(crate) entered: bool,
}

impl Default for PhrasesModel {
    fn default () -> Self {
        Self {
            phrases: vec![RwLock::new(Phrase::default()).into()],
            phrase:  0.into(),
            scroll:  0,
            mode:    None,
            focused: false,
            entered: false,
        }
    }
}

impl HasScenes<ArrangerScene> for ArrangerTui {
    fn scenes (&self) -> &Vec<ArrangerScene> {
        &self.scenes
    }
    fn scenes_mut (&mut self) -> &mut Vec<ArrangerScene> {
        &mut self.scenes
    }
    fn scene_add (&mut self, name: Option<&str>, color: Option<ItemColor>)
        -> Usually<&mut ArrangerScene>
    {
        let name = name.map_or_else(||self.scene_default_name(), |x|x.to_string());
        let scene = ArrangerScene {
            name:  Arc::new(name.into()),
            clips: vec![None;self.tracks().len()],
            color: color.unwrap_or_else(||ItemColor::random()),
        };
        self.scenes_mut().push(scene);
        let index = self.scenes().len() - 1;
        Ok(&mut self.scenes_mut()[index])
    }
    fn selected_scene (&self) -> Option<&ArrangerScene> {
        self.selected.scene().map(|s|self.scenes().get(s)).flatten()
    }
    fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        self.selected.scene().map(|s|self.scenes_mut().get_mut(s)).flatten()
    }
}

#[derive(Default, Debug, Clone)]
pub struct ArrangerScene {
    /// Name of scene
    pub(crate) name:  Arc<RwLock<String>>,
    /// Clips in scene, one per track
    pub(crate) clips: Vec<Option<Arc<RwLock<Phrase>>>>,
    /// Identifying color of scene
    pub(crate) color: ItemColor,
}

impl ArrangerSceneApi for ArrangerScene {
    fn name (&self) -> &Arc<RwLock<String>> {
        &self.name
    }
    fn clips (&self) -> &Vec<Option<Arc<RwLock<Phrase>>>> {
        &self.clips
    }
    fn color (&self) -> ItemColor {
        self.color
    }
}

impl HasTracks<ArrangerTrack> for ArrangerTui {
    fn tracks (&self) -> &Vec<ArrangerTrack> {
        &self.tracks
    }
    fn tracks_mut (&mut self) -> &mut Vec<ArrangerTrack> {
        &mut self.tracks
    }
}

impl ArrangerTracksApi<ArrangerTrack> for ArrangerTui {
    fn track_add (&mut self, name: Option<&str>, color: Option<ItemColor>)
        -> Usually<&mut ArrangerTrack>
    {
        let name = name.map_or_else(||self.track_default_name(), |x|x.to_string());
        let track = ArrangerTrack {
            width:  name.len() + 2,
            name:   Arc::new(name.into()),
            color:  color.unwrap_or_else(||ItemColor::random()),
            player: PhrasePlayerModel::default(),
        };
        self.tracks_mut().push(track);
        let index = self.tracks().len() - 1;
        Ok(&mut self.tracks_mut()[index])
    }
    fn track_del (&mut self, index: usize) {
        self.tracks_mut().remove(index);
        for scene in self.scenes_mut().iter_mut() {
            scene.clips.remove(index);
        }
    }
}

#[derive(Debug)]
pub struct ArrangerTrack {
    /// Name of track
    pub(crate) name:    Arc<RwLock<String>>,
    /// Preferred width of track column
    pub(crate) width:   usize,
    /// Identifying color of track
    pub(crate) color:   ItemColor,
    /// MIDI player state
    pub(crate) player:  PhrasePlayerModel,
}

impl ArrangerTrackApi for ArrangerTrack {
    /// Name of track
    fn name (&self) -> &Arc<RwLock<String>> {
        &self.name
    }
    /// Preferred width of track column
    fn width (&self) -> usize {
        self.width
    }
    /// Preferred width of track column
    fn width_mut (&mut self) -> &mut usize {
        &mut self.width
    }
    /// Identifying color of track
    fn color (&self) -> ItemColor {
        self.color
    }
}

/// Modes for phrase pool
#[derive(Debug, Clone)]
pub enum PhrasesMode {
    /// Renaming a pattern
    Rename(usize, String),
    /// Editing the length of a pattern
    Length(usize, usize, PhraseLengthFocus),
}

/// Displays and edits phrase length.
pub struct PhraseLength {
    /// Pulses per beat (quaver)
    pub ppq:    usize,
    /// Beats per bar
    pub bpb:    usize,
    /// Length of phrase in pulses
    pub pulses: usize,
    /// Selected subdivision
    pub focus:  Option<PhraseLengthFocus>,
}

impl PhraseLength {
    pub fn new (pulses: usize, focus: Option<PhraseLengthFocus>) -> Self {
        Self { ppq: PPQ, bpb: 4, pulses, focus }
    }
    pub fn bars  (&self) -> usize {
        self.pulses / (self.bpb * self.ppq)
    }
    pub fn beats (&self) -> usize {
        (self.pulses % (self.bpb * self.ppq)) / self.ppq
    }
    pub fn ticks (&self) -> usize {
        self.pulses % self.ppq
    }
    pub fn bars_string  (&self) -> String {
        format!("{}", self.bars())
    }
    pub fn beats_string (&self) -> String {
        format!("{}", self.beats())
    }
    pub fn ticks_string (&self) -> String {
        format!("{:>02}", self.ticks())
    }
}

impl PhrasesModel {
    pub fn new (phrases: Vec<Arc<RwLock<Phrase>>>) -> Self {
        Self {
            scroll:  0,
            phrase:  0.into(),
            mode:    None,
            focused: false,
            entered: false,
            phrases,
        }
    }
}
