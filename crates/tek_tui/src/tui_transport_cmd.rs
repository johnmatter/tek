use crate::*;

/// Handle input.
impl Handle<Tui> for TransportTui {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        AppViewCommand::<TransportCommand>::execute_with_state(self, from)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TransportCommand {
    Focus(FocusCommand),
    Clock(ClockCommand),
    Playhead(PlayheadCommand),
}

impl InputToCommand<Tui, TransportTui> for AppViewCommand<TransportCommand> {
    fn input_to_command (app: &TransportTui, input: &TuiInput) -> Option<Self> {
        use KeyCode::{Left, Right};
        use FocusCommand::{Prev, Next};
        use TransportCommand::{Focus, Clock, Playhead};
        Some(match input.event() {
            key!(Left)  => Focus(Prev),
            key!(Right) => Focus(Next),
            _ => TransportCommand::input_to_command(&app, input).map(App)?
        })
    }
}

impl<T: TransportControl> InputToCommand<Tui, T> for TransportCommand {
    fn input_to_command (state: &T, input: &TuiInput) -> Option<Self> {
        use KeyCode::Char;
        use AppViewFocus::Content;
        use ClockCommand::{SetBpm, SetQuant, SetSync};
        use TransportViewFocus as Focus;
        use TransportCommand::{Clock, Playhead};
        let focused  = state.focused();
        Some(match input.event() {
            key!(Char('.')) => match focused {
                Content(Focus::Bpm)       => Clock(SetBpm(state.bpm().get() + 1.0)),
                Content(Focus::Quant)     => Clock(SetQuant(state.next_quant())),
                Content(Focus::Sync)      => Clock(SetSync(state.next_sync())),
                Content(Focus::PlayPause) => Playhead(todo!()),
                Content(Focus::Clock)     => Playhead(todo!()),
                _ => {todo!()}
            },
            key!(KeyCode::Char(',')) => match focused {
                Content(Focus::Bpm)       => Clock(SetBpm(state.bpm().get() - 1.0)),
                Content(Focus::Quant)     => Clock(SetQuant(state.prev_quant())),
                Content(Focus::Sync)      => Clock(SetSync(state.prev_sync())),
                Content(Focus::PlayPause) => Playhead(todo!()),
                Content(Focus::Clock)     => Playhead(todo!()),
                _ => {todo!()}
            },
            key!(KeyCode::Char('>')) => match focused {
                Content(Focus::Bpm)       => Clock(SetBpm(state.bpm().get() + 0.001)),
                Content(Focus::Quant)     => Clock(SetQuant(state.next_quant())),
                Content(Focus::Sync)      => Clock(SetSync(state.next_sync())),
                Content(Focus::PlayPause) => Playhead(todo!()),
                Content(Focus::Clock)     => Playhead(todo!()),
                _ => {todo!()}
            },
            key!(KeyCode::Char('<')) => match focused {
                Content(Focus::Bpm)       => Clock(SetBpm(state.bpm().get() - 0.001)),
                Content(Focus::Quant)     => Clock(SetQuant(state.prev_quant())),
                Content(Focus::Sync)      => Clock(SetSync(state.prev_sync())),
                Content(Focus::PlayPause) => Playhead(todo!()),
                Content(Focus::Clock)     => Playhead(todo!()),
                _ => {todo!()}
            },
            _ => return None
        })
    }
}

pub trait TransportControl: FocusGrid<Item = AppViewFocus<TransportViewFocus>> {
    fn quant (&self) -> &Quantize;
    fn bpm (&self) -> &BeatsPerMinute;
    fn next_quant (&self) -> f64 {
        next_note_length(self.quant().get() as usize) as f64
    }
    fn prev_quant (&self) -> f64 {
        prev_note_length(self.quant().get() as usize) as f64
    }
    fn sync (&self) -> &LaunchSync;
    fn next_sync (&self) -> f64 {
        next_note_length(self.sync().get() as usize) as f64
    }
    fn prev_sync (&self) -> f64 {
        prev_note_length(self.sync().get() as usize) as f64
    }
}

impl TransportControl for TransportTui {
    fn bpm (&self) -> &BeatsPerMinute {
        self.bpm()
    }
    fn quant (&self) -> &Quantize {
        self.quant()
    }
    fn sync (&self) -> &LaunchSync {
        self.sync()
    }
}

impl Command<TransportTui> for AppViewCommand<TransportCommand> {
    fn execute (self, state: &mut TransportTui) -> Perhaps<Self> {
        use AppViewCommand::{Focus, App};
        use FocusCommand::{Next, Prev};
        Ok(Some(match self {
            App(command) => if let Some(undo) = TransportCommand::execute(command, &mut state.app)? {
                App(undo)
            } else {
                return Ok(None)
            },
            Focus(command) => Focus(match command {
                Next => { todo!() },
                Prev => { todo!() },
                _    => { todo!() }
            }),
            _ => todo!()
        }))
    }
}

impl<T: TransportControl> Command<T> for TransportCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use TransportCommand::{Clock, Playhead};
        use ClockCommand::{SetBpm, SetQuant, SetSync};
        Ok(Some(match self {
            Clock(SetBpm(bpm))     => Clock(SetBpm(state.bpm().set(bpm))),
            Clock(SetQuant(quant)) => Clock(SetQuant(state.quant().set(quant))),
            Clock(SetSync(sync))   => Clock(SetSync(state.sync().set(sync))),
            _ => return Ok(None)
        }))
    }
}
