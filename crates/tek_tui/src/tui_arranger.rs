use crate::*;

impl TryFrom<&Arc<RwLock<JackClient>>> for ArrangerApp<Tui> {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        Ok(Self::new(ArrangerView {
            name:      Arc::new(RwLock::new(String::new())),
            phrases:   vec![],
            scenes:    vec![],
            tracks:    vec![],
            metronome: false,
            transport: jack.read().unwrap().transport(),
            jack:      jack.clone(),
            selected:  ArrangerSelection::Clip(0, 0),
            mode:      ArrangerMode::Vertical(2),
            color:     Color::Rgb(28, 35, 25).into(),
            size:      Measure::new(),
            focused:   false,
            entered:   false,
        }.into(), None, None))
    }
}

pub type ArrangerApp<E: Engine> = AppView<
    E,
    ArrangerView<E>,
    ArrangerAppCommand,
    ArrangerStatusBar
>;

impl<E: Engine> Audio for ArrangerApp<E> {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        ArrangerRefAudio(self.app).process(client, scope)
    }
}

/// Handle top-level events in standalone arranger.
impl Handle<Tui> for ArrangerApp<Tui> {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        ArrangerAppCommand::execute_with_state(self, i)
    }
}

pub type ArrangerAppCommand = AppViewCommand<ArrangerViewCommand>;

#[derive(Clone, Debug)]
pub enum ArrangerViewCommand {
    Clear,
    Scene(ArrangerSceneCommand),
    Track(ArrangerTrackCommand),
    Clip(ArrangerClipCommand),
    Select(ArrangerSelection),
    Zoom(usize),
    Clock(ClockCommand),
    Playhead(PlayheadCommand),
    Phrases(PhrasePoolViewCommand),
    Editor(PhraseEditorCommand),
    EditPhrase(Option<Arc<RwLock<Phrase>>>),
}

impl InputToCommand<Tui, ArrangerApp<Tui>> for ArrangerAppCommand {
    fn input_to_command (view: &ArrangerApp<Tui>, input: &TuiInput) -> Option<Self> {
        use AppViewFocus::*;
        use FocusCommand::*;
        use ArrangerViewCommand::*;
        Some(match input.event() {
            key!(KeyCode::Tab)           => Self::Focus(Next),
            key!(Shift-KeyCode::Tab)     => Self::Focus(Prev),
            key!(KeyCode::BackTab)       => Self::Focus(Prev),
            key!(Shift-KeyCode::BackTab) => Self::Focus(Prev),
            key!(KeyCode::Up)            => Self::Focus(Up),
            key!(KeyCode::Down)          => Self::Focus(Down),
            key!(KeyCode::Left)          => Self::Focus(Left),
            key!(KeyCode::Right)         => Self::Focus(Right),
            key!(KeyCode::Enter)         => Self::Focus(Enter),
            key!(KeyCode::Esc)           => Self::Focus(Exit),
            key!(KeyCode::Char(' '))     => {
                Self::App(Playhead(PlayheadCommand::Play(None)))
            },
            _ => Self::App(match view.focused() {
                Content(ArrangerViewFocus::Transport) => {
                    match TransportCommand::input_to_command(&view.app.transport, input)? {
                        Focus(command) => {
                            todo!()
                        },
                        App(Clock(command)) => {
                            todo!()
                        },
                        App(Playhead(command)) => {
                            todo!()
                        },
                    }
                },
                Content(ArrangerViewFocus::PhraseEditor) => Editor(
                    PhraseEditorCommand::input_to_command(&view.app.editor, input)?
                ),
                Content(ArrangerViewFocus::PhrasePool) => match input.event() {
                    key!(KeyCode::Char('e')) => EditPhrase(
                        Some(view.app.phrases.phrase().clone())
                    ),
                    _ => Phrases(
                        PhrasePoolViewCommand::input_to_command(&view.app.phrases, input)?
                    )
                },
                Content(ArrangerViewFocus::Arranger) => {
                    use ArrangerSelection    as Select;
                    use ArrangerTrackCommand as Track;
                    use ArrangerClipCommand  as Clip;
                    use ArrangerSceneCommand as Scene;
                    match input.event() {
                        key!(KeyCode::Char('e')) => EditPhrase(
                            view.selected_phrase()
                        ),
                        _ => match input.event() {
                            // FIXME: boundary conditions

                            key!(KeyCode::Up) => match view.app.selected {
                                Select::Mix        => return None,
                                Select::Track(t)   => return None,
                                Select::Scene(s)   => Select(Select::Scene(s - 1)),
                                Select::Clip(t, s) => Select(Select::Clip(t, s - 1)),
                            },

                            key!(KeyCode::Down)  => match view.app.selected {
                                Select::Mix        => Select(Select::Scene(0)),
                                Select::Track(t)   => Select(Select::Clip(t, 0)),
                                Select::Scene(s)   => Select(Select::Scene(s + 1)),
                                Select::Clip(t, s) => Select(Select::Clip(t, s + 1)),
                            },

                            key!(KeyCode::Left)  => match view.app.selected {
                                Select::Mix        => return None,
                                Select::Track(t)   => Select(Select::Track(t - 1)),
                                Select::Scene(s)   => return None,
                                Select::Clip(t, s) => Select(Select::Clip(t - 1, s)),
                            },

                            key!(KeyCode::Right) => match view.app.selected {
                                Select::Mix        => return None,
                                Select::Track(t)   => Select(Select::Track(t + 1)),
                                Select::Scene(s)   => Select(Select::Clip(0, s)),
                                Select::Clip(t, s) => Select(Select::Clip(t, s - 1)),
                            },

                            key!(KeyCode::Char('+')) => Zoom(0),

                            key!(KeyCode::Char('=')) => Zoom(0),

                            key!(KeyCode::Char('_')) => Zoom(0),

                            key!(KeyCode::Char('-')) => Zoom(0),

                            key!(KeyCode::Char('`')) => { todo!("toggle view mode") },

                            key!(KeyCode::Char(',')) => match view.app.selected {
                                Select::Mix        => Zoom(0),
                                Select::Track(t)   => Track(Track::Swap(t, t - 1)),
                                Select::Scene(s)   => Scene(Scene::Swap(s, s - 1)),
                                Select::Clip(t, s) => Clip(Clip::Set(t, s, None)),
                            },

                            key!(KeyCode::Char('.')) => match view.app.selected {
                                Select::Mix        => Zoom(0),
                                Select::Track(t)   => Track(Track::Swap(t, t + 1)),
                                Select::Scene(s)   => Scene(Scene::Swap(s, s + 1)),
                                Select::Clip(t, s) => Clip(Clip::Set(t, s, None)),
                            },

                            key!(KeyCode::Char('<')) => match view.app.selected {
                                Select::Mix        => Zoom(0),
                                Select::Track(t)   => Track(Track::Swap(t, t - 1)),
                                Select::Scene(s)   => Scene(Scene::Swap(s, s - 1)),
                                Select::Clip(t, s) => Clip(Clip::Set(t, s, None)),
                            },

                            key!(KeyCode::Char('>')) => match view.app.selected {
                                Select::Mix        => Zoom(0),
                                Select::Track(t)   => Track(Track::Swap(t, t + 1)),
                                Select::Scene(s)   => Scene(Scene::Swap(s, s + 1)),
                                Select::Clip(t, s) => Clip(Clip::Set(t, s, None)),
                            },

                            key!(KeyCode::Enter) => match view.app.selected {
                                Select::Mix        => return None,
                                Select::Track(t)   => return None,
                                Select::Scene(s)   => Scene(Scene::Play(s)),
                                Select::Clip(t, s) => return None,
                            },

                            key!(KeyCode::Delete) => match view.app.selected {
                                Select::Mix        => Clear,
                                Select::Track(t)   => Track(Track::Delete(t)),
                                Select::Scene(s)   => Scene(Scene::Delete(s)),
                                Select::Clip(t, s) => Clip(Clip::Set(t, s, None)),
                            },

                            key!(KeyCode::Char('c')) => Clip(Clip::RandomColor),

                            key!(KeyCode::Char('s')) => match view.app.selected {
                                Select::Clip(t, s) => Clip(Clip::Set(t, s, None)),
                                _ => return None,
                            },

                            key!(KeyCode::Char('g')) => match view.app.selected {
                                Select::Clip(t, s) => Clip(Clip::Get(t, s)),
                                _ => return None,
                            },

                            key!(Ctrl-KeyCode::Char('a')) => Scene(Scene::Add),

                            key!(Ctrl-KeyCode::Char('t')) => Track(Track::Add),

                            key!(KeyCode::Char('l'))      => Clip(Clip::SetLoop(false)),

                            _ => return None
                        }
                    }
                }
            })
        })
    }
}

