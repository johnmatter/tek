use crate::{*, api::ClockCommand::{Play, Pause}};
use super::ctrl_phrase_editor::PhraseCommand::Show;
use KeyCode::{Char, Enter};
use SequencerCommand::*;
use super::app_transport::TransportCommand;

impl Handle<Tui> for SequencerTui {
    fn handle (&mut self, i: &TuiInput) -> Perhaps<bool> {
        SequencerCommand::execute_with_state(self, i)
    }
}

#[derive(Clone, Debug)]
pub enum SequencerCommand {
    Focus(FocusCommand),
    Clock(ClockCommand),
    Phrases(PhrasesCommand),
    Editor(PhraseCommand),
    Enqueue(Option<Arc<RwLock<Phrase>>>),
    Clear,
    Undo,
    Redo,
}

impl Command<SequencerTui> for SequencerCommand {
    fn execute (self, state: &mut SequencerTui) -> Perhaps<Self> {
        Ok(match self {
            Focus(cmd)   => cmd.execute(state)?.map(Focus),
            Phrases(cmd) => cmd.execute(&mut state.phrases)?.map(Phrases),
            Editor(cmd)  => cmd.execute(&mut state.editor)?.map(Editor),
            Clock(cmd)   => cmd.execute(state)?.map(Clock),
            Enqueue(phrase) => {
                state.player.enqueue_next(phrase.as_ref());
                None
            },
            Undo  => { todo!() },
            Redo  => { todo!() },
            Clear => { todo!() },
        })
    }
}

impl InputToCommand<Tui, SequencerTui> for SequencerCommand {
    fn input_to_command (state: &SequencerTui, input: &TuiInput) -> Option<Self> {
        if state.entered() {
            to_sequencer_command(state, input)
                .or_else(||to_focus_command(input).map(SequencerCommand::Focus))
        } else {
            to_focus_command(input).map(SequencerCommand::Focus)
                .or_else(||to_sequencer_command(state, input))
        }
    }
}

pub fn to_sequencer_command (state: &SequencerTui, input: &TuiInput) -> Option<SequencerCommand> {
    Some(match input.event() {
        // Play/pause
        key!(Char(' ')) => Clock(
            if state.clock().is_stopped() { Play(None) } else { Pause(None) }
        ),
        // Play from start/rewind to start
        key!(Shift-Char(' ')) => Clock(
            if state.clock().is_stopped() { Play(Some(0)) } else { Pause(Some(0)) }
        ),
        // Edit phrase
        key!(Char('e')) => match state.focused() {
            SequencerFocus::PhrasePlay => Editor(Show(
                state.player.play_phrase().as_ref().map(|x|x.1.as_ref()).flatten().map(|x|x.clone())
            )),
            SequencerFocus::PhraseNext => Editor(Show(
                state.player.next_phrase().as_ref().map(|x|x.1.as_ref()).flatten().map(|x|x.clone())
            )),
            SequencerFocus::PhraseList => Editor(Show(
                Some(state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone())
            )),
            _ => return None,
        },
        _ => match state.focused() {
            SequencerFocus::Transport(_) => match TransportCommand::input_to_command(state, input)? {
                TransportCommand::Clock(command) => Clock(command),
                _ => return None,
            },
            SequencerFocus::PhraseEditor => Editor(
                PhraseCommand::input_to_command(&state.editor, input)?
            ),
            SequencerFocus::PhraseList => match input.event() {
                key!(Enter) => Enqueue(Some(
                    state.phrases.phrases[state.phrases.phrase.load(Ordering::Relaxed)].clone()
                )),
                _ => Phrases(
                    PhrasesCommand::input_to_command(&state.phrases, input)?
                ),
            }
            _ => return None
        }
    })
}
