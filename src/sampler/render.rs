use crate::prelude::*;
use super::Sampler;

pub fn render (
    state: &mut Sampler,
    stdout: &mut Stdout,
    offset: (u16, u16),
) -> Result<(), Box<dyn Error>> {
    render_table(state, stdout, offset)?;
    render_meters(state, stdout, offset)?;
    stdout.flush()?;
    Ok(())
}

fn render_table (
    state:  &mut Sampler,
    stdout: &mut Stdout,
    offset: (u16, u16),
) -> Result<(), Box<dyn Error>> {
    let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    stdout.queue(move_to(0, 3))?.queue(
        Print(" Name     Rate     Trigger      Route")
    )?;
    for (i, sample) in state.samples.iter().enumerate() {
        let row = 4 + i as u16;
        for (j, (column, field)) in [
            (0,  format!(" {:7} ",    sample.name)),
            (9,  format!(" {:.1}Hz ", sample.rate)),
            (18, format!(" MIDI C10 36 ")),
            (33, format!(" {:.1}dB -> Output ", sample.gain)),
        ].into_iter().enumerate() {
            stdout.queue(move_to(column, row))?;
            if state.selected_sample == i && state.selected_column == j {
                stdout.queue(PrintStyledContent(field.to_string().bold().reverse()))?;
            } else {
                stdout.queue(PrintStyledContent(field.to_string().bold()))?;
            }
        }
    }
    Ok(())
}

fn render_meters (
    state:  &mut Sampler,
    stdout: &mut Stdout,
    offset: (u16, u16),
) -> Result<(), Box<dyn Error>> {
    let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    for (i, sample) in state.samples.iter().enumerate() {
        let row = 4 + i as u16;
        stdout.queue(move_to(32, row))?.queue(
            PrintStyledContent("▁".green())
        )?;
    }
    Ok(())
}

