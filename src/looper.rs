use std::error::Error;
use std::io::Write;

pub struct Looper {
    cols: u16,
    rows: u16,
}

impl Looper {
    pub fn run_tui () -> Result<(), Box<dyn Error>> {
        let mut app = Self { cols: 0, rows: 0 };
        let sleep = std::time::Duration::from_millis(16);
        let mut stdout = std::io::stdout();
        loop {
            app.render(&mut stdout)?;
            std::thread::sleep(sleep);
        }
    }
    fn render (&mut self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn Error>> {
        use crossterm::{*, style::{*, Stylize}};
        let (cols, rows) = terminal::size()?;
        if cols != self.cols || rows != self.rows {
            self.cols = cols;
            self.rows = rows;
            stdout
                .queue(terminal::Clear(terminal::ClearType::All))?
                .queue(cursor::Hide)?

                .queue(cursor::MoveTo(1, 0))?
                .queue(PrintStyledContent("[Up/Down]".yellow().bold()))?
                .queue(cursor::MoveTo(1, 1))?
                .queue(PrintStyledContent("Select sequence".yellow()))?

                .queue(cursor::MoveTo(18, 0))?
                .queue(PrintStyledContent("[Left/Right]".yellow().bold()))?
                .queue(cursor::MoveTo(18, 1))?
                .queue(PrintStyledContent("Select parameter".yellow()))?

                .queue(cursor::MoveTo(36, 0))?
                .queue(PrintStyledContent("[Insert/Delete]".yellow().bold()))?
                .queue(cursor::MoveTo(36, 1))?
                .queue(PrintStyledContent("Add/remove sequence".yellow()))?

                .queue(cursor::MoveTo(0,  3))?.queue(Print(" Name       Input   Length     Route"))?
                .queue(cursor::MoveTo(0,  4))?.queue(PrintStyledContent(" Metronome  [ ]     ████       Track 1".bold()))?
                .queue(cursor::MoveTo(0,  5))?.queue(PrintStyledContent(" Loop 1     [ ]     ████       Track 1".bold()))?
                .queue(cursor::MoveTo(0,  6))?.queue(PrintStyledContent(" Loop 2     [ ]     ████████   Track 2".bold()))?
                .queue(cursor::MoveTo(0,  7))?.queue(PrintStyledContent(" Loop 3     [ ]     ████████   Track 3".bold()))?
                .flush()?;
        }
        Ok(())
    }
}

