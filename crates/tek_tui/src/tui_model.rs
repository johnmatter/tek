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

#[derive(Default, Debug, Clone)]
pub struct ArrangerScene {
    /// Name of scene
    pub(crate) name:  Arc<RwLock<String>>,
    /// Clips in scene, one per track
    pub(crate) clips: Vec<Option<Arc<RwLock<Phrase>>>>,
    /// Identifying color of scene
    pub(crate) color: ItemColor,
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
