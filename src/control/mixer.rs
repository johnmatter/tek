use crate::{core::*, model::*};

// TODO:
// - Meters: propagate clipping:
//   - If one stage clips, all stages after it are marked red
//   - If one track clips, all tracks that feed from it are marked red?

//pub const ACTIONS: [(&'static str, &'static str);2] = [
    //("+/-",     "Adjust"),
    //("Ins/Del", "Add/remove track"),
//];

pub fn handle_mixer (state: &mut Mixer, event: &AppEvent) -> Usually<bool> {
    if let AppEvent::Input(crossterm::event::Event::Key(event)) = event {

        match event.code {
            //KeyCode::Char('c') => {
                //if event.modifiers == KeyModifiers::CONTROL {
                    //state.exit();
                //}
            //},
            KeyCode::Down => {
                state.selected_track = (state.selected_track + 1) % state.tracks.len();
                println!("{}", state.selected_track);
                return Ok(true)
            },
            KeyCode::Up => {
                if state.selected_track == 0 {
                    state.selected_track = state.tracks.len() - 1;
                } else {
                    state.selected_track = state.selected_track - 1;
                }
                println!("{}", state.selected_track);
                return Ok(true)
            },
            KeyCode::Left => {
                if state.selected_column == 0 {
                    state.selected_column = 6
                } else {
                    state.selected_column = state.selected_column - 1;
                }
                return Ok(true)
            },
            KeyCode::Right => {
                if state.selected_column == 6 {
                    state.selected_column = 0
                } else {
                    state.selected_column = state.selected_column + 1;
                }
                return Ok(true)
            },
            _ => {
                println!("\n{event:?}");
            }
        }

    }
    Ok(false)
}
