use crate::prelude::*;
use super::Sequencer;

pub fn render (
    state:  &mut Sequencer,
    stdout: &mut Stdout,
    offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    //render_toolbar(state, stdout, offset)?;
    render_grid(state, stdout, offset)?;
    render_events(state, stdout, offset)?;
    Ok(())
}

fn render_grid (
    state:  &mut Sequencer,
    stdout: &mut Stdout,
    offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    let bg = "┊···············┊···············┊···············┊···············";
    let cursor: String = if state.cursor.2 == 0 {
        "❱".into()
    } else {
        std::iter::repeat("·")
            .take(state.cursor.2 as usize)
            .collect()
    };
    stdout
        .queue(move_to(1,  3))?.queue(Print("1.1"))?
        .queue(move_to(17, 3))?.queue(Print("1.2"))?
        .queue(move_to(33, 3))?.queue(Print("1.3"))?
        .queue(move_to(49, 3))?.queue(Print("1.4"))?;
    for (index, row) in state.sequence.iter().enumerate() {
        let y = index as u16 + 4;
        stdout.queue(move_to(1, y))?.queue(
            PrintStyledContent(bg.grey())
        )?;
        for (index, step) in row.iter().enumerate() {
            if step.is_some() {
                let x = index as u16 + 1;
                stdout.queue(move_to(x, y))?.queue(
                    PrintStyledContent("X".white().bold())
                )?;
            }
        }
    }
    stdout
        .queue(move_to(1 + state.cursor.1, 4 + state.cursor.0))?
        .queue(PrintStyledContent(cursor.reverse()))?;
    Ok(())
}

fn render_events (
    state:  &mut Sequencer,
    stdout: &mut Stdout,
    offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    Ok(())
}

