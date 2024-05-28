use crate::prelude::*;
use super::{Mixer, ACTIONS};

pub fn render (
    state:  &mut Mixer,
    stdout: &mut Stdout,
    mut offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    let (w, h) = crate::render::render_toolbar_vertical(stdout, offset, &ACTIONS)?;
    offset.0 = offset.0 + w + 2;
    render_table(state, stdout, offset)?;
    render_meters(state, stdout, offset)?;
    stdout.flush()?;
    Ok(())
}

fn render_table (
    state:  &mut Mixer,
    stdout: &mut Stdout,
    offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    stdout.queue(
        move_to(0,  0)
    )?.queue(
        Print(" Name        Gain      FX1     Pan  Level     FX2  Route")
    )?;
    for (i, track) in state.tracks.iter().enumerate() {
        let row = (i + 1) as u16;
        for (j, (column, field)) in [
            (0,  format!(" {:7} ",    track.name)),
            (12, format!(" {:.1}dB ", track.gain)),
            (22, format!(" [ ] ")),
            (30, format!("  C  ")),
            (35, format!(" {:.1}dB ", track.level)),
            (45, format!(" [ ] ")),
            (51, format!(" {:7} ",    track.route)),
        ].into_iter().enumerate() {
            stdout.queue(move_to(column, row))?;
            if state.selected_track == i && state.selected_column == j {
                stdout.queue(PrintStyledContent(field.to_string().bold().reverse()))?;
            } else {
                stdout.queue(PrintStyledContent(field.to_string().bold()))?;
            }
        }
    }
    Ok(())
}

fn render_meters (
    state:  &mut Mixer,
    stdout: &mut Stdout,
    offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    for (i, track) in state.tracks.iter().enumerate() {
        let row = (i + 1) as u16;
        stdout
            .queue(move_to(10, row))?.queue(PrintStyledContent("▁".green()))?
            .queue(move_to(20, row))?.queue(PrintStyledContent("▁".green()))?
            .queue(move_to(28, row))?.queue(PrintStyledContent("▁".green()))?
            .queue(move_to(43, row))?.queue(PrintStyledContent("▁".green()))?;
    }
    Ok(())
}

