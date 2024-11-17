use crate::*;

/// Handle input.
impl Handle<Tui> for TransportTui {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        TransportCommand::execute_with_state(self, from)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TransportCommand {
    Focus(FocusCommand),
    Clock(ClockCommand),
    Playhead(PlayheadCommand),
}

impl<T: TransportControl> InputToCommand<Tui, T> for TransportCommand {
    fn input_to_command (state: &T, input: &TuiInput) -> Option<Self> {
        use KeyCode::Char;
        use ClockCommand::{SetBpm, SetQuant, SetSync};
        use TransportFocus as Focused;
        use TransportCommand::{Focus, Clock, Playhead};
        let focused  = state.focused();
        Some(match input.event() {
            key!(Left)  => Focus(FocusCommand::Prev),
            key!(Right) => Focus(FocusCommand::Next),
            key!(Char('.')) => match focused {
                Focused::Bpm       => Clock(SetBpm(state.bpm().get() + 1.0)),
                Focused::Quant     => Clock(SetQuant(state.next_quant())),
                Focused::Sync      => Clock(SetSync(state.next_sync())),
                Focused::PlayPause => Playhead(todo!()),
                Focused::Clock     => Playhead(todo!()),
                _ => {todo!()}
            },
            key!(KeyCode::Char(',')) => match focused {
                Focused::Bpm       => Clock(SetBpm(state.bpm().get() - 1.0)),
                Focused::Quant     => Clock(SetQuant(state.prev_quant())),
                Focused::Sync      => Clock(SetSync(state.prev_sync())),
                Focused::PlayPause => Playhead(todo!()),
                Focused::Clock     => Playhead(todo!()),
                _ => {todo!()}
            },
            key!(KeyCode::Char('>')) => match focused {
                Focused::Bpm       => Clock(SetBpm(state.bpm().get() + 0.001)),
                Focused::Quant     => Clock(SetQuant(state.next_quant())),
                Focused::Sync      => Clock(SetSync(state.next_sync())),
                Focused::PlayPause => Playhead(todo!()),
                Focused::Clock     => Playhead(todo!()),
                _ => {todo!()}
            },
            key!(KeyCode::Char('<')) => match focused {
                Focused::Bpm       => Clock(SetBpm(state.bpm().get() - 0.001)),
                Focused::Quant     => Clock(SetQuant(state.prev_quant())),
                Focused::Sync      => Clock(SetSync(state.prev_sync())),
                Focused::PlayPause => Playhead(todo!()),
                Focused::Clock     => Playhead(todo!()),
                _ => {todo!()}
            },
            _ => return None
        })
    }
}

pub trait TransportControl: FocusGrid<Item = TransportFocus> {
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

impl<T: TransportControl> Command<T> for TransportCommand {
    fn execute (self, state: &mut T) -> Perhaps<Self> {
        use TransportCommand::{Focus, Clock, Playhead};
        use ClockCommand::{SetBpm, SetQuant, SetSync};
        Ok(Some(match self {
            Focus(Next) => { todo!() }
            Focus(Prev) => { todo!() },
            Focus(_)    => { unimplemented!() },
            Clock(SetBpm(bpm))     => Clock(SetBpm(state.bpm().set(bpm))),
            Clock(SetQuant(quant)) => Clock(SetQuant(state.quant().set(quant))),
            Clock(SetSync(sync))   => Clock(SetSync(state.sync().set(sync))),
            _ => return Ok(None)
        }))
    }
}
