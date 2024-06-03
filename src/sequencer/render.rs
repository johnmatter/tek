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
    let cursor: String = if state.cursor.2 == 0 {
        "❱".into()
    } else {
        std::iter::repeat("·")
            .take(state.cursor.2 as usize)
            .collect()
    };
    let transport = state.transport.query()?;
    let frame  = transport.pos.frame();
    let rate   = transport.pos.frame_rate().unwrap();
    let second = (frame as f64) / (rate as f64);
    let minute = second / 60f64;
    let bpm    = 120f64;
    let div    = 4;
    let beats  = minute * bpm;
    let bars   = beats as u32 / div as u32;
    let beat   = beats as u32 % div as u32 + 1;
    let beat_sub = beats % 1.0;
    stdout
        .queue(move_to(1,  3))?.queue(Print("1.1"))?
        .queue(move_to(17, 3))?.queue(Print("1.2"))?
        .queue(move_to(33, 3))?.queue(Print("1.3"))?
        .queue(move_to(49, 3))?.queue(Print("1.4"))?;
    let sequence = state.sequence.lock().unwrap();
    for (index, row) in sequence.iter().enumerate() {
        let y = index as u16 + 4;
        for x in 0u16..64 {
            let bg = if x as u32 == (beat - 1) * 16 + (beat_sub * 16.0) as u32 {
                crossterm::style::Color::Black
            } else {
                crossterm::style::Color::Reset
            };
            if let Some(step) = &row[x as usize] {
                stdout.queue(move_to(1 + x, y))?.queue(
                    PrintStyledContent("X".white().bold().on(bg))
                )?;
            } else if x % 16 == 0 {
                stdout.queue(move_to(1 + x, y))?.queue(
                    PrintStyledContent("┊".grey().on(bg))
                )?;
            } else {
                stdout.queue(move_to(1 + x, y))?.queue(
                    PrintStyledContent("·".grey().on(bg))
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

