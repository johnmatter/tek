use crate::*;

pub type ArrangerApp = AppContainer<
    Tui,
    ArrangerModel,
    ArrangerView<Tui>,
    ArrangerViewCommand,
    ArrangerAudio,
    ArrangerStatusBar
>;

impl ArrangerApp {
    pub fn run <'a> (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        let clock = Arc::new(Clock::from(Instant::default()));

        let transport = Arc::new(RwLock::new(tek_api::Transport {
            metronome: false,
            transport: jack.read().unwrap().transport(),
            jack:      jack.clone(),
            clock:     clock.clone()
        }));

        let phrases = Arc::new(RwLock::new(PhrasePool {
            phrases: vec![]
        }));

        let player = Arc::new(RwLock::new(MIDIPlayer::new(jack, &clock, "preview")?));

        let arrangement = Arc::new(RwLock::new(Arrangement {
            jack:      jack.clone(),
            clock:     clock.clone(),
            name:      Arc::new(RwLock::new(String::new())),
            phrases:   phrases.read().unwrap().phrases.clone(), // FIXME
            tracks:    vec![],
            scenes:    vec![],
        }));

        let sequencer = Arc::new(RwLock::new(SequencerModel {
            transport: transport.clone(),
            phrases:   phrases.clone(),
            player:    player.clone(),
        }));

        let model = Arc::new(RwLock::new(ArrangerModel {
            arrangement: arrangement.clone(),
            sequencer:   sequencer.clone(),
            transport:   transport.clone(),
            phrases:     phrases.clone(),
        }));

        Ok(Self::new(
            &model,
            ArrangerView::from(&model),
            ArrangerAudio(arrangement.clone()),
            None,
            None
        ))
    }
}

pub struct ArrangerModel {
    pub arrangement: Arc<RwLock<Arrangement>>,
    pub sequencer:   Arc<RwLock<SequencerModel>>,
    pub transport:   Arc<RwLock<tek_api::Transport>>,
    pub phrases:     Arc<RwLock<PhrasePool>>,
}

impl<E: Engine> From<&Arc<RwLock<ArrangerModel>>> for ArrangerView<E> {
    fn from (model: &Arc<RwLock<ArrangerModel>>) -> Self {
        let mut view = Self {
            model:     model.clone(),
            sequencer: SequencerView::from(&model.read().unwrap().sequencer),
            split:     20,
            selected:  ArrangementEditorFocus::Clip(0, 0),
            mode:      ArrangementEditorMode::Vertical(2),
            color:     Color::Rgb(28, 35, 25).into(),
            size:      Measure::new(),
            focused:   false,
            entered:   false,
        };
        view.update_focus();
        view
    }
}

/// Root level object for standalone `tek_arranger`
pub struct ArrangerView<E: Engine> {
    pub model:       Arc<RwLock<ArrangerModel>>,
    /// Sequencer component
    pub sequencer:   SequencerView<E>,
    /// Height of arrangement
    pub split:       u16,
    /// Currently selected element.
    pub selected:    ArrangementEditorFocus,
    /// Display mode of arranger
    pub mode:        ArrangementEditorMode,
    /// Background color of arrangement
    pub color:       ItemColor,
    /// Whether the arranger is currently focused
    pub focused:     bool,
    /// Whether this is currently in edit mode
    pub entered:     bool,
    /// Width and height of arrangement area at last render
    pub size:        Measure<E>,
}

/// Display mode of arranger
#[derive(Clone, PartialEq)]
pub enum ArrangementEditorMode {
    /// Tracks are rows
    Horizontal,
    /// Tracks are columns
    Vertical(usize),
}

/// Arranger display mode can be cycled
impl ArrangementEditorMode {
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

impl<E: Engine> Audio for ArrangerView<E> {
    #[inline] fn process (&mut self, _: &Client, _: &ProcessScope) -> Control {
        // FIXME: one of these per playing track
        if let ArrangementEditorFocus::Clip(t, s) = self.selected {
            let phrase = self.model.scenes.get(s).map(|scene|scene.clips.get(t));
            if let Some(Some(Some(phrase))) = phrase {
                if let Some(track) = self.model.tracks.get(t) {
                    if let Some((ref started_at, Some(ref playing))) = track.player.phrase {
                        let phrase = phrase.read().unwrap();
                        if *playing.read().unwrap() == *phrase {
                            let pulse = self.sequencer.transport.model.clock.current.pulse.get();
                            let start = started_at.pulse.get();
                            let now   = (pulse - start) % phrase.length as f64;
                            self.sequencer.editor.now.set(now);
                            return Control::Continue
                        }
                    }
                }
            }
        }
        self.sequencer.editor.now.set(0.);
        return Control::Continue
    }
}