impl Command<ArrangerApp<Tui>> for ArrangerAppCommand {
    fn execute (self, state: &mut ArrangerApp<Tui>) -> Perhaps<Self> {
        use AppViewCommand::*;
        let undo = match self {
            Focus(cmd) => { delegate(cmd, Focus, state) },
            App(cmd)   => { delegate(cmd, App,   state) }
            _ => {todo!()}
        }?;
        state.show_phrase();
        state.update_status();
        return Ok(undo);
    }
}

impl Command<ArrangerApp<Tui>> for ArrangerViewCommand {
    fn execute (self, state: &mut ArrangerApp<Tui>) -> Perhaps<Self> {
        use ArrangerViewCommand::*;
        match self {
            Scene(cmd)         => { delegate(cmd, Scene,    &mut state.app) },
            Track(cmd)         => { delegate(cmd, Track,    &mut state.app) },
            Clip(cmd)          => { delegate(cmd, Clip,     &mut state.app) },
            Phrases(cmd)       => { delegate(cmd, Phrases,  &mut state.app) },
            Editor(cmd)        => { delegate(cmd, Editor,   &mut state.app) },
            Clock(cmd)         => { delegate(cmd, Clock,    &mut state.app) },
            Playhead(cmd)      => { delegate(cmd, Playhead, &mut state.app) },
            Zoom(zoom)         => { todo!(); },
            Select(selected)   => { state.selected = selected; Ok(None) },
            EditPhrase(phrase) => {
                state.editor.phrase = phrase.clone();
                state.focus(ArrangerViewFocus::PhraseEditor);
                state.focus_enter();
                Ok(None)
            }
        }
    }
}

/// Root view for standalone `tek_arranger`
pub struct ArrangerView<E: Engine> {
    jack:      Arc<RwLock<JackClient>>,
    playing:   RwLock<Option<TransportState>>,
    started:   RwLock<Option<(usize, usize)>>,
    current:   Instant,
    quant:     Quantize,
    sync:      LaunchSync,
    transport: jack::Transport,
    metronome: bool,
    phrases:   Vec<Arc<RwLock<Phrase>>>,
    phrase:    usize,
    tracks:    Vec<ArrangerTrack>,
    scenes:    Vec<ArrangerScene>,
    name:      Arc<RwLock<String>>,
    splits:    [u16;2],
    selected:  ArrangerSelection,
    mode:      ArrangerMode,
    color:     ItemColor,
    editor:    PhraseEditor<E>,
    focused:   bool,
    entered:   bool,
    size:      Measure<E>,
}

impl HasJack for ArrangerView<Tui> {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.transport.jack()
    }
}

impl ClockApi for ArrangerView<Tui> {
    fn timebase (&self) -> &Arc<Timebase> {
        &self.current.timebase
    }
    fn quant (&self) -> &Quantize {
        &self.quant
    }
    fn sync (&self) -> &LaunchSync {
        &self.sync
    }
}

impl PlayheadApi for ArrangerView<Tui> {
    fn current (&self) -> &Instant {
        &self.current
    }
    fn transport (&self) -> &jack::Transport {
        &self.transport
    }
    fn playing (&self) -> &RwLock<Option<TransportState>> {
        &self.playing
    }
    fn started (&self) -> &RwLock<Option<(usize, usize)>> {
        &self.started
    }
}

