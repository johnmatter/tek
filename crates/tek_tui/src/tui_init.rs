use crate::*;

/// Create app state from JACK handle.
impl TryFrom<&Arc<RwLock<JackClient>>> for TransportTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            current:   Instant::default(),
            cursor:    (0, 0),
            focus:     TransportFocus::PlayPause,
            focused:   false,
            jack:      jack.clone(),
            metronome: false,
            playing:   RwLock::new(None),
            quant:     Quantize::default(),
            size:      Measure::new(),
            started:   RwLock::new(None),
            sync:      LaunchSync::default(),
            transport: jack.read().unwrap().transport(),
        })
    }
}

impl TryFrom<&Arc<RwLock<JackClient>>> for SequencerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            current:      Instant::default(),
            cursor:       (0, 0),
            entered:      false,
            jack:         jack.clone(),
            metronome:    false,
            midi_buf:     vec![],
            midi_inputs:  vec![],
            midi_outputs: vec![],
            monitoring:   true,
            next_phrase:  None,
            note_buf:     vec![],
            notes_in:     RwLock::new([false;128]).into(),
            notes_out:    RwLock::new([false;128]).into(),
            overdub:      true,
            phrases:      vec![],
            phrases_mode: None,
            play_phrase:  None,
            playing:      RwLock::new(None),
            quant:        Quantize::default(),
            recording:    true,
            reset:        false,
            size:         Measure::new(),
            split:        20,
            started:      RwLock::new(None),
            sync:         LaunchSync::default(),
            transport:    jack.read().unwrap().transport(),
            view_phrase:  0,
        })
    }
}

impl TryFrom<&Arc<RwLock<JackClient>>> for ArrangerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self {
            color:        Color::Rgb(28, 35, 25).into(),
            current:      Instant::default(),
            cursor:       (0, 0),
            entered:      false,
            history:      vec![],
            jack:         jack.clone(),
            menu_bar:     None,
            metronome:    false,
            midi_buf:     vec![],
            mode:         ArrangerMode::Vertical(2),
            name:         Arc::new(RwLock::new(String::new())),
            note_buf:     vec![],
            phrase:       0,
            phrases:      vec![],
            phrases_mode: None,
            playing:      None.into(),
            quant:        Default::default(),
            scenes:       vec![],
            selected:     ArrangerSelection::Clip(0, 0),
            size:         Measure::new(),
            splits:       [20, 20],
            started:      None.into(),
            status_bar:   None,
            sync:         Default::default(),
            tracks:       vec![],
            transport:    jack.read().unwrap().transport(),
        })
    }
}

