use crate::*;

/// Root view for standalone `tek_arranger`
pub struct ArrangerTui {
    pub jack:       Arc<RwLock<JackClient>>,
    pub clock:      ClockModel,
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
    pub note_buf:   Vec<u8>,
    pub midi_buf:   Vec<Vec<Vec<u8>>>,
    pub editor:     PhraseEditorModel,
    pub focus:      FocusState<AppFocus<ArrangerFocus>>,
    pub perf:       PerfModel,
}

impl TryFrom<&Arc<RwLock<JackClient>>> for ArrangerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            jack:       jack.clone(),
            clock:      ClockModel::from(&Arc::new(jack.read().unwrap().transport())),
            phrases:    PhrasesModel::default(),
            editor:     PhraseEditorModel::default(),
            selected:   ArrangerSelection::Clip(0, 0),
            scenes:     vec![],
            tracks:     vec![],
            color:      Color::Rgb(28, 35, 25).into(),
            history:    vec![],
            mode:       ArrangerMode::Vertical(2),
            name:       Arc::new(RwLock::new(String::new())),
            size:       Measure::new(),
            cursor:     (0, 0),
            splits:     [20, 20],
            entered:    false,
            menu_bar:   None,
            status_bar: None,
            midi_buf:   vec![vec![];65536],
            note_buf:   vec![],
            focus:      FocusState::Entered(AppFocus::Content(ArrangerFocus::Transport(TransportFocus::Bpm))),
            perf:       PerfModel::default(),
        })
    }
}

/// Sections in the arranger app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ArrangerFocus {
    /// The transport (toolbar) is focused
    Transport(TransportFocus),
    /// The arrangement (grid) is focused
    Arranger,
    /// The phrase list (pool) is focused
    Phrases,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}
