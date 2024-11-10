use crate::*;
#[derive(Copy, Clone, PartialEq)]
pub enum TransportViewCommand {
    Focus(FocusCommand),
    Transport(TransportCommand),
}
impl Handle<Tui> for TransportView<Tui> {
    fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        TransportViewCommand::execute_with_state(self, from)
    }
}
impl InputToCommand<Tui, TransportView<Tui>> for TransportViewCommand {
    fn input_to_command (_: &TransportView<Tui>, input: &TuiInput) -> Option<Self> {
        match input.event() {
            key!(KeyCode::Char(' '))       => Some(Self::FocusPrev),
            key!(Shift-KeyCode::Char(' ')) => Some(Self::FocusPrev),
            key!(KeyCode::Left)            => Some(Self::FocusPrev),
            key!(KeyCode::Right)           => Some(Self::FocusNext),
            key!(KeyCode::Char('.'))       => Some(match state.focus {
                Bpm       => SetBpm(state.clock.timebase().bpm.get() + 1.0),
                Quant     => SetQuant(next_note_length(state.clock.quant.get()as usize)as f64),
                Sync      => SetSync(next_note_length(state.clock.sync.get()as usize)as f64+1.),
                PlayPause => {todo!()},
                Clock     => {todo!()}
            }),
            key!(KeyCode::Char(','))       => Some(match state.focus {
                Bpm       => SetBpm(state.clock.timebase().bpm.get() - 1.0),
                Quant     => SetQuant(prev_note_length(state.clock.quant.get()as usize)as f64),
                Sync      => SetSync(prev_note_length(state.clock.sync.get()as usize)as f64+1.),
                PlayPause => {todo!()},
                Clock     => {todo!()}
            }),
            key!(KeyCode::Char('>'))       => Some(match state.focus {
                Bpm       => SetBpm(state.clock.timebase().bpm.get() + 0.001),
                Quant     => SetQuant(next_note_length(state.clock.quant.get()as usize)as f64),
                Sync      => SetSync(next_note_length(state.clock.sync.get()as usize)as f64+1.),
                PlayPause => {todo!()},
                Clock     => {todo!()}
            }),
            key!(KeyCode::Char('<'))       => Some(match state.focus {
                Bpm       => SetBpm(state.clock.timebase().bpm.get() - 0.001),
                Quant     => SetQuant(prev_note_length(state.clock.quant.get()as usize)as f64),
                Sync      => SetSync(prev_note_length(state.clock.sync.get()as usize)as f64+1.),
                PlayPause => {todo!()},
                Clock     => {todo!()}
            }),
            _ => None
        }
    }
}
