use crate::*;

impl Handle<Tui> for SequencerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerCommand::execute_with_state(self, i)
    }
}

pub trait SequencerControl: TransportControl {}

impl SequencerControl for SequencerTui {}

#[derive(Clone, Debug)]
pub enum SequencerCommand {
    Focus(FocusCommand),
    Undo,
    Redo,
    Clear,
    Clock(ClockCommand),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
}

impl Command<SequencerTui> for SequencerCommand {
    fn execute (self, state: &mut SequencerTui) -> Perhaps<Self> {
        use SequencerCommand::*;
        Ok(match self {
            Focus(cmd)   => cmd.execute(state)?.map(Focus),
            Phrases(cmd) => cmd.execute(state)?.map(Phrases),
            Editor(cmd)  => cmd.execute(state)?.map(Editor),
            Clock(cmd)   => cmd.execute(state)?.map(Clock),
            Undo  => { todo!() },
            Redo  => { todo!() },
            Clear => { todo!() },
        })
    }
}

impl InputToCommand<Tui, SequencerTui> for SequencerCommand {
    fn input_to_command (state: &SequencerTui, input: &TuiInput) -> Option<Self> {
        to_sequencer_command(state, input)
            .or_else(||to_focus_command(input).map(SequencerCommand::Focus))
    }
}

pub fn to_sequencer_command (state: &SequencerTui, input: &TuiInput) -> Option<SequencerCommand> {
    use SequencerCommand::*;
    use PhraseCommand::Show;
    use ClockCommand::{Play, Pause};
    use KeyCode::Char;
    if !state.entered() {
        return None
    }
    Some(match input.event() {
        // Edit phrase
        //key!(Char('e')) => Editor(Show(state.phrase_to_edit().clone())),
        key!(Char(' ')) => Clock(if state.is_stopped() { Play(None) } else { Pause(None) }),
        key!(Shift-Char(' ')) => Clock(if state.is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }),
        _ => match state.focused() {
            SequencerFocus::Transport(_) => match TransportCommand::input_to_command(state, input)? {
                TransportCommand::Clock(command) => Clock(command),
                _ => return None,
            },
            SequencerFocus::PhrasePlay => match input.event() {
                key!(Char('e')) => Editor(Show(
                    state.player.play_phrase().as_ref().map(|x|x.1.as_ref()).flatten().map(|x|x.clone())
                )),
                _ => return None,
            },
            SequencerFocus::PhraseNext => match input.event() {
                key!(Char('e')) => Editor(Show(
                    state.player.next_phrase().as_ref().map(|x|x.1.as_ref()).flatten().map(|x|x.clone())
                )),
                _ => return None,
            },
            SequencerFocus::PhraseList => match input.event() {
                key!(Char('e')) => Editor(Show(
                    Some(state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone())
                )),
                _ => Phrases(
                    PhrasesCommand::input_to_command(state, input)?
                )
            },
            SequencerFocus::PhraseEditor => Editor(
                PhraseCommand::input_to_command(state, input)?
            ),
        }
    })
}
