use crate::*;

/// Stores and displays time-related info.
pub struct TransportTui {
    jack:      Arc<RwLock<JackClient>>,
    /// Playback state
    playing:   RwLock<Option<TransportState>>,
    /// Global sample and usec at which playback started
    started:   RwLock<Option<(usize, usize)>>,
    /// Current moment in time
    current:   Instant,
    /// Note quantization factor
    quant:     Quantize,
    /// Launch quantization factor
    sync:      LaunchSync,
    /// JACK transport handle.
    transport: jack::Transport,
    /// Enable metronome?
    metronome: bool,
    focus:     TransportFocus,
    focused:   bool,
    size:      Measure<Tui>,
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

/// Root view for standalone `tek_arranger`
pub struct ArrangerTui {
    pub jack:       Arc<RwLock<JackClient>>,
    pub transport:  jack::Transport,
    pub playing:    RwLock<Option<TransportState>>,
    pub started:    RwLock<Option<(usize, usize)>>,
    pub current:    Instant,
    pub quant:      Quantize,
    pub sync:       LaunchSync,
    pub metronome:  bool,
    pub phrases:    Vec<Arc<RwLock<Phrase>>>,
    pub phrase:     usize,
    pub tracks:     Vec<ArrangerTrack>,
    pub scenes:     Vec<ArrangerScene>,
    pub name:       Arc<RwLock<String>>,
    pub splits:     [u16;2],
    pub selected:   ArrangerSelection,
    pub mode:       ArrangerMode,
    pub color:      ItemColor,
    pub entered:    bool,
    pub size:       Measure<Tui>,
    pub note_buf:   Vec<u8>,
    pub midi_buf:   Vec<Vec<Vec<u8>>>,
    pub cursor:     (usize, usize),
    pub menu_bar:   Option<MenuBar<Tui, Self, ArrangerCommand>>,
    pub status_bar: Option<ArrangerStatus>,
    pub history:    Vec<ArrangerCommand>,
}

#[derive(Default, Debug, Clone)]
pub struct ArrangerScene {
    /// Name of scene
    pub name:  Arc<RwLock<String>>,
    /// Clips in scene, one per track
    pub clips: Vec<Option<Arc<RwLock<Phrase>>>>,
    /// Identifying color of scene
    pub color: ItemColor,
}

#[derive(Debug)]
pub struct ArrangerTrack {
    /// Name of track
    name:        Arc<RwLock<String>>,
    /// Preferred width of track column
    width:       usize,
    /// Identifying color of track
    color:       ItemColor,
    /// Start time and phrase being played
    play_phrase: Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    next_phrase: Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    monitoring:  bool,
    /// Write input to sequence.
    recording:   bool,
    /// Overdub input to sequence.
    overdub:     bool,
    /// Send all notes off
    reset:       bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    midi_ins:    Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    midi_outs:   Vec<Port<MidiOut>>,
    /// Notes currently held at input
    notes_in:    Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    notes_out:   Arc<RwLock<[bool; 128]>>,
    ///// MIDI output buffer
    //midi_note:    Vec<u8>,
    ///// MIDI output buffer
    //midi_chunk:   Vec<Vec<Vec<u8>>>,
}

pub struct PhrasesTui {
    /// Collection of phrases
    pub phrases: Vec<Arc<RwLock<Phrase>>>,
    /// Selected phrase
    pub phrase:  usize,
    /// Scroll offset
    pub scroll:  usize,
    /// Mode switch
    pub mode:    Option<PhrasesMode>,
    /// Whether this widget is focused
    pub focused: bool,
    /// Whether this widget is entered
    pub entered: bool,
}

/// Modes for phrase pool
pub enum PhrasesMode {
    /// Renaming a pattern
    Rename(usize, String),
    /// Editing the length of a pattern
    Length(usize, usize, PhraseLengthFocus),
}

/// Contains state for viewing and editing a phrase
pub struct PhraseTui {
    /// Phrase being played
    pub phrase:    Option<Arc<RwLock<Phrase>>>,
    /// Length of note that will be inserted, in pulses
    pub note_len:  usize,
    /// The full piano keys are rendered to this buffer
    pub keys:      Buffer,
    /// The full piano roll is rendered to this buffer
    pub buffer:    BigBuffer,
    /// Cursor/scroll/zoom in pitch axis
    pub note_axis: RwLock<FixedAxis<usize>>,
    /// Cursor/scroll/zoom in time axis
    pub time_axis: RwLock<ScaledAxis<usize>>,
    /// Whether this widget is focused
    pub focused:   bool,
    /// Whether note enter mode is enabled
    pub entered:   bool,
    /// Display mode
    pub mode:      bool,
    /// Notes currently held at input
    pub notes_in:  Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub notes_out: Arc<RwLock<[bool; 128]>>,
    /// Current position of global playhead
    pub now:       Arc<Pulse>,
    /// Width and height of notes area at last render
    pub size:      Measure<Tui>
}
