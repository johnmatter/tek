use crate::*;
use super::*;

pub struct PianoHorizontal {
    pub(crate) time_zoom: Option<usize>,
    pub(crate) note_zoom: PhraseViewNoteZoom,
    pub(crate) buffer:    BigBuffer,
}

impl std::fmt::Debug for PianoHorizontal {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PianoHorizontal")
            .field("time_zoom", &self.time_zoom)
            .field("note_zoom", &self.note_zoom)
            .field("buffer", &format!("{}x{}", self.buffer.width, self.buffer.height))
            .finish()
    }
}

#[derive(Copy, Clone, Debug)]
pub enum PhraseViewNoteZoom {
    N(usize),
    Half,
    Octant,
}

impl PhraseViewMode for PianoHorizontal {
    fn time_zoom (&self) -> Option<usize> {
        self.time_zoom
    }
    fn set_time_zoom (&mut self, time_zoom: Option<usize>) {
        self.time_zoom = time_zoom
    }
    fn show (&mut self, phrase: Option<&Phrase>, note_len: usize) {
        if let Some(phrase) = phrase {
            self.buffer = BigBuffer::new(self.buffer_width(phrase), self.buffer_height(phrase));
            draw_piano_horizontal_bg(&mut self.buffer, phrase, self.time_zoom.unwrap(), note_len);
            draw_piano_horizontal_fg(&mut self.buffer, phrase, self.time_zoom.unwrap());
        } else {
            self.buffer = Default::default();
        }
    }
    fn buffer_width (&self, phrase: &Phrase) -> usize {
        phrase.length / self.time_zoom.unwrap()
    }
    /// Determine the required height to render the phrase.
    fn buffer_height (&self, phrase: &Phrase) -> usize {
        match self.note_zoom {
            PhraseViewNoteZoom::Half => 64,
            PhraseViewNoteZoom::N(n) => 128*n,
            _ => unimplemented!()
        }
    }
    fn render_notes (
        &self,
        target: &mut TuiOutput,
        time_start: usize,
        note_hi:    usize,
    ) {
        let [x0, y0, w, h] = target.area().xywh();
        let source = &self.buffer;
        let target = &mut target.buffer;
        for (x, target_x) in (x0..x0+w).enumerate() {
            for (y, target_y) in (y0..y0+h).enumerate() {
                if y > note_hi {
                    break
                }
                let source_x = time_start + x;
                let source_y = note_hi - y;
                // TODO: enable loop rollover:
                //let source_x = (time_start + x) % source.width.max(1);
                //let source_y = (note_hi    - y) % source.height.max(1);
                if source_x < source.width && source_y < source.height {
                    let target_cell = target.get_mut(target_x, target_y);
                    if let Some(source_cell) = source.get(source_x, source_y) {
                        *target_cell = source_cell.clone();
                    }
                }
            }
        }
    }
    fn render_keys (
        &self,
        to: &mut TuiOutput,
        color: Color,
        point: Option<usize>,
        (note_lo, note_hi): (usize, usize)
    ) {
        let [x, y0, _, _] = to.area().xywh();
        let key_style  = Some(Style::default().fg(Color::Rgb(192, 192, 192)).bg(Color::Rgb(0, 0, 0)));
        let note_off_style = Some(Style::default().fg(TuiTheme::g(160)));
        let note_on_style  = Some(Style::default().fg(TuiTheme::g(255)).bg(color).bold());
        for (y, note) in (note_lo..=note_hi).rev().enumerate().map(|(y, n)|(y0 + y as u16, n)) {
            let key = match note % 12 {
                11 => "████▌",
                10 => "     ",
                9  => "████▌",
                8  => "     ",
                7  => "████▌",
                6  => "     ",
                5  => "████▌",
                4  => "████▌",
                3  => "     ",
                2  => "████▌",
                1  => "     ",
                0  => "████▌",
                _  => unreachable!(),
            };
            to.blit(&key, x, y, key_style);
            
            if Some(note) == point {
                to.blit(&format!("{:<5}", to_note_name(note)), x, y, note_on_style)
            } else {
                to.blit(&to_note_name(note), x, y, note_off_style)
            };
        }
    }
    fn render_cursor (
        &self,
        to: &mut TuiOutput,
        time_point: usize,
        time_start: usize,
        note_point: usize,
        note_len:   usize,
        note_hi:    usize,
        note_lo:    usize,
    ) {
        let time_zoom = self.time_zoom.unwrap();
        let [x0, y0, w, h] = to.area().xywh();
        let style = Some(Style::default().fg(Color::Rgb(0,255,0)));
        for (y, note) in (note_lo..=note_hi).rev().enumerate() {
            if note == note_point {
                for x in 0..w {
                    let time_1 = time_start + x as usize * time_zoom;
                    let time_2 = time_1 + time_zoom;
                    if time_1 <= time_point && time_point < time_2 {
                        to.blit(&"█", x0 + x as u16, y0 + y as u16, style);
                        let tail = note_len as u16 / time_zoom as u16;
                        for x_tail in (x0 + x + 1)..(x0 + x + tail) {
                            to.blit(&"▂", x_tail, y0 + y as u16, style);
                        }
                        break
                    }
                }
                break
            }
        }
    }
}

/// Draw the piano roll foreground using full blocks on note on and half blocks on legato: █▄ █▄ █▄
fn draw_piano_horizontal_bg (buf: &mut BigBuffer, phrase: &Phrase, zoom: usize, note_len: usize) {
    for (y, note) in (0..127).rev().enumerate() {
        for (x, time) in (0..buf.width).map(|x|(x, x*zoom)) {
            let cell = buf.get_mut(x, y).unwrap();
            cell.set_bg(phrase.color.darkest.rgb);
            cell.set_fg(phrase.color.darker.rgb);
            cell.set_char(if time % 384 == 0 {
                '│'
            } else if time % 96 == 0 {
                '╎'
            } else if time % note_len == 0 {
                '┊'
            } else if (127 - note) % 12 == 1 {
                '='
            } else {
                '·'
            });
        }
    }
}

/// Draw the piano roll background using full blocks on note on and half blocks on legato: █▄ █▄ █▄
fn draw_piano_horizontal_fg (buf: &mut BigBuffer, phrase: &Phrase, zoom: usize) {
    let style = Style::default().fg(phrase.color.lightest.rgb);//.bg(Color::Rgb(0, 0, 0));
    let mut notes_on = [false;128];
    for (x, time_start) in (0..phrase.length).step_by(zoom).enumerate() {

        for (y, note) in (0..127).rev().enumerate() {
            let cell = buf.get_mut(x, note).unwrap();
            if notes_on[note] {
                cell.set_char('▂');
                cell.set_style(style);
            }
        }

        let time_end = time_start + zoom;
        for time in time_start..time_end {
            for event in phrase.notes[time].iter() {
                match event {
                    MidiMessage::NoteOn { key, .. } => {
                        let note = key.as_int() as usize;
                        let cell = buf.get_mut(x, note).unwrap();
                        cell.set_char('█');
                        cell.set_style(style);
                        notes_on[note] = true
                    },
                    MidiMessage::NoteOff { key, .. } => {
                        notes_on[key.as_int() as usize] = false
                    },
                    _ => {}
                }
            }
        }

    }
}
