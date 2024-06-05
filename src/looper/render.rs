use crate::prelude::*;
use super::{Looper, ACTIONS};

impl WidgetRef for Looper {
    fn render_ref (&self, area: Rect, buf: &mut Buffer) {
    }
}

pub fn render (
    state:  &mut Looper,
    stdout: &mut std::io::Stdout,
    mut offset: (u16, u16),
) -> Result<(), Box<dyn Error>> {
    let move_to = |col, row| MoveTo(offset.0 + col, offset.1 + row);
    stdout
        .queue(move_to(0,  0))?.queue(Print(" Name       Input   Length     Route"))?
        .queue(move_to(0,  1))?.queue(PrintStyledContent(" Metronome  [ ]     ████       Track 1".bold()))?
        .queue(move_to(0,  2))?.queue(PrintStyledContent(" Loop 1     [ ]     ████       Track 1".bold()))?
        .queue(move_to(0,  3))?.queue(PrintStyledContent(" Loop 2     [ ]     ████████   Track 2".bold()))?
        .queue(move_to(0,  4))?.queue(PrintStyledContent(" Loop 3     [ ]     ████████   Track 3".bold()))?;
    Ok(())
}
