use crate::*;

/// Stores and displays time-related info.
pub struct TransportTui {
    pub(crate) jack:      Arc<RwLock<JackClient>>,
    /// Playback state
    pub(crate) playing:   RwLock<Option<TransportState>>,
    /// Global sample and usec at which playback started
    pub(crate) started:   RwLock<Option<(usize, usize)>>,
    /// Current moment in time
    pub(crate) current:   Instant,
    /// Note quantization factor
    pub(crate) quant:     Quantize,
    /// Launch quantization factor
    pub(crate) sync:      LaunchSync,
    /// JACK transport handle.
    pub(crate) transport: jack::Transport,
    /// Enable metronome?
    pub(crate) metronome: bool,
    pub(crate) focus:     TransportFocus,
    pub(crate) focused:   bool,
    pub(crate) size:      Measure<Tui>,
    pub(crate) cursor:     (usize, usize),
}

impl std::fmt::Debug for TransportTui {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("transport")
            .field("jack",      &self.jack)
            .field("metronome", &self.metronome)
            .finish()
    }
}

/// Root view for standalone `tek_sequencer`.
pub struct SequencerTui {
    pub(crate) jack:         Arc<RwLock<JackClient>>,
    pub(crate) playing:      RwLock<Option<TransportState>>,
    pub(crate) started:      RwLock<Option<(usize, usize)>>,
    pub(crate) current:      Instant,
    pub(crate) quant:        Quantize,
    pub(crate) sync:         LaunchSync,
    pub(crate) transport:    jack::Transport,
    pub(crate) metronome:    bool,
    pub(crate) phrases:      Vec<Arc<RwLock<Phrase>>>,
    pub(crate) view_phrase:  usize,
    pub(crate) split:        u16,
    /// Start time and phrase being played
    pub(crate) play_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    pub(crate) next_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    pub(crate) monitoring:   bool,
    /// Write input to sequence.
    pub(crate) recording:    bool,
    /// Overdub input to sequence.
    pub(crate) overdub:      bool,
    /// Send all notes off
    pub(crate) reset:        bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    pub(crate) midi_inputs:  Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    pub(crate) midi_outputs: Vec<Port<MidiOut>>,
    /// MIDI output buffer
    pub(crate) note_buf:     Vec<u8>,
    /// MIDI output buffer
    pub(crate) midi_buf:     Vec<Vec<Vec<u8>>>,
    /// Notes currently held at input
    pub(crate) notes_in:     Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub(crate) notes_out:    Arc<RwLock<[bool; 128]>>,

    pub(crate) entered:    bool,
    pub(crate) cursor:     (usize, usize),
    pub(crate) size:       Measure<Tui>,

