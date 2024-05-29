use crate::prelude::*;
use super::Sequencer;

pub fn handle (state: &mut Sequencer,event: &Event) -> Result<(), Box<dyn Error>> {

    if let Event::Key(event) = event {

        match event.code {
            KeyCode::Char('c') => {
                if event.modifiers == KeyModifiers::CONTROL {
                    state.exit();
                }
            },
            KeyCode::Char('[') => {
                if state.cursor.2 > 0 {
                    state.cursor.2 = state.cursor.2 - 1
                }
            },
            KeyCode::Char(']') => {
                state.cursor.2 = state.cursor.2 + 1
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
            KeyCode::Char('A') => {
            },
            _ => {
                println!("{event:?}");
            }
        }

    }
    Ok(())
}
