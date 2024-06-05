use crate::prelude::*;
use super::Sequencer;
use ratatui::style::Stylize;

const NOTE_NAMES: [&'static str;12] = [
    "C ", "C#", "D ", "D#", "E ", "F ", "F#", "G ", "G#", "A ", "A#", "B ",
];

const KEYS: [&'static str; 6] = [
    "▀",
    "▀",
    "▀",
    "█",
    "▄",
    "▄",
];

impl WidgetRef for Sequencer {
    fn render_ref (&self, area: Rect, buf: &mut Buffer) {
        render_sequence_header(area, buf);
        render_sequence_keys(area, buf, &self.transport.query().unwrap(), &self.sequence);
        render_sequence_cursor(area, buf, self.cursor);
        let cursor = self.cursor;
    }
}

fn render_sequence_header (
    area: Rect, buf: &mut Buffer
) {
    buf.set_string(area.x,      area.y, "1.1.", Style::default().dim());
    buf.set_string(area.x + 16, area.y, "1.2.", Style::default().dim());
    buf.set_string(area.x + 32, area.y, "1.3.", Style::default().dim());
    buf.set_string(area.x + 48, area.y, "1.4.", Style::default().dim());
}

fn render_sequence_keys (
    area: Rect,
    buf: &mut Buffer,
    transport: &::jack::TransportStatePosition,
    sequence: &Arc<Mutex<Vec<Vec<Option<super::Event>>>>>
) {
    //let transport = state.transport.query()?;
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

    let sequence = sequence.lock().unwrap();

    for key in 0..12 {
        buf.set_string(area.x - 3, area.y + 1 + key, KEYS[(key % 6) as usize],
            Style::default().dim());
        buf.set_string(area.x - 2, area.y + 1 + key, "█",
            Style::default().dim());
        buf.set_string(area.x, area.y + 1 + key, "·".repeat(64),
            Style::default().black().dim());
        buf.set_string(area.x, area.y + 1 + key, "┊",
            Style::default().black().dim());
        buf.set_string(area.x + 16, area.y + 1 + key, "┊",
            Style::default().black().dim());
        buf.set_string(area.x + 32, area.y + 1 + key, "┊",
            Style::default().black().dim());
        buf.set_string(area.x + 48, area.y + 1 + key, "┊",
            Style::default().black().dim());
        for step in 0..64 {

            //let bg = if x as u32 == (beat - 1) * 16 + (beat_sub * 16.0) as u32 {
                //crossterm::style::Color::Black
            //} else {
                //crossterm::style::Color::Reset
            //};

            let top = sequence[(key * 2) as usize][step].is_some();
            let bottom = sequence[(key * 2 + 1) as usize][step].is_some();
            match (top, bottom) {
                (true, true) => {
                    buf.set_string(area.x + step as u16, area.y + 1 + key, "█",
                        Style::default().yellow().bold());
                },
                (true, false) => {
                    buf.set_string(area.x + step as u16, area.y + 1 + key, "▀",
                        Style::default().yellow().bold());
                },
                (false, true) => {
                    buf.set_string(area.x + step as u16, area.y + 1 + key, "▄",
                        Style::default().yellow().bold());
                },
                (false, false) => {},
            }
        }
    }
}

fn render_sequence_cursor (
    area: Rect, buf: &mut Buffer, cursor: (u16, u16, u16)
) {
    let cursor_character = match cursor.0 % 2 {
        0 => "▀",
        1 => "▄",
        _ => unreachable!()
    };
    let cursor_y = cursor.0 / 2;
    buf.set_string(area.x + cursor.1, area.y + 1 + cursor_y, if cursor.2 == 0 {
        cursor_character.into()
    } else {
        cursor_character.repeat(cursor.2 as usize)
    }, Style::default().yellow());
}

//pub fn render (
    //state:  &mut Sequencer,
    //stdout: &mut Stdout,
    //offset: (u16, u16)
//) -> Result<(), Box<dyn Error>> {
    ////render_toolbar(state, stdout, offset)?;
    //render_grid(state, stdout, offset)?;
    //render_events(state, stdout, offset)?;
    //Ok(())
//}

//fn render_grid (
    //state:  &mut Sequencer,
    //stdout: &mut Stdout,
    //offset: (u16, u16)
//) -> Result<(), Box<dyn Error>> {
    //let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    //let cursor: String = if state.cursor.2 == 0 {
        //"❱".into()
    //} else {
        //std::iter::repeat("·")
            //.take(state.cursor.2 as usize)
            //.collect()
    //};
    //let transport = state.transport.query()?;
    //let frame  = transport.pos.frame();
    //let rate   = transport.pos.frame_rate().unwrap();
    //let second = (frame as f64) / (rate as f64);
    //let minute = second / 60f64;
    //let bpm    = 120f64;
    //let div    = 4;
    //let beats  = minute * bpm;
    //let bars   = beats as u32 / div as u32;
    //let beat   = beats as u32 % div as u32 + 1;
    //let beat_sub = beats % 1.0;
    //stdout
        //.queue(move_to(1,  3))?.queue(Print("1.1"))?
        //.queue(move_to(17, 3))?.queue(Print("1.2"))?
        //.queue(move_to(33, 3))?.queue(Print("1.3"))?
        //.queue(move_to(49, 3))?.queue(Print("1.4"))?;
    //let sequence = state.sequence.lock().unwrap();
    //for (index, row) in sequence.iter().enumerate() {
        //let y = index as u16 + 4;
        //for x in 0u16..64 {
            //let bg = if x as u32 == (beat - 1) * 16 + (beat_sub * 16.0) as u32 {
                //crossterm::style::Color::Black
            //} else {
                //crossterm::style::Color::Reset
            //};
            //if let Some(step) = &row[x as usize] {
                //stdout.queue(move_to(1 + x, y))?.queue(
                    //PrintStyledContent("X".white().bold().on(bg))
                //)?;
            //} else if x % 16 == 0 {
                //stdout.queue(move_to(1 + x, y))?.queue(
                    //PrintStyledContent("┊".grey().on(bg))
                //)?;
            //} else {
                //stdout.queue(move_to(1 + x, y))?.queue(
                    //PrintStyledContent("·".grey().on(bg))
                //)?;
            //}
        //}
    //}
    //stdout
        //.queue(move_to(1 + state.cursor.1, 4 + state.cursor.0))?
        //.queue(PrintStyledContent(cursor.reverse()))?;
    //Ok(())
//}

//fn render_events (
    //state:  &mut Sequencer,
    //stdout: &mut Stdout,
    //offset: (u16, u16)
//) -> Result<(), Box<dyn Error>> {
    //Ok(())
//}

