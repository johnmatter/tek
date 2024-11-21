use crate::*;

/// Stores and displays time-related info.
pub struct TransportTui {
    pub jack:   Arc<RwLock<JackClient>>,
    pub state:  TransportModel,
    pub size:   Measure<Tui>,
    pub cursor: (usize, usize),
}

/// Root view for standalone `tek_sequencer`.
pub struct SequencerTui {
    pub jack:      Arc<RwLock<JackClient>>,
    pub transport: TransportModel,
    pub phrases:   PhrasesModel,
    pub player:    PhrasePlayerModel,
    pub editor:    PhraseEditorModel,
    pub size:      Measure<Tui>,
    pub cursor:    (usize, usize),
    pub split:     u16,
    pub entered:   bool,
    /// MIDI output buffer
    pub note_buf:    Vec<u8>,
    /// MIDI output buffer
    pub midi_buf:    Vec<Vec<Vec<u8>>>,
}

/// Root view for standalone `tek_arranger`
pub struct ArrangerTui {
    pub jack:       Arc<RwLock<JackClient>>,
    pub transport:  TransportModel,
    pub phrases:    PhrasesModel,
    pub tracks:     Vec<ArrangerTrack>,
    pub scenes:     Vec<ArrangerScene>,
    pub name:       Arc<RwLock<String>>,
    pub splits:     [u16;2],
    pub selected:   ArrangerSelection,
    pub mode:       ArrangerMode,
    pub color:      ItemColor,
    pub entered:    bool,
    pub size:       Measure<Tui>,
    pub cursor:     (usize, usize),
    pub menu_bar:   Option<MenuBar<Tui, Self, ArrangerCommand>>,
    pub status_bar: Option<ArrangerStatus>,
    pub history:    Vec<ArrangerCommand>,
    /// MIDI output buffer
    pub note_buf:    Vec<u8>,
    /// MIDI output buffer
    pub midi_buf:    Vec<Vec<Vec<u8>>>,
    /// MIDI editor state
    pub editor: PhraseEditorModel,
}
