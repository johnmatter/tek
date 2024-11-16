use crate::*;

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
                Content(ArrangerFocus::Transport) => {
                    use TransportCommand::{Clock, Playhead};
                    match TransportCommand::input_to_command(view, input)? {
                        Clock(command) => {
                            todo!()
                        },
                        Playhead(command) => {
                            todo!()
                        },
                    }
                },
                Content(ArrangerFocus::PhraseEditor) => Editor(
                    PhraseEditorCommand::input_to_command(&view.app.editor, input)?
                ),
                Content(ArrangerFocus::PhrasePool) => match input.event() {
                    key!(KeyCode::Char('e')) => EditPhrase(
                        Some(view.app.phrase().clone())
                    ),
                    _ => Phrases(
                        PhrasePoolViewCommand::input_to_command(view, input)?
                    )
                },
                Content(ArrangerFocus::Arranger) => {
                    use ArrangerSelection    as Select;
                    use ArrangerTrackCommand as Track;
                    use ArrangerClipCommand  as Clip;
                    use ArrangerSceneCommand as Scene;
                    match input.event() {
                        key!(KeyCode::Char('e')) => EditPhrase(view.phrase()),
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
                state.focus(ArrangerFocus::PhraseEditor);
                state.focus_enter();
                Ok(None)
            }
        }
    }
}
