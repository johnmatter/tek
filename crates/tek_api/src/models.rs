use crate::*;

/// A timer with starting point, current time, and quantization
#[derive(Default, Debug)]
pub struct Clock {
    /// Playback state
    pub playing: RwLock<Option<TransportState>>,
    /// Global sample and usec at which playback started
    pub started: RwLock<Option<(usize, usize)>>,
    /// Current moment in time
    pub current: Instant,
    /// Note quantization factor
    pub quant:   Quantize,
    /// Launch quantization factor
    pub sync:    LaunchSync,
}

pub struct TransportModel {
    jack:      Arc<RwLock<JackClient>>,
    /// Current sample rate, tempo, and PPQ.
    clock:     Arc<Clock>,
    /// JACK transport handle.
    transport: jack::Transport,
    /// Enable metronome?
    metronome: bool,
}

#[derive(Debug)]
pub struct ArrangerModel {
    /// State of the JACK transport.
    transport: TransportModel,
    /// Collection of phrases.
    phrases:   Vec<Arc<RwLock<Phrase>>>,
    /// Collection of tracks.
    tracks:    Vec<ArrangerTrack>,
    /// Collection of scenes.
    scenes:    Vec<ArrangerScene>,
    /// Name of arranger
    name:      Arc<RwLock<String>>,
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
    pub name:   Arc<RwLock<String>>,
    /// Preferred width of track column
    pub width:  usize,
    /// Identifying color of track
    pub color:  ItemColor,
    /// The MIDI player for the track
    pub player: MIDIPlayer
}

pub struct SequencerModel {
    /// State of the JACK transport.
    transport: TransportModel,
    /// State of the phrase pool.
    phrases:   Vec<Arc<RwLock<Phrase>>>,
    /// State of the phrase player.
    player:    MIDIPlayer,
}

#[derive(Debug)]
pub struct MIDIPlayer {
    /// Global timebase
    pub clock:        Arc<Clock>,
    /// Start time and phrase being played
    pub phrase:       Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Start time and next phrase
    pub next_phrase:  Option<(Instant, Option<Arc<RwLock<Phrase>>>)>,
    /// Play input through output.
    pub monitoring:   bool,
    /// Write input to sequence.
    pub recording:    bool,
    /// Overdub input to sequence.
    pub overdub:      bool,
    /// Send all notes off
    pub reset:        bool, // TODO?: after Some(nframes)
    /// Record from MIDI ports to current sequence.
    pub midi_inputs:  Vec<Port<MidiIn>>,
    /// Play from current sequence to MIDI ports
    pub midi_outputs: Vec<Port<MidiOut>>,
    /// MIDI output buffer
    pub midi_note:    Vec<u8>,
    /// MIDI output buffer
    pub midi_chunk:   Vec<Vec<Vec<u8>>>,
    /// Notes currently held at input
    pub notes_in:     Arc<RwLock<[bool; 128]>>,
    /// Notes currently held at output
    pub notes_out:    Arc<RwLock<[bool; 128]>>,
}
