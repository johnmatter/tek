use crate::prelude::*;
use super::Sequencer;

fn handle (
    state: &mut Sequencer,
    event: crossterm::event::Event
) -> Result<(), Box<dyn Error>> {
    use crossterm::event::{Event, KeyCode, KeyModifiers};
    if let Event::Key(event) = event {
        match event.code {
            KeyCode::Char('c') => {
                if event.modifiers == KeyModifiers::CONTROL {
                    state.exit = true;
                }
            },
            KeyCode::Char('[') => {
                if state.duration > 0 {
                    state.duration = state.duration - 1
                }
            },
            KeyCode::Char(']') => {
                state.duration = state.duration + 1
            },
            KeyCode::Down => {
                state.cursor.1 = if state.cursor.1 >= 3 {
                    0
                } else {
                    state.cursor.1 + 1
                }
            },
            KeyCode::Up => {
                state.cursor.1 = if state.cursor.1 == 0 {
                    3
                } else {
                    state.cursor.1 - 1
                }
            },
            KeyCode::Left => {
                state.cursor.0 = if state.cursor.0 == 0 {
                    63
                } else {
                    state.cursor.0 - 1
                }
            },
            KeyCode::Right => {
                state.cursor.0 = if state.cursor.0 == 63 {
                    0
                } else {
                    state.cursor.0 + 1
                }
            },
            _ => {
                println!("{event:?}");
            }
        }
    }
    Ok(())
}