/// Layout for standalone arranger app.
impl Content for ArrangerView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Split::up(
            1,
            widget(&self.sequencer.transport),
            Split::down(
                self.split,
                lay!(
                    Layers::new(move |add|{
                        match self.mode {
                            ArrangementEditorMode::Horizontal =>
                                add(&arranger_content_horizontal(self))?,
                            ArrangementEditorMode::Vertical(factor) =>
                                add(&arranger_content_vertical(self, factor))?
                        };
                        add(&self.size)
                    })
                        .grow_y(1)
                        .border(Lozenge(Style::default()
                            .bg(TuiTheme::border_bg())
                            .fg(TuiTheme::border_fg(self.focused)))),
                    widget(&self.size),
                    widget(&format!("[{}] Arrangement", if self.entered {
                        "■"
                    } else {
                        " "
                    }))
                        .fg(TuiTheme::title_fg(self.focused))
                        .push_x(1),
                ),
                Split::right(
                    self.sequencer.split,
                    widget(&self.sequencer.phrases),
                    widget(&self.sequencer.editor),
                )
            )
        )
    }
}

/// General methods for arranger
impl<E: Engine> ArrangerView<E> {

    /// Focus the editor with the current phrase
    pub fn show_phrase (&mut self) {
        let arrangement = self.model.read().unwrap().arrangement.read().unwrap();
        self.sequencer.editor.show(self.selected_phrase().as_ref());
    }

    pub fn activate (&mut self) {
        let arrangement = self.model.read().unwrap().arrangement.read().unwrap();
        match self.selected {
            ArrangementEditorFocus::Scene(s) => {
                for (t, track) in self.model.tracks.iter_mut().enumerate() {
                    let player = &mut track.player;
                    let clip = self.model.scenes[s].clips[t].as_ref();
                    if player.phrase.is_some() || clip.is_some() {
                        player.enqueue_next(clip);
                    }
                }
                // TODO make transport available here, so that
                // activating a scene when stopped starts playback
                //if self.is_stopped() {
                    //self.transport.toggle_play()
                //}
            },
            ArrangementEditorFocus::Clip(t, s) => {
                let clip = self.model.scenes[s].clips[t].as_ref();
                self.model.tracks[t].player.enqueue_next(clip);
            },
            _ => {}
        }
    }

    pub fn is_first_row (&self) -> bool {
        let arrangement = self.model.read().unwrap().arrangement.read().unwrap();
        let selected = self.selected;
        selected.is_mix() || selected.is_track()
    }

    pub fn is_last_row (&self) -> bool {
        let arrangement = self.model.read().unwrap().arrangement.read().unwrap();
        let selected = self.selected;
        (self.model.scenes.len() == 0 && (selected.is_mix() || selected.is_track())) || match selected {
            ArrangementEditorFocus::Scene(s)   => s == self.model.scenes.len() - 1,
            ArrangementEditorFocus::Clip(_, s) => s == self.model.scenes.len() - 1,
            _ => false
        }
    }

    pub fn toggle_loop (&mut self) {
        if let Some(phrase) = self.selected_phrase() {
            phrase.write().unwrap().toggle_loop()
        }
    }

    pub fn randomize_color (&mut self) {
        let arrangement = self.model.read().unwrap().arrangement.read().unwrap();
        match self.selected {
            ArrangementEditorFocus::Mix        => {
                self.color = ItemColor::random_dark()
            },
            ArrangementEditorFocus::Track(t)   => {
                self.model.tracks[t].color = ItemColor::random()
            },
            ArrangementEditorFocus::Scene(s)   => {
                self.model.scenes[s].color = ItemColor::random()
            },
            ArrangementEditorFocus::Clip(t, s) => {
                if let Some(phrase) = &self.model.scenes[s].clips[t] {
                    phrase.write().unwrap().color = ItemColorTriplet::random();
                }
            }
        }
    }
    pub fn selected_scene (&self) -> Option<&ArrangementScene> {
        self.selected.scene().map(|s|self.model.scenes.get(s)).flatten()
    }
    pub fn selected_scene_mut (&mut self) -> Option<&mut ArrangementScene> {
        self.selected.scene().map(|s|self.model.scenes.get_mut(s)).flatten()
    }
    pub fn selected_phrase (&self) -> Option<Arc<RwLock<Phrase>>> {
        self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    }
}
