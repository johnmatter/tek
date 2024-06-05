use crate::prelude::*;
use super::Sampler;

impl HandleInput for Sampler {
    fn handle (&mut self, event: &Event) -> Result<(), Box<dyn Error>> {
        handle(self, event)
    }
}

pub fn handle (
    state: &mut Sampler,
    event: &Event
) -> Result<(), Box<dyn Error>> {

    if let Event::Input(crossterm::event::Event::Key(event)) = event {

        match event.code {
            KeyCode::Char('c') => {
                if event.modifiers == KeyModifiers::CONTROL {
                    state.exit();
                }
            },
            KeyCode::Down => {
                state.selected_sample = (state.selected_sample + 1) % state.samples.lock().unwrap().len();
                println!("{}", state.selected_sample);
            },
            KeyCode::Up => {
                if state.selected_sample == 0 {
                    state.selected_sample = state.samples.lock().unwrap().len() - 1;
                } else {
                    state.selected_sample = state.selected_sample - 1;
                }
                println!("{}", state.selected_sample);
            },
            KeyCode::Left => {
                if state.selected_column == 0 {
                    state.selected_column = 6
                } else {
                    state.selected_column = state.selected_column - 1;
                }
            },
            KeyCode::Right => {
                if state.selected_column == 6 {
                    state.selected_column = 0
                } else {
                    state.selected_column = state.selected_column + 1;
                }
            },
            _ => {
                println!("{event:?}");
            }
        }

    }

    Ok(())
}

