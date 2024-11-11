use crate::*;

#[derive(Clone)]
pub enum ArrangerViewCommand {
    Focus(FocusCommand),
    Arrangement(ArrangementEditorCommand),
    Transport(TransportViewCommand),
    Phrases(PhrasePoolViewCommand),
    Editor(PhraseEditorCommand),
    EditPhrase(Option<Arc<RwLock<Phrase>>>),
}

/// Handle top-level events in standalone arranger.
impl Handle<Tui> for ArrangerView<Tui> {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        ArrangerViewCommand::execute_with_state(self, i)
    }
}

impl InputToCommand<Tui, ArrangerView<Tui>> for ArrangerViewCommand {
    fn input_to_command (view: &ArrangerView<Tui>, input: &TuiInput) -> Option<Self> {
        use FocusCommand::*;
        use ArrangerViewCommand::*;
        Some(match input.event() {
            key!(KeyCode::Tab)           => Focus(Next),
            key!(Shift-KeyCode::Tab)     => Focus(Prev),
            key!(KeyCode::BackTab)       => Focus(Prev),
            key!(Shift-KeyCode::BackTab) => Focus(Prev),
            key!(KeyCode::Up)            => Focus(Up),
            key!(KeyCode::Down)          => Focus(Down),
            key!(KeyCode::Left)          => Focus(Left),
            key!(KeyCode::Right)         => Focus(Right),
            key!(KeyCode::Enter)         => Focus(Enter),
            key!(KeyCode::Esc)           => Focus(Exit),
            key!(KeyCode::Char(' '))     => {
                Transport(TransportViewCommand::Transport(TransportCommand::Play(None)))
            },
            _ => match view.focused() {
                ArrangerViewFocus::Transport => Transport(
                    TransportViewCommand::input_to_command(&view.sequencer.transport, input)?
                ),
                ArrangerViewFocus::PhraseEditor => Editor(
                    PhraseEditorCommand::input_to_command(&view.sequencer.editor, input)?
                ),
                ArrangerViewFocus::PhrasePool => match input.event() {
                    key!(KeyCode::Char('e')) => EditPhrase(
                        Some(view.sequencer.phrases.phrase().clone())
                    ),
                    _ => Phrases(
                        PhrasePoolViewCommand::input_to_command(&view.sequencer.phrases, input)?
                    )
                },
                ArrangerViewFocus::Arrangement => match input.event() {
                    key!(KeyCode::Char('e')) => EditPhrase(
                        view.arrangement.phrase()
                    ),
                    _ => Arrangement(
                        ArrangementEditorCommand::input_to_command(&view.arrangement, &input)?
                    )
                }
            }
        })
    }
}

impl<E: Engine> Command<ArrangerView<E>> for ArrangerViewCommand {
    fn execute (self, view: &mut ArrangerView<E>) -> Perhaps<Self> {
        let undo = match self {
            Self::Focus(cmd) =>
                delegate(cmd, Self::Focus,       view),
            Self::Phrases(cmd) =>
                delegate(cmd, Self::Phrases,     &mut view.sequencer.phrases),
            Self::Editor(cmd) =>
                delegate(cmd, Self::Editor,      &mut view.sequencer.editor),
            Self::Transport(cmd) =>
                delegate(cmd, Self::Transport,   &mut view.sequencer.transport),
            Self::Arrangement(cmd) =>
                delegate(cmd, Self::Arrangement, &mut view.arrangement),
            Self::EditPhrase(phrase) => {
                view.sequencer.editor.phrase = phrase.clone();
                view.focus(ArrangerViewFocus::PhraseEditor);
                view.focus_enter();
                Ok(None)
            }
        }?;
        view.show_phrase();
        view.update_status();
        return Ok(undo);
    }
}

#[derive(Clone)]
pub enum ArrangementEditorCommand {
    Edit(ArrangementCommand),
    Select(ArrangementEditorFocus),
    Zoom(usize),
}

/// Handle events for arrangement.
impl Handle<Tui> for ArrangementEditor<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        ArrangementEditorCommand::execute_with_state(self, from)
    }
}