impl HasPhrases for ArrangerView<Tui> {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl HasTracks<ArrangerTrack> for ArrangerView<Tui> {
    fn tracks (&self) -> &Vec<ArrangerTrack> {
        &self.tracks
    }
    fn tracks_mut (&mut self) -> &mut Vec<ArrangerTrack> {
        &mut self.tracks
    }
    fn track_add (&mut self, name: Option<&str>, color: Option<ItemColor>)
        -> Usually<&mut ArrangerTrack>
    {
        let name = name.map_or_else(||self.track_default_name(), |x|x.to_string());
        let track = ArrangerTrack {
            name:   Arc::new(name.into()),
            color:  color.unwrap_or_else(||ItemColor::random()),
            width:  name.len() + 2,
            //player: MIDIPlayer::new(&self.jack(), &self.clock(), name.as_str())?,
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

impl HasScenes<ArrangerScene> for ArrangerView<Tui> {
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
}

/// Display mode of arranger
#[derive(Clone, PartialEq)]
pub enum ArrangerMode {
    /// Tracks are rows
    Horizontal,
    /// Tracks are columns
    Vertical(usize),
}

/// Sections in the arranger app that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ArrangerViewFocus {
    /// The transport (toolbar) is focused
    Transport,
    /// The arrangement (grid) is focused
    Arranger,
    /// The phrase list (pool) is focused
    PhrasePool,
    /// The phrase editor (sequencer) is focused
    PhraseEditor,
}

#[derive(PartialEq, Clone, Copy, Debug)]
/// Represents the current user selection in the arranger
pub enum ArrangerSelection {
    /// The whole mix is selected
    Mix,
    /// A track is selected.
    Track(usize),
    /// A scene is selected.
    Scene(usize),
    /// A clip (track × scene) is selected.
    Clip(usize, usize),
}

/// Status bar for arranger app
#[derive(Copy, Clone, Debug)]
pub enum ArrangerStatusBar {
    Transport,
    ArrangerMix,
    ArrangerTrack,
    ArrangerScene,
    ArrangerClip,
    PhrasePool,
    PhraseView,
    PhraseEdit,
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

/// Layout for standalone arranger app.
impl Content for ArrangerView<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Split::up(
            1,
            widget(&self.transport),
            Split::down(
                self.split,
                lay!(
                    Layers::new(move |add|{
                        match self.mode {
                            ArrangerMode::Horizontal =>
                                add(&arranger_content_horizontal(self))?,
                            ArrangerMode::Vertical(factor) =>
                                add(&arranger_content_vertical(self, factor))?
                        };
                        add(&self.size)
                    })
                        .grow_y(1)
                        .border(Lozenge(Style::default()
                            .bg(TuiTheme::border_bg())
                            .fg(TuiTheme::border_fg(self.focused)))),
                    widget(&self.size),
                    widget(&format!("[{}] Arranger", if self.entered {
                        "■"
                    } else {
                        " "
                    }))
                        .fg(TuiTheme::title_fg(self.focused))
                        .push_x(1),
                ),
                Split::right(
                    self.split,
                    widget(&self.phrases),
                    widget(&self.editor),
                )
            )
        )
    }
}

/// General methods for arranger
impl<E: Engine> ArrangerView<E> {

    /// Focus the editor with the current phrase
    pub fn show_phrase (&mut self) {
        self.editor.show(self.selected_phrase().as_ref());
    }

    pub fn activate (&mut self) {
        let scenes = self.scenes();
        let tracks = self.tracks_mut();
        match self.selected {
            ArrangerSelection::Scene(s) => {
                for (t, track) in tracks.iter_mut().enumerate() {
                    let player = &mut track.player;
                    let clip = scenes[s].clips[t].as_ref();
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
            ArrangerSelection::Clip(t, s) => {
                tracks[t].player.enqueue_next(scenes[s].clips[t]);
            },
            _ => {}
        }
    }

    pub fn is_first_row (&self) -> bool {
        let selected = self.selected;
        selected.is_mix() || selected.is_track()
    }

    pub fn is_last_row (&self) -> bool {
        let selected = self.selected;
        (self.scenes().len() == 0 && (selected.is_mix() || selected.is_track())) || match selected {
            ArrangerSelection::Scene(s)   => s == self.scenes().len() - 1,
            ArrangerSelection::Clip(_, s) => s == self.scenes().len() - 1,
            _ => false
        }
    }

    pub fn toggle_loop (&mut self) {
        if let Some(phrase) = self.selected_phrase() {
            phrase.write().unwrap().toggle_loop()
        }
    }

    pub fn randomize_color (&mut self) {
        match self.selected {
            ArrangerSelection::Mix        => {
                self.color = ItemColor::random_dark()
            },
            ArrangerSelection::Track(t)   => {
                self.tracks_mut()[t].color = ItemColor::random()
            },
            ArrangerSelection::Scene(s)   => {
                self.scenes_mut()[s].color = ItemColor::random()
            },
            ArrangerSelection::Clip(t, s) => {
                if let Some(phrase) = &self.scenes_mut()[s].clips[t] {
                    phrase.write().unwrap().color = ItemColorTriplet::random();
                }
            }
        }
    }
    pub fn selected_scene (&self) -> Option<&ArrangerScene> {
        self.selected.scene().map(|s|self.scenes().get(s)).flatten()
    }
    pub fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        self.selected.scene().map(|s|self.scenes_mut().get_mut(s)).flatten()
    }
    pub fn selected_phrase (&self) -> Option<Arc<RwLock<Phrase>>> {
        self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    }
}

impl<E: Engine> Audio for ArrangerView<E> {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if self.process(client, scope) == Control::Quit {
            return Control::Quit
        }
        // FIXME: one of these per playing track
        if let ArrangerSelection::Clip(t, s) = self.selected {
            let phrase = self.scenes().get(s).map(|scene|scene.clips.get(t));
            if let Some(Some(Some(phrase))) = phrase {
                if let Some(track) = self.tracks().get(t) {
                    if let Some((ref started_at, Some(ref playing))) = track.player.phrase {
                        let phrase = phrase.read().unwrap();
                        if *playing.read().unwrap() == *phrase {
                            let pulse = self.current().pulse.get();
                            let start = started_at.pulse.get();
                            let now   = (pulse - start) % phrase.length as f64;
                            self.editor.now.set(now);
                            return Control::Continue
                        }
                    }
                }
            }
        }
        self.editor.now.set(0.);
        return Control::Continue
    }
}

    //pub fn phrase_next (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //if let Some(ref mut phrase) = self.model.scenes[scene].clips[track] {
                //let phrases = self.model.phrases.read().unwrap();
                //let index = phrases.index_of(&*phrase.read().unwrap());
                //if let Some(index) = index {
                    //if index < phrases.len().saturating_sub(1) {
                        //*phrase = phrases[index + 1].clone();
                    //}
                //}
            //}
        //}
    //}
    //pub fn phrase_prev (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //if let Some(ref mut phrase) = self.model.scenes[scene].clips[track] {
                //let phrases = self.model.phrases.read().unwrap();
                //let index = phrases.index_of(&*phrase.read().unwrap());
                //if let Some(index) = index {
                    //if index > 0 {
                        //*phrase = phrases[index - 1].clone();
                    //}
                //}
            //}
        //}
    //}
    
