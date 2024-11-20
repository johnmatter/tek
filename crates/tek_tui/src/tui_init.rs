use crate::*;

/// Create app state from JACK handle.
impl TryFrom<&Arc<RwLock<JackClient>>> for TransportTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            cursor: (0, 0),
            state:  TransportModel::from(jack.read().unwrap().transport()),
            jack:   jack.clone(),
            size:   Measure::new(),
        })
    }
}

impl TryFrom<&Arc<RwLock<JackClient>>> for SequencerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            cursor:       (0, 0),
            entered:      false,
            jack:         jack.clone(),
            phrases:      vec![],
            phrases_mode: None,
            size:         Measure::new(),
            split:        20,
            view_phrase:  0,
            transport:    TransportModel::from(jack.read().unwrap().transport()),
            player:       PhrasePlayerModel::default(),
            editor:       PhraseEditorModel::default(),
        })
    }
}

impl TryFrom<&Arc<RwLock<JackClient>>> for ArrangerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            color:        Color::Rgb(28, 35, 25).into(),
            cursor:       (0, 0),
            entered:      false,
            history:      vec![],
            jack:         jack.clone(),
            menu_bar:     None,
            midi_buf:     vec![],
            mode:         ArrangerMode::Vertical(2),
            name:         Arc::new(RwLock::new(String::new())),
            note_buf:     vec![],
            phrase:       0,
            phrases:      vec![],
            phrases_mode: None,
            scenes:       vec![],
            selected:     ArrangerSelection::Clip(0, 0),
            size:         Measure::new(),
            splits:       [20, 20],
            status_bar:   None,
            tracks:       vec![],
            transport:    TransportModel::from(jack.read().unwrap().transport()),
        })
    }
}

