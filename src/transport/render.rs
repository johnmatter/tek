use crate::prelude::*;
use super::{Transport, ACTIONS};

pub fn render (
    state:  &mut Transport,
    stdout: &mut Stdout,
    mut offset: (u16, u16)
) -> Result<(), Box<dyn Error>> {
    use crossterm::{*, cursor::{Hide, MoveTo}, style::{*, Stylize}};
    let (w, h) = crate::render::render_toolbar_vertical(stdout, offset, &ACTIONS)?;
    offset.0 = offset.0 + w + 2;
    let move_to = |col, row| MoveTo(offset.0 + col, offset.1 + row);
    stdout.queue(move_to( 1, 0))?.queue(
        Print("Project: ")
    )?.queue(move_to(10, 0))?.queue(
        PrintStyledContent("The Quick Brown Fox - Jumping Over Lazy Dogs".white().bold())
    )?.queue(move_to( 1, 2))?.queue(
        Print("Rate: ")
    )?.queue(move_to( 7, 2))?.queue(
        PrintStyledContent("48000Hz".white().bold())
    )?.queue(move_to(20, 2))?.queue(
        Print("BPM: ")
    )?.queue(move_to(25, 2))?.queue(
        PrintStyledContent("120.34".white().bold())
    )?.queue(move_to(35, 2))?.queue(
        Print("Signature: ")
    )?.queue(move_to(46, 2))?.queue(
        PrintStyledContent("4 / 4".white().bold())
    )?.queue(move_to( 1, 4))?.queue(
        Print("Time: ")
    )?.queue(move_to( 7, 4))?.queue(
        PrintStyledContent("1m 23.456s".white().bold())
    )?.queue(move_to(20, 4))?.queue(
        Print("Beat: ")
    )?.queue(move_to(26, 4))?.queue(
        PrintStyledContent("30x 3/4".white().bold())
    )?;
    Ok(())
}