    //pub fn phrase_get (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //if let Some(phrase) = &self.model.scenes[scene].clips[track] {
                //let mut phrases = self.model.phrases.write().unwrap();
                //if let Some(index) = &*phrases.index_of(&*phrase.read().unwrap()) {
                    //self.model.phrase = index;
                //}
            //}
        //}
    //}

    ///// Focus the editor with the current phrase
    //pub fn edit_phrase (&mut self) {
        //if self.arrangement.selected.is_clip() && self.arrangement.phrase().is_none() {
            //self.phrases.append_new(None, Some(self.next_color().into()));
            //self.arrangement.phrase_put();
        //}
        //self.show_phrase();
        //self.focus(ArrangerViewFocus::PhraseEditor);
        //self.editor.entered = true;
    //}

    //pub fn next_color (&self) -> ItemColor {
        //if let ArrangerSelection::Clip(track, scene) = self.arrangement.selected {
            //let track_color = self.arrangement.model.tracks[track].color;
            //let scene_color = self.arrangement.model.scenes[scene].color;
            //track_color.mix(scene_color, 0.5).mix(ItemColor::random(), 0.25)
        //} else {
            //panic!("could not compute next color")
        //}
    //}
    //pub fn phrase_del (&mut self) {
        //let track_index = self.selected.track();
        //let scene_index = self.selected.scene();
        //track_index
            //.and_then(|index|self.model.tracks.get_mut(index).map(|track|(index, track)))
            //.map(|(track_index, _)|scene_index
                //.and_then(|index|self.model.scenes.get_mut(index))
                //.map(|scene|scene.clips[track_index] = None));
    //}
    //pub fn phrase_put (&mut self) {
        //if let ArrangerSelection::Clip(track, scene) = self.selected {
            //self.model.scenes[scene].clips[track] = self.selected_phrase().clone();
        //}
    //}
    //pub fn selected_scene (&self) -> Option<&ArrangerScene> {
        //self.selected.scene().map(|s|self.model.scenes.get(s)).flatten()
    //}
    //pub fn selected_scene_mut (&mut self) -> Option<&mut ArrangerScene> {
        //self.selected.scene().map(|s|self.model.scenes.get_mut(s)).flatten()
    //}
    //pub fn selected_phrase (&self) -> Option<Arc<RwLock<Phrase>>> {
        //self.selected_scene()?.clips.get(self.selected.track()?)?.clone()
    //}

/// Focus layout of arranger app
impl FocusGrid for ArrangerApp<Tui> {
    type Item = AppViewFocus<ArrangerViewFocus>;
    fn cursor (&self) -> (usize, usize) {
        self.cursor
    }
    fn cursor_mut (&mut self) -> &mut (usize, usize) {
        &mut self.cursor
    }
    fn focus_enter (&mut self) {
        use AppViewFocus::*;
        use ArrangerViewFocus::*;
        let focused = self.focused();
        if !self.entered {
            self.entered = focused == Content(Arranger);
            self.app.editor.entered  = focused == Content(PhraseEditor);
            self.app.phrases.entered = focused == Content(PhrasePool);
        }
    }
    fn focus_exit (&mut self) {
        if self.entered {
            self.entered = false;
            self.app.editor.entered  = false;
            self.app.phrases.entered = false;
        }
    }
    fn entered (&self) -> Option<Self::Item> {
        if self.entered {
            Some(self.focused())
        } else {
            None
        }
    }
    fn layout (&self) -> &[&[Self::Item]] {
        use AppViewFocus::*;
        use ArrangerViewFocus::*;
        &[
            &[Menu,                Menu                 ],
            &[Content(Transport),  Content(Transport)   ],
            &[Content(Arranger),   Content(Arranger)    ],
            &[Content(PhrasePool), Content(PhraseEditor)],
        ]
    }
    fn update_focus (&mut self) {
        use AppViewFocus::*;
        use ArrangerViewFocus::*;
        let focused = self.focused();
        self.app.focused = focused == Content(Arranger);
        self.app.transport.focused = focused == Content(Transport);
        self.app.phrases.focused = focused == Content(PhrasePool);
        self.app.editor.focused = focused == Content(PhraseEditor);
        if let Some(mut status_bar) = self.status_bar {
            status_bar.update(&(
                self.focused(),
                self.app.selected,
                self.app.editor.entered
            ))
        }
    }
}

/// Focus identification methods
impl ArrangerSelection {
    pub fn description <E: Engine> (
        &self,
        tracks: &Vec<ArrangerTrack>,
        scenes: &Vec<ArrangerScene>,
    ) -> String {
        format!("Selected: {}", match self {
            Self::Mix => format!("Everything"),
            Self::Track(t)  => match tracks.get(*t) {
                Some(track) => format!("T{t}: {}", &track.name.read().unwrap()),
                None        => format!("T??"),
            },
            Self::Scene(s)  => match scenes.get(*s) {
                Some(scene) => format!("S{s}: {}", &scene.name.read().unwrap()),
                None        => format!("S??"),
            },
            Self::Clip(t, s) => match (tracks.get(*t), scenes.get(*s)) {
                (Some(_), Some(scene)) => match scene.clip(*t) {
                    Some(clip) => format!("T{t} S{s} C{}", &clip.read().unwrap().name),
                    None       => format!("T{t} S{s}: Empty")
                },
                _ => format!("T{t} S{s}: Empty"),
            }
        })
    }
    pub fn is_mix   (&self) -> bool {
        match self { Self::Mix        => true, _ => false }
    }
    pub fn is_track (&self) -> bool {
        match self { Self::Track(_)   => true, _ => false }
    }
    pub fn is_scene (&self) -> bool {
        match self { Self::Scene(_)   => true, _ => false }
    }
    pub fn is_clip  (&self) -> bool {
        match self { Self::Clip(_, _) => true, _ => false }
    }
    pub fn track (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(t, _) => Some(*t),
            Track(t)   => Some(*t),
            _ => None
        }
    }
    pub fn scene (&self) -> Option<usize> {
        use ArrangerSelection::*;
        match self {
            Clip(_, s) => Some(*s),
            Scene(s)   => Some(*s),
            _ => None 
        }
    }
}
    //pub fn track_next (&mut self, last_track: usize) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Track(0),
            //Track(t)   => Track(last_track.min(*t + 1)),
            //Scene(s)   => Clip(0, *s),
            //Clip(t, s) => Clip(last_track.min(*t + 1), *s),
        //}
    //}
    //pub fn track_prev (&mut self) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Mix,
            //Scene(s)   => Scene(*s),
            //Track(t)   => if *t == 0 { Mix } else { Track(*t - 1) },
            //Clip(t, s) => if *t == 0 { Scene(*s) } else { Clip(t.saturating_sub(1), *s) }
        //}
    //}
    //pub fn scene_next (&mut self, last_scene: usize) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Scene(0),
            //Track(t)   => Clip(*t, 0),
            //Scene(s)   => Scene(last_scene.min(*s + 1)),
            //Clip(t, s) => Clip(*t, last_scene.min(*s + 1)),
        //}
    //}
    //pub fn scene_prev (&mut self) {
        //use ArrangerSelection::*;
        //*self = match self {
            //Mix        => Mix,
            //Track(t)   => Track(*t),
            //Scene(s)   => if *s == 0 { Mix } else { Scene(*s - 1) },
            //Clip(t, s) => if *s == 0 { Track(*t) } else { Clip(*t, s.saturating_sub(1)) }
        //}
    //}

impl StatusBar for ArrangerStatusBar {