impl InputToCommand<Tui, ArrangementEditor<Tui>> for ArrangementEditorCommand {
    fn input_to_command (state: &ArrangementEditor<Tui>, input: &TuiInput) -> Option<Self> {
        use ArrangementEditorCommand as Cmd;
        use ArrangementCommand       as Edit;
        use ArrangementEditorFocus   as Focus;
        use ArrangementTrackCommand  as Track;
        use ArrangementClipCommand   as Clip;
        use ArrangementSceneCommand  as Scene;
        Some(match input.event() {
            // FIXME: boundary conditions

            key!(KeyCode::Up) => match state.selected {
                ArrangementEditorFocus::Mix        => return None,
                ArrangementEditorFocus::Track(t)   => return None,
                ArrangementEditorFocus::Scene(s)   => Cmd::Select(Focus::Scene(s - 1)),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Select(Focus::Clip(t, s - 1)),
            },

            key!(KeyCode::Down)  => match state.selected {
                ArrangementEditorFocus::Mix        => Cmd::Select(Focus::Scene(0)),
                ArrangementEditorFocus::Track(t)   => Cmd::Select(Focus::Clip(t, 0)),
                ArrangementEditorFocus::Scene(s)   => Cmd::Select(Focus::Scene(s + 1)),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Select(Focus::Clip(t, s + 1)),
            },

            key!(KeyCode::Left)  => match state.selected {
                ArrangementEditorFocus::Mix        => return None,
                ArrangementEditorFocus::Track(t)   => Cmd::Select(Focus::Track(t - 1)),
                ArrangementEditorFocus::Scene(s)   => return None,
                ArrangementEditorFocus::Clip(t, s) => Cmd::Select(Focus::Clip(t - 1, s)),
            },

            key!(KeyCode::Right) => match state.selected {
                ArrangementEditorFocus::Mix        => return None,
                ArrangementEditorFocus::Track(t)   => Cmd::Select(Focus::Track(t + 1)),
                ArrangementEditorFocus::Scene(s)   => Cmd::Select(Focus::Clip(0, s)),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Select(Focus::Clip(t, s - 1)),
            },

            key!(KeyCode::Char('+')) => Cmd::Zoom(0),

            key!(KeyCode::Char('=')) => Cmd::Zoom(0),

            key!(KeyCode::Char('_')) => Cmd::Zoom(0),

            key!(KeyCode::Char('-')) => Cmd::Zoom(0),

            key!(KeyCode::Char('`')) => { todo!("toggle view mode") },

            key!(KeyCode::Char(',')) => match state.selected {
                ArrangementEditorFocus::Mix        => Cmd::Zoom(0),
                ArrangementEditorFocus::Track(t)   => Cmd::Edit(Edit::Track(Track::Swap(0, 0))),
                ArrangementEditorFocus::Scene(s)   => Cmd::Edit(Edit::Scene(Scene::Swap(0, 0))),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Edit(Edit::Clip(Clip::Set(t, s, None))),
            },

            key!(KeyCode::Char('.')) => match state.selected {
                ArrangementEditorFocus::Mix        => Cmd::Zoom(0),
                ArrangementEditorFocus::Track(t)   => Cmd::Edit(Edit::Track(Track::Swap(0, 0))),
                ArrangementEditorFocus::Scene(s)   => Cmd::Edit(Edit::Scene(Scene::Swap(0, 0))),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Edit(Edit::Clip(Clip::Set(t, s, None))),
            },

            key!(KeyCode::Char('<')) => match state.selected {
                ArrangementEditorFocus::Mix        => Cmd::Zoom(0),
                ArrangementEditorFocus::Track(t)   => Cmd::Edit(Edit::Track(Track::Swap(0, 0))),
                ArrangementEditorFocus::Scene(s)   => Cmd::Edit(Edit::Scene(Scene::Swap(0, 0))),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Edit(Edit::Clip(Clip::Set(t, s, None))),
            },

            key!(KeyCode::Char('>')) => match state.selected {
                ArrangementEditorFocus::Mix        => Cmd::Zoom(0),
                ArrangementEditorFocus::Track(t)   => Cmd::Edit(Edit::Track(Track::Swap(0, 0))),
                ArrangementEditorFocus::Scene(s)   => Cmd::Edit(Edit::Scene(Scene::Swap(0, 0))),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Edit(Edit::Clip(Clip::Set(t, s, None))),
            },

            key!(KeyCode::Enter) => match state.selected {
                ArrangementEditorFocus::Mix        => return None,
                ArrangementEditorFocus::Track(t)   => return None,
                ArrangementEditorFocus::Scene(s)   => Cmd::Edit(Edit::Scene(Scene::Play(s))),
                ArrangementEditorFocus::Clip(t, s) => return None,
            },

            key!(KeyCode::Delete) => match state.selected {
                ArrangementEditorFocus::Mix        => Cmd::Edit(Edit::Clear),
                ArrangementEditorFocus::Track(t)   => Cmd::Edit(Edit::Track(Track::Delete(t))),
                ArrangementEditorFocus::Scene(s)   => Cmd::Edit(Edit::Scene(Scene::Delete(s))),
                ArrangementEditorFocus::Clip(t, s) => Cmd::Edit(Edit::Clip(Clip::Set(t, s, None))),
            },

            key!(KeyCode::Char('c')) => Cmd::Edit(Edit::Clip(Clip::RandomColor)),

            key!(KeyCode::Char('s')) => match state.selected {
                ArrangementEditorFocus::Clip(t, s) => Cmd::Edit(Edit::Clip(Clip::Set(t, s, None))),
                _ => return None,
            },

            key!(KeyCode::Char('g')) => match state.selected {
                ArrangementEditorFocus::Clip(t, s) => Cmd::Edit(Edit::Clip(Clip::Get(t, s))),
                _ => return None,
            },

            key!(Ctrl-KeyCode::Char('a')) => Cmd::Edit(Edit::Scene(Scene::Add)),

            key!(Ctrl-KeyCode::Char('t')) => Cmd::Edit(Edit::Track(Track::Add)),

            key!(KeyCode::Char('l'))      => Cmd::Edit(Edit::Clip(Clip::SetLoop(false))),

            _ => return None
        })
    }
}

impl<E: Engine> Command<ArrangementEditor<E>> for ArrangementEditorCommand {
    fn execute (self, view: &mut ArrangementEditor<E>) -> Perhaps<Self> {
        match self {
            Self::Zoom(zoom) => {
                todo!();
            },
            Self::Select(selected) => {
                view.selected = selected;
            },
            Self::Edit(command) => {
                return Ok(command.execute(&mut view.model)?.map(Self::Edit))
            },
        }
        Ok(None)
    }
}
