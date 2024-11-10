use crate::*;

#[derive(Clone)]
pub enum ArrangerViewCommand {
    Focus(FocusCommand),
    Transport(TransportCommand),
    Arrangement(ArrangementEditorCommand),
    EditPhrase(Option<Arc<RwLock<Phrase>>>),
    Phrases(PhrasePoolCommand),
    Editor(PhraseEditorCommand),
}

/// Handle top-level events in standalone arranger.
impl Handle<Tui> for ArrangerView<Tui> {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        if let Some(entered) = self.entered() {
            use ArrangerViewFocus::*;
            if let Some(true) = match entered {
                Transport    => self.sequencer.transport.map(|t|t.handle(i)).transpose()?.flatten(),
                Arrangement  => self.arrangement.handle(i)?,
                PhrasePool   => self.sequencer.phrases.handle(i)?,
                PhraseEditor => self.sequencer.editor.handle(i)?,
            } {
                return Ok(Some(true))
            }
        }
        ArrangerViewCommand::execute_with_state(self, i)
    }
}

impl InputToCommand<Tui, ArrangerView<Tui>> for ArrangerViewCommand {
    fn input_to_command (state: &ArrangerView<Tui>, input: &TuiInput) -> Option<Self> {
        use FocusCommand::*;
        use ArrangerViewCommand::*;
        match input.event() {
            key!(KeyCode::Tab)           => Some(Focus(Next)),
            key!(Shift-KeyCode::Tab)     => Some(Focus(Prev)),
            key!(KeyCode::BackTab)       => Some(Focus(Prev)),
            key!(Shift-KeyCode::BackTab) => Some(Focus(Prev)),
            key!(KeyCode::Up)            => Some(Focus(Up)),
            key!(KeyCode::Down)          => Some(Focus(Down)),
            key!(KeyCode::Left)          => Some(Focus(Left)),
            key!(KeyCode::Right)         => Some(Focus(Right)),
            key!(KeyCode::Enter)         => Some(Focus(Enter)),
            key!(KeyCode::Esc)           => Some(Focus(Exit)),
            //key!(KeyCode::Char(' '))     => Some(Transport(TransportCommand::PlayToggle)),
            _ => match state.focused() {
                ArrangerViewFocus::Transport => state.transport.as_ref()
                    .map(|t|TransportCommand::input_to_command(&*t.read().unwrap(), input)
                        .map(Transport))
                    .flatten(),
                ArrangerViewFocus::PhrasePool => {
                    let phrases = state.phrases.read().unwrap();
                    match input.event() {
                        key!(KeyCode::Char('e')) => Some(EditPhrase(Some(phrases.phrase().clone()))),
                        _ => PhrasePoolCommand::input_to_command(&*phrases, input)
                            .map(Phrases)
                    }
                },
                ArrangerViewFocus::PhraseEditor =>
                    PhraseEditorCommand::input_to_command(&state.editor, input)
                        .map(Editor),
                ArrangerViewFocus::Arrangement => match input.event() {
                    key!(KeyCode::Char('e')) => Some(EditPhrase(state.arrangement.phrase())),
                    _ => ArrangementCommand::input_to_command(&state.arrangement, &input)
                        .map(Arrangement)
                }
            }
        }
    }
}

//impl ArrangerView<Tui> {
    ///// Helper for event passthru to focused component
    //fn handle_focused (&mut self, from: &TuiInput) -> Perhaps<bool> {
        //match self.focused() {
            //ArrangerViewFocus::Transport    => self.transport.handle(from),
            //ArrangerViewFocus::PhrasePool   => self.handle_pool(from),
            //ArrangerViewFocus::PhraseEditor => self.editor.handle(from),
            //ArrangerViewFocus::Arrangement  => self.handle_arrangement(from)
                //.and_then(|result|{self.show_phrase();Ok(result)}),
        //}
    //}
    ///// Helper for phrase event passthru when phrase pool is focused
    //fn handle_pool (&mut self, from: &TuiInput) -> Perhaps<bool> {
        //match from.event() {
            //key!(KeyCode::Char('<')) => {
                //self.phrases_split = self.phrases_split.saturating_sub(1).max(12);
            //},
            //key!(KeyCode::Char('>')) => {
                //self.phrases_split = self.phrases_split + 1;
            //},
            //_ => return self.phrases.handle(from)
        //}
        //Ok(Some(true))
    //}
    ///// Helper for phrase event passthru when arrangement is focused
    //fn handle_arrangement (&mut self, from: &TuiInput) -> Perhaps<bool> {
        //let mut handle_phrase = ||{
            //let result = self.phrases.handle(from);
            //self.arrangement.phrase_put();
            //result
        //};
        //match from.event() {
            //key!(KeyCode::Char('a')) => return handle_phrase(),
            //key!(KeyCode::Char('i')) => return handle_phrase(),
            //key!(KeyCode::Char('d')) => return handle_phrase(),
            //key!(KeyCode::Char('<')) => if self.arrangement.selected == ArrangementFocus::Mix {
                //self.arrangement_split = self.arrangement_split.saturating_sub(1).max(12);
            //} else {
                //return self.arrangement.handle(from)
            //},
            //key!(KeyCode::Char('>')) => if self.arrangement.selected == ArrangementFocus::Mix {
                //self.arrangement_split = self.arrangement_split + 1;
            //} else {
                //return self.arrangement.handle(from)
            //},
            //_ => return self.arrangement.handle(from)
        //}
        //self.show_phrase();
        //Ok(Some(true))
    //}
//}

impl<E: Engine> Command<ArrangerView<E>> for ArrangerViewCommand {
    fn execute (self, state: &mut ArrangerView<E>) -> Perhaps<Self> {
        let undo = match self {
            Self::Focus(cmd) => {
                delegate(cmd, Self::Focus,       state)
            },
            Self::Phrases(cmd) => {
                delegate(cmd, Self::Phrases,     &mut*state.sequencer.phrases.write().unwrap())
            },
            Self::Editor(cmd) => {
                delegate(cmd, Self::Editor,      &mut state.sequencer.editor)
            },
            Self::Arrangement(cmd) => {
                delegate(cmd, Self::Arrangement, &mut state.arrangement)
            },
            Self::Transport(cmd) => if let Some(ref transport) = state.sequencer.transport {
                delegate(cmd, Self::Transport,   &mut*transport.write().unwrap())
            } else {
                Ok(None)
            },
            Self::EditPhrase(phrase) => {
                state.sequencer.editor.phrase = phrase.clone();
                state.focus(ArrangerViewFocus::PhraseEditor);
                state.focus_enter();
                Ok(None)
            }
        }?;
        state.sequencer.show_phrase();
        state.sequencer.update_status();
        return Ok(undo);
    }
}