    type State = (AppViewFocus<ArrangerViewFocus>, ArrangerSelection, bool);

    fn hotkey_fg () -> Color where Self: Sized {
        TuiTheme::hotkey_fg()
    }
    fn update (&mut self, (focused, selected, entered): &Self::State) {
        use AppViewFocus::*;
        if let Content(focused) = focused {
            *self = match focused {
                ArrangerViewFocus::Transport  => ArrangerStatusBar::Transport,
                ArrangerViewFocus::Arranger   => match selected {
                    ArrangerSelection::Mix        => ArrangerStatusBar::ArrangerMix,
                    ArrangerSelection::Track(_)   => ArrangerStatusBar::ArrangerTrack,
                    ArrangerSelection::Scene(_)   => ArrangerStatusBar::ArrangerScene,
                    ArrangerSelection::Clip(_, _) => ArrangerStatusBar::ArrangerClip,
                },
                ArrangerViewFocus::PhrasePool   => ArrangerStatusBar::PhrasePool,
                ArrangerViewFocus::PhraseEditor => match entered {
                    true  => ArrangerStatusBar::PhraseEdit,
                    false => ArrangerStatusBar::PhraseView,
                },
            }
        }
    }
}

impl Content for ArrangerStatusBar {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let label = match self {
            Self::Transport     => "TRANSPORT",
            Self::ArrangerMix   => "PROJECT",
            Self::ArrangerTrack => "TRACK",
            Self::ArrangerScene => "SCENE",
            Self::ArrangerClip  => "CLIP",
            Self::PhrasePool    => "SEQ LIST",
            Self::PhraseView    => "VIEW SEQ",
            Self::PhraseEdit    => "EDIT SEQ",
        };
        let status_bar_bg = TuiTheme::status_bar_bg();
        let mode_bg = TuiTheme::mode_bg();
        let mode_fg = TuiTheme::mode_fg();
        let mode    = TuiStyle::bold(format!(" {label} "), true).bg(mode_bg).fg(mode_fg);
        let commands = match self {
            Self::ArrangerMix => Self::command(&[
                ["", "c",     "olor"],
                ["", "<>",    "resize"],
                ["", "+-",    "zoom"],
                ["", "n",     "ame/number"],
                ["", "Enter", " stop all"],
            ]),
            Self::ArrangerClip => Self::command(&[
                ["",   "g",    "et"],
                ["",   "s",    "et"],
                ["",   "a",    "dd"],
                ["",   "i",    "ns"],
                ["",   "d",    "up"],
                ["",   "e",    "dit"],
                ["",   "c",    "olor"],
                ["re", "n",    "ame"],
                ["",   ",.",   "select"],
                ["", "Enter",  " launch"],
            ]),
            Self::ArrangerTrack => Self::command(&[
                ["re", "n",     "ame"],
                ["",   ",.",    "resize"],
                ["",   "<>",    "move"],
                ["",   "i",     "nput"],
                ["",   "o",     "utput"],
                ["",   "m",     "ute"],
                ["",   "s",     "olo"],
                ["",   "Del",   "ete"],
                ["",   "Enter", " stop"],
            ]),
            Self::ArrangerScene => Self::command(&[
                ["re", "n",     "ame"],
                ["",   "Del",   "ete"],
                ["",   "Enter", " launch"],
            ]),
            Self::PhrasePool => Self::command(&[
                ["",     "a",   "ppend"],
                ["",     "i",   "nsert"],
                ["",     "d",   "uplicate"],
                ["",     "Del", "ete"],
                ["",     "c",   "olor"],
                ["re",   "n",   "ame"],
                ["leng", "t",   "h"],
                ["",     ",.",  "move"],
                ["",     "+-",  "resize view"],
            ]),
            Self::PhraseView => Self::command(&[
                ["", "enter",            " edit"],
                ["", "arrows/pgup/pgdn", " scroll"],
                ["", "+=",               "zoom"],
            ]),
            Self::PhraseEdit => Self::command(&[
                ["", "esc", " exit"],
                ["", "a",   "ppend"],
                ["", "s",   "et"],
                ["", "][",  "length"],
                ["", "+-",  "zoom"],
            ]),
            _ => Self::command(&[])
        };
        //let commands = commands.iter().reduce(String::new(), |s, (a, b, c)| format!("{s} {a}{b}{c}"));
        row!(mode, commands).fill_x().bg(status_bar_bg)
    }
}