    /// Mode switch for phrase pool
    pub(crate) phrases_mode: Option<PhrasesMode>,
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

/// Root view for standalone `tek_arranger`
pub struct ArrangerTui {
    pub(crate) jack:       Arc<RwLock<JackClient>>,
    pub(crate) transport:  jack::Transport,
    pub(crate) playing:    RwLock<Option<TransportState>>,
    pub(crate) started:    RwLock<Option<(usize, usize)>>,
    pub(crate) current:    Instant,
    pub(crate) quant:      Quantize,
    pub(crate) sync:       LaunchSync,
    pub(crate) metronome:  bool,
    pub(crate) phrases:    Vec<Arc<RwLock<Phrase>>>,
    pub(crate) phrase:     usize,
    pub(crate) tracks:     Vec<ArrangerTrack>,
    pub(crate) scenes:     Vec<ArrangerScene>,
    pub(crate) name:       Arc<RwLock<String>>,
    pub(crate) splits:     [u16;2],
    pub(crate) selected:   ArrangerSelection,
    pub(crate) mode:       ArrangerMode,
    pub(crate) color:      ItemColor,
    pub(crate) entered:    bool,
    pub(crate) size:       Measure<Tui>,
    pub(crate) note_buf:   Vec<u8>,
    pub(crate) midi_buf:   Vec<Vec<Vec<u8>>>,
    pub(crate) cursor:     (usize, usize),
    pub(crate) menu_bar:   Option<MenuBar<Tui, Self, ArrangerCommand>>,
    pub(crate) status_bar: Option<ArrangerStatus>,
    pub(crate) history:    Vec<ArrangerCommand>,
    /// Mode switch for phrase pool
    pub(crate) phrases_mode: Option<PhrasesMode>,
}

impl HasPhrases for ArrangerTui {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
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

/// Display mode of arranger
#[derive(Clone, PartialEq)]
pub enum ArrangerMode {
    /// Tracks are rows
    Horizontal,
    /// Tracks are columns
    Vertical(usize),
}

/// Arranger display mode can be cycled
impl ArrangerMode {
    /// Cycle arranger display mode
    pub fn to_next (&mut self) {
        *self = match self {
            Self::Horizontal  => Self::Vertical(1),
            Self::Vertical(1) => Self::Vertical(2),
            Self::Vertical(2) => Self::Vertical(2),
            Self::Vertical(0) => Self::Horizontal,
            Self::Vertical(_) => Self::Vertical(0),
        }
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
            width:       name.len() + 2,
            name:        Arc::new(name.into()),
            color:       color.unwrap_or_else(||ItemColor::random()),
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
    pub(crate) name:        Arc<RwLock<String>>,
    /// Preferred width of track column
    pub(crate) width:       usize,
    /// Identifying color of track
    pub(crate) color:       ItemColor,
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
    ///// MIDI output buffer
    //midi_note:    Vec<u8>,
    ///// MIDI output buffer
    //midi_chunk:   Vec<Vec<Vec<u8>>>,
    /// Whether this widget is focused
    pub(crate) focused:   bool,
    /// Width and height of notes area at last render
    pub(crate) size:      Measure<Tui>,
    /// Mode switch
    pub(crate) phrases_mode:    Option<PhrasesMode>,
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

impl HasPhrase for ArrangerTrack {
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

impl MidiInputApi for ArrangerTrack {
    fn midi_ins (&self) -> &Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn midi_ins_mut (&self) -> &mut Vec<Port<jack::MidiIn>> {
        todo!()
    }
    fn recording (&self) -> bool {
        todo!()
    }
    fn recording_mut (&mut self) -> &mut bool {
        todo!()
    }
    fn monitoring (&self) -> bool {
        todo!()
    }
    fn monitoring_mut (&mut self) -> &mut bool {
        todo!()
    }
    fn overdub (&self) -> bool {
        todo!()
    }
    fn overdub_mut (&mut self) -> &mut bool {
        todo!()
    }
    fn notes_in (&self) -> &Arc<RwLock<[bool; 128]>> {
        todo!()
    }
}

impl MidiOutputApi for ArrangerTrack {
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

impl ClockApi for ArrangerTrack {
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

impl PlayheadApi for ArrangerTrack {
    fn current (&self) -> &Instant {
        todo!()
    }
    fn transport (&self) -> &Transport {
        todo!()
    }
    fn playing (&self) -> &RwLock<Option<TransportState>> {
        todo!()
    }
    fn started (&self) -> &RwLock<Option<(usize, usize)>> {
        todo!()
    }
}

impl PlayerApi for ArrangerTrack {}

pub struct PhrasesTui {
    /// Collection of phrases
    pub(crate) phrases: Vec<Arc<RwLock<Phrase>>>,
    /// Selected phrase
    pub(crate) phrase:  usize,
    /// Scroll offset
    pub(crate) scroll:  usize,
    /// Mode switch
    pub(crate) mode:    Option<PhrasesMode>,
    /// Whether this widget is focused
    pub(crate) focused: bool,
    /// Whether this widget is entered
    pub(crate) entered: bool,
}

impl HasPhrases for PhrasesTui {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

/// Modes for phrase pool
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

/// Contains state for viewing and editing a phrase
pub struct PhraseTui {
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