//pub fn arranger_menu_bar () -> MenuBar {
    //use ArrangerCommand as Cmd;
    //use ArrangerCommand       as Edit;
    //use ArrangerSelection   as Focus;
    //use ArrangerTrackCommand  as Track;
    //use ArrangerClipCommand   as Clip;
    //use ArrangerSceneCommand  as Scene;
    //use TransportCommand         as Transport;
    //MenuBar::new()
        //.add({
            //use ArrangerCommand::*;
            //Menu::new("File")
                //.cmd("n", "New project",       ArrangerViewCommand::Arranger(New))
                //.cmd("l", "Load project",      ArrangerViewCommand::Arranger(Load))
                //.cmd("s", "Save project",      ArrangerViewCommand::Arranger(Save))
        //})
        //.add({
            //Menu::new("Transport")
                //.cmd("p", "Play",              TransportCommand::Transport(Play(None)))
                //.cmd("P", "Play from start",   TransportCommand::Transport(Play(Some(0))))
                //.cmd("s", "Pause",             TransportCommand::Transport(Stop(None)))
                //.cmd("S", "Stop and rewind",   TransportCommand::Transport(Stop(Some(0))))
        //})
        //.add({
            //use ArrangerCommand::*;
            //Menu::new("Track")
                //.cmd("a", "Append new",        ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("i", "Insert new",        ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("n", "Rename",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("d", "Delete",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd(">", "Move up",           ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("<", "Move down",         ArrangerViewCommand::Arranger(AddTrack))
        //})
        //.add({
            //use ArrangerCommand::*;
            //Menu::new("Scene")
                //.cmd("a", "Append new",        ArrangerViewCommand::Arranger(AddScene))
                //.cmd("i", "Insert new",        ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("n", "Rename",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("d", "Delete",            ArrangerViewCommand::Arranger(AddTrack))
                //.cmd(">", "Move up",           ArrangerViewCommand::Arranger(AddTrack))
                //.cmd("<", "Move down",         ArrangerViewCommand::Arranger(AddTrack))
        //})
        //.add({
            //use PhraseRenameCommand as Rename;
            //use PhraseLengthCommand as Length;
            //Menu::new("Phrase")
                //.cmd("a", "Append new",        PhrasePoolCommand::Phrases(Append))
                //.cmd("i", "Insert new",        PhrasePoolCommand::Phrases(Insert))
                //.cmd("n", "Rename",            PhrasePoolCommand::Phrases(Rename(Rename::Begin)))
                //.cmd("t", "Set length",        PhrasePoolCommand::Phrases(Length(Length::Begin)))
                //.cmd("d", "Delete",            PhrasePoolCommand::Phrases(Delete))
                //.cmd("l", "Load from MIDI...", PhrasePoolCommand::Phrases(Import))
                //.cmd("s", "Save to MIDI...",   PhrasePoolCommand::Phrases(Export))
                //.cmd(">", "Move up",           PhrasePoolCommand::Phrases(MoveUp))
                //.cmd("<", "Move down",         PhrasePoolCommand::Phrases(MoveDown))
        //})
//}

fn track_widths (tracks: &[ArrangerTrack]) -> Vec<(usize, usize)> {
    let mut widths = vec![];
    let mut total = 0;
    for track in tracks.iter() {
        let width = track.width;
        widths.push((width, total));
        total += width;
    }
    widths.push((0, total));
    widths
}

pub fn arranger_content_vertical (
    view: &ArrangerView<Tui>,
    factor: usize
) -> impl Widget<Engine = Tui> + use<'_> {
    let timebase  = view.timebase();
    let current   = view.current();
    let tracks    = view.tracks();
    let scenes    = view.scenes();
    let cols      = track_widths(tracks);
    let rows      = ArrangerScene::ppqs(scenes, factor);
    let bg        = view.color;
    let clip_bg   = TuiTheme::border_bg();
    let sep_fg    = TuiTheme::separator_fg(false);
    let header_h  = 3u16;//5u16;
    let scenes_w  = 3 + ArrangerScene::longest_name(scenes) as u16; // x of 1st track
    let arrangement = Layers::new(move |add|{
        let rows: &[(usize, usize)] = rows.as_ref();
        let cols: &[(usize, usize)] = cols.as_ref();
        let any_size = |_|Ok(Some([0,0]));
        // column separators
        add(&CustomWidget::new(any_size, move|to: &mut TuiOutput|{
            let style = Some(Style::default().fg(sep_fg));
            Ok(for x in cols.iter().map(|col|col.1) {
                let x = scenes_w + to.area().x() + x as u16;
                for y in to.area().y()..to.area().y2() { to.blit(&"▎", x, y, style); }
            })
        }))?;
        // row separators
        add(&CustomWidget::new(any_size, move|to: &mut TuiOutput|{
            Ok(for y in rows.iter().map(|row|row.1) {
                let y = to.area().y() + (y / PPQ) as u16 + 1;
                if y >= to.buffer.area.height { break }
                for x in to.area().x()..to.area().x2().saturating_sub(2) {
                    if x < to.buffer.area.x && y < to.buffer.area.y {
                        let cell = to.buffer.get_mut(x, y);
                        cell.modifier = Modifier::UNDERLINED;
                        cell.underline_color = sep_fg;
                    }
                }
            })
        }))?;
        // track titles
        let header = row!((track, w) in tracks.iter().zip(cols.iter().map(|col|col.0))=>{
            // name and width of track
            let name   = track.name.read().unwrap();
            let max_w  = w.saturating_sub(1).min(name.len()).max(2);
            let name   = format!("▎{}", &name[0..max_w]);
            let name   = TuiStyle::bold(name, true);
            // beats elapsed
            let elapsed = if let Some((_, Some(phrase))) = track.phrase().as_ref() {
                let length  = phrase.read().unwrap().length;
                let elapsed = track.pulses_since_start().unwrap();
                let elapsed = timebase.format_beats_1_short(
                    (elapsed as usize % length) as f64
                );
                format!("▎+{elapsed:>}")
            } else {
                String::from("▎")
            };
            // beats until switchover
            let until_next = track.next_phrase().as_ref().map(|(t, _)|{
                let target  = t.pulse.get();
                let current = current.pulse.get();
                if target > current {
                    let remaining = target - current;
                    format!("▎-{:>}", timebase.format_beats_0_short(remaining))
                } else {
                    String::new()
                }
            }).unwrap_or(String::from("▎"));
            // name of active MIDI input
            let input = format!("▎>{}", track.midi_ins().get(0)
                .map(|port|port.short_name())
                .transpose()?
                .unwrap_or("(none)".into()));
            // name of active MIDI output
            let output = format!("▎<{}", track.midi_outs().get(0)
                .map(|port|port.short_name())
                .transpose()?
                .unwrap_or("(none)".into()));
            col!(name, /*input, output,*/ until_next, elapsed)
                .min_xy(w as u16, header_h)
                .bg(track.color.rgb)
                .push_x(scenes_w)
        });
        // tracks and scenes
        let content = col!(
            // scenes:
            (scene, pulses) in scenes.iter().zip(rows.iter().map(|row|row.0)) => {
                let height = 1.max((pulses / PPQ) as u16);
                let playing = scene.is_playing(tracks);
                Stack::right(move |add| {
                    // scene title:
                    add(&row!(
                        if playing { "▶ " } else { "  " },
                        TuiStyle::bold(scene.name.read().unwrap().as_str(), true),
                    ).fixed_xy(scenes_w, height).bg(scene.color.rgb))?;
                    // clip per track:
                    Ok(for (track, w) in cols.iter().map(|col|col.0).enumerate() {
                        add(&Layers::new(move |add|{
                            let mut bg = clip_bg;
                            match (tracks.get(track), scene.clips.get(track)) {
                                (Some(track), Some(Some(phrase))) => {
                                    let name = &(phrase as &Arc<RwLock<Phrase>>).read().unwrap().name;
                                    let name = format!("{}", name);
                                    let max_w = name.len().min((w as usize).saturating_sub(2));
                                    let color = phrase.read().unwrap().color;
                                    add(&name.as_str()[0..max_w].push_x(1).fixed_x(w as u16))?;
                                    bg = color.dark.rgb;
                                    if let Some((_, Some(ref playing))) = track.phrase() {
                                        if *playing.read().unwrap() == *phrase.read().unwrap() {
                                            bg = color.light.rgb
                                        }
                                    };
                                },
                                _ => {}
                            };
                            add(&Background(bg))
                        }).fixed_xy(w as u16, height))?;
                    })
                }).fixed_y(height)
            }
        ).fixed_y((view.size.h() as u16).saturating_sub(header_h));
        // full grid with header and footer
        add(&col!(header, content))?;
        // cursor
        add(&CustomWidget::new(any_size, move|to: &mut TuiOutput|{
            let area     = to.area();
            let focused  = view.focused;
            let selected = view.selected;
            let get_track_area = |t: usize| [
                scenes_w + area.x() + cols[t].1 as u16, area.y(),
                cols[t].0 as u16, area.h(),
            ];
            let get_scene_area = |s: usize| [
                area.x(), header_h + area.y() + (rows[s].1 / PPQ) as u16,
                area.w(), (rows[s].0 / PPQ) as u16
            ];
            let get_clip_area = |t: usize, s: usize| [
                scenes_w + area.x() + cols[t].1 as u16,
                header_h + area.y() + (rows[s].1/PPQ) as u16,
                cols[t].0 as u16,
                (rows[s].0 / PPQ) as u16
            ];
            let mut track_area: Option<[u16;4]> = None;
            let mut scene_area: Option<[u16;4]> = None;
            let mut clip_area:  Option<[u16;4]> = None;
            let area = match selected {
                ArrangerSelection::Mix => area,
                ArrangerSelection::Track(t) => {
                    track_area = Some(get_track_area(t));
                    area
                },
                ArrangerSelection::Scene(s) => {
                    scene_area = Some(get_scene_area(s));
                    area
                },
                ArrangerSelection::Clip(t, s) => {
                    track_area = Some(get_track_area(t));
                    scene_area = Some(get_scene_area(s));
                    clip_area  = Some(get_clip_area(t, s));
                    area
                },
            };
            let bg = TuiTheme::border_bg();
            if let Some([x, y, width, height]) = track_area {
                to.fill_fg([x,         y, 1, height], bg);
                to.fill_fg([x + width, y, 1, height], bg);
            }
            if let Some([_, y, _, height]) = scene_area {
                to.fill_ul([area.x(), y - 1,          area.w(), 1], bg);
                to.fill_ul([area.x(), y + height - 1, area.w(), 1], bg);
            }
            Ok(if focused {
                to.render_in(if let Some(clip_area) = clip_area { clip_area }
                else if let Some(track_area) = track_area { track_area.clip_h(header_h) }
                else if let Some(scene_area) = scene_area { scene_area.clip_w(scenes_w) }
                else { area.clip_w(scenes_w).clip_h(header_h) }, &CORNERS)?
            })
        }))
    }).bg(bg.rgb);
    let color = TuiTheme::title_fg(view.focused);
    let size  = format!("{}x{}", view.size.w(), view.size.h());
    let lower_right = TuiStyle::fg(size, color).pull_x(1).align_se().fill_xy();
    lay!(arrangement, lower_right)
}

pub fn arranger_content_horizontal (
    view: &ArrangerView<Tui>,
) -> impl Widget<Engine = Tui> + use<'_> {
    let focused = view.focused;
    let _tracks = view.tracks();
    lay!(
        focused.then_some(Background(TuiTheme::border_bg())),
        row!(
            // name
            CustomWidget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                todo!()
                //let Self(tracks, selected) = self;
                //let yellow = Some(Style::default().yellow().bold().not_dim());
                //let white  = Some(Style::default().white().bold().not_dim());
                //let area = to.area();
                //let area = [area.x(), area.y(), 3 + 5.max(track_name_max_len(tracks)) as u16, area.h()];
                //let offset = 0; // track scroll offset
                //for y in 0..area.h() {
                    //if y == 0 {
                        //to.blit(&"Mixer", area.x() + 1, area.y() + y, Some(DIM))?;
                    //} else if y % 2 == 0 {
                        //let index = (y as usize - 2) / 2 + offset;
                        //if let Some(track) = tracks.get(index) {
                            //let selected = selected.track() == Some(index);
                            //let style = if selected { yellow } else { white };
                            //to.blit(&format!(" {index:>02} "), area.x(), area.y() + y, style)?;
                            //to.blit(&*track.name.read().unwrap(), area.x() + 4, area.y() + y, style)?;
                        //}
                    //}
                //}
                //Ok(Some(area))
            }),
            // monitor
            CustomWidget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                todo!()
                //let Self(tracks) = self;
                //let mut area = to.area();
                //let on  = Some(Style::default().not_dim().green().bold());
                //let off = Some(DIM);
                //area.x += 1;
                //for y in 0..area.h() {
                    //if y == 0 {
                        ////" MON ".blit(to.buffer, area.x, area.y + y, style2)?;
                    //} else if y % 2 == 0 {
                        //let index = (y as usize - 2) / 2;
                        //if let Some(track) = tracks.get(index) {
                            //let style = if track.monitoring { on } else { off };
                            //to.blit(&" MON ", area.x(), area.y() + y, style)?;
                        //} else {
                            //area.height = y;
                            //break
                        //}
                    //}
                //}
                //area.width = 4;
                //Ok(Some(area))
            }),
            // record
            CustomWidget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                todo!()
                //let Self(tracks) = self;
                //let mut area = to.area();
                //let on  = Some(Style::default().not_dim().red().bold());
                //let off = Some(Style::default().dim());
                //area.x += 1;
                //for y in 0..area.h() {
                    //if y == 0 {
                        ////" REC ".blit(to.buffer, area.x, area.y + y, style2)?;
                    //} else if y % 2 == 0 {
                        //let index = (y as usize - 2) / 2;
                        //if let Some(track) = tracks.get(index) {
                            //let style = if track.recording { on } else { off };
                            //to.blit(&" REC ", area.x(), area.y() + y, style)?;
                        //} else {
                            //area.height = y;
                            //break
                        //}
                    //}
                //}
                //area.width = 4;
                //Ok(Some(area))
            }),
            // overdub
            CustomWidget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                todo!()
                //let Self(tracks) = self;
                //let mut area = to.area();
                //let on  = Some(Style::default().not_dim().yellow().bold());
                //let off = Some(Style::default().dim());
                //area.x = area.x + 1;
                //for y in 0..area.h() {
                    //if y == 0 {
                        ////" OVR ".blit(to.buffer, area.x, area.y + y, style2)?;
                    //} else if y % 2 == 0 {
                        //let index = (y as usize - 2) / 2;
                        //if let Some(track) = tracks.get(index) {
                            //to.blit(&" OVR ", area.x(), area.y() + y, if track.overdub {
                                //on
                            //} else {
                                //off
                            //})?;
                        //} else {
                            //area.height = y;
                            //break
                        //}
                    //}
                //}
                //area.width = 4;
                //Ok(Some(area))
            }),
            // erase
            CustomWidget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                todo!()
                //let Self(tracks) = self;
                //let mut area = to.area();
                //let off = Some(Style::default().dim());
                //area.x = area.x + 1;
                //for y in 0..area.h() {
                    //if y == 0 {
                        ////" DEL ".blit(to.buffer, area.x, area.y + y, style2)?;
                    //} else if y % 2 == 0 {
                        //let index = (y as usize - 2) / 2;
                        //if let Some(_) = tracks.get(index) {
                            //to.blit(&" DEL ", area.x(), area.y() + y, off)?;
                        //} else {
                            //area.height = y;
                            //break
                        //}
                    //}
                //}
                //area.width = 4;
                //Ok(Some(area))
            }),
            // gain
            CustomWidget::new(|_|{todo!()}, |_: &mut TuiOutput|{
                todo!()
                //let Self(tracks) = self;
                //let mut area = to.area();
                //let off = Some(Style::default().dim());
                //area.x = area.x() + 1;
                //for y in 0..area.h() {
                    //if y == 0 {
                        ////" GAIN ".blit(to.buffer, area.x, area.y + y, style2)?;
                    //} else if y % 2 == 0 {
                        //let index = (y as usize - 2) / 2;
                        //if let Some(_) = tracks.get(index) {
                            //to.blit(&" +0.0 ", area.x(), area.y() + y, off)?;
                        //} else {
                            //area.height = y;
                            //break
                        //}
                    //}
                //}
                //area.width = 7;
                //Ok(Some(area))
            }),
            // scenes
            CustomWidget::new(|_|{todo!()}, |to: &mut TuiOutput|{
                let [x, y, _, height] = to.area();
                let mut x2 = 0;
                Ok(for (scene_index, scene) in view.scenes().iter().enumerate() {
                    let active_scene = view.selected.scene() == Some(scene_index);
                    let sep = Some(if active_scene {
                        Style::default().yellow().not_dim()
                    } else {
                        Style::default().dim()
                    });
                    for y in y+1..y+height {
                        to.blit(&"│", x + x2, y, sep);
                    }
                    let name = scene.name.read().unwrap();
                    let mut x3 = name.len() as u16;
                    to.blit(&*name, x + x2, y, sep);
                    for (i, clip) in scene.clips.iter().enumerate() {
                        let active_track = view.selected.track() == Some(i);
                        if let Some(clip) = clip {
                            let y2 = y + 2 + i as u16 * 2;
                            let label = format!("{}", clip.read().unwrap().name);
                            to.blit(&label, x + x2, y2, Some(if active_track && active_scene {
                                Style::default().not_dim().yellow().bold()
                            } else {
                                Style::default().not_dim()
                            }));
                            x3 = x3.max(label.len() as u16)
                        }
                    }
                    x2 = x2 + x3 + 1;
                })
            }),
        )
    )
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

#[derive(Debug)]
pub struct ArrangerTrack {
    /// Name of track
    pub name:   Arc<RwLock<String>>,
    /// Preferred width of track column
    pub width:  usize,
    /// Identifying color of track
    pub color:  ItemColor,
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

impl HasMidiBuffer for ArrangerTrack {
     fn midi_buffer (&self) -> &Vec<Vec<Vec<u8>>> {
         todo!()
     }
     fn midi_buffer_mut (&self) -> &mut Vec<Vec<Vec<u8>>> {
         todo!()
     }
     fn reset (&self) -> bool {
         todo!()
     }
     fn reset_mut (&mut self) -> &mut bool {
         todo!()
     }
}

impl HasPhrase for ArrangerTrack {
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
     fn midi_ins(&self) -> &Vec<Port<jack::MidiIn>> {
         todo!()
     }
     fn midi_ins_mut(&self) -> &mut Vec<Port<jack::MidiIn>> {
         todo!()
     }
     fn recording(&self) -> bool {
         todo!()
     }
     fn recording_mut(&mut self) -> &mut bool {
         todo!()
     }
     fn monitoring(&self) -> bool {
         todo!()
     }
     fn monitoring_mut(&mut self) -> &mut bool {
         todo!()
     }
     fn overdub(&self) -> bool {
         todo!()
     }
     fn overdub_mut(&mut self) -> &mut bool {
         todo!()
     }
     fn notes_in(&self) -> &Arc<RwLock<[bool; 128]>> {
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
     fn current(&self) -> &Instant {
         todo!()
     }
     fn transport(&self) -> &Transport {
         todo!()
     }
     fn playing(&self) -> &RwLock<Option<TransportState>> {
         todo!()
     }
     fn started(&self) -> &RwLock<Option<(usize, usize)>> {
         todo!()
     }
}

impl PlayerApi for ArrangerTrack {}
