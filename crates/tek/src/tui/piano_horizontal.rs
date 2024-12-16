use crate::*;
use super::*;

/// A phrase, rendered as a horizontal piano roll.
pub struct PianoHorizontal {
    phrase: Option<Arc<RwLock<Phrase>>>,
    /// Buffer where the whole phrase is rerendered on change
    buffer: BigBuffer,
    /// Size of actual notes area
    size:   Measure<Tui>,
    /// The display window
    range:  MidiRangeModel,
    /// The note cursor
    point:  MidiPointModel,
    /// The highlight color palette
    color:  ItemPalette,
}

impl PianoHorizontal {
    pub fn new (phrase: Option<&Arc<RwLock<Phrase>>>) -> Self {
        let size = Measure::new();
        let mut range = MidiRangeModel::from((24, true));
        range.time_axis = size.x.clone();
        range.note_axis = size.y.clone();
        let phrase = phrase.map(|p|p.clone());
        let color = phrase.as_ref()
            .map(|p|p.read().unwrap().color)
            .unwrap_or(ItemPalette::from(ItemColor::from(TuiTheme::g(64))));
        Self {
            buffer: Default::default(),
            point:  MidiPointModel::default(),
            size,
            range,
            phrase,
            color
        }
    }
}

render!(|self: PianoHorizontal|{
    let color    = self.color;
    let range    = &self.range;
    let point    = &self.point;
    let buffer   = &self.buffer;
    let keys     = move||PianoHorizontalKeys     { range, point, color }; //note_lo, note_hi, note_point: Some(note_point), };
    let timeline = move||PianoHorizontalTimeline { range, color };
    let notes    = move||PianoHorizontalNotes    { range, buffer };
    let cursor   = move||PianoHorizontalCursor   { range, point };
    let keys_width = 5;
    Tui::fill_xy(Tui::bg(color.darker.rgb, Bsp::s(
        Tui::fill_x(Tui::push_x(keys_width, timeline())),
        Bsp::w(
            Tui::shrink_x(keys_width, Tui::fill_xy(
                lay!([&self.size, Tui::fill_xy(lay!([
                    Tui::fill_xy(notes()),
                    Tui::fill_xy(cursor()),
                ]))])
            )),
            Tui::fixed_x(keys_width, keys())
        ),
    )))
});

pub struct PianoHorizontalTimeline<'a> {
    color: ItemPalette,
    range: &'a MidiRangeModel,
}
render!(|self: PianoHorizontalTimeline<'a>|Tui::fixed_y(1, Tui::fg_bg(
    self.color.lightest.rgb,
    self.color.darkest.rgb,
    format!("{}*{}", self.range.time_start(), self.range.time_zoom()).as_str()
)));

pub struct PianoHorizontalKeys<'a> {
    color: ItemPalette,
    range: &'a MidiRangeModel,
    point: &'a MidiPointModel,
}
render!(|self: PianoHorizontalKeys<'a>|render(|to|Ok({
    let color       = self.color;
    let note_lo     = self.range.note_lo();
    let note_hi     = self.range.note_hi();
    let note_point  = self.point.note_point();
    let [x, y0, w, h] = to.area().xywh();
    let key_style   = Some(Style::default().fg(Color::Rgb(192, 192, 192)).bg(Color::Rgb(0, 0, 0)));
    let off_style   = Some(Style::default().fg(TuiTheme::g(160)));
    let on_style    = Some(Style::default().fg(TuiTheme::g(255)).bg(self.color.light.rgb).bold());
    for (y, note) in (note_lo..note_hi).rev().enumerate().map(|(y, n)|(y0 + y as u16, n)) {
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
        
        if note == note_point {
            to.blit(&format!("{:<5}", to_note_name(note)), x, y, on_style)
        } else {
            to.blit(&to_note_name(note), x, y, off_style)
        };
    }

    let debug = false;
    if debug {
        to.blit(&format!("XYU"),               x, y0,   None);
        to.blit(&format!("x={x}"),             x, y0+1, None);
        to.blit(&format!("y0={y0}"),           x, y0+2, None);
        to.blit(&format!("w={w}"),             x, y0+3, None);
        to.blit(&format!("h={h}"),             x, y0+4, None);
        to.blit(&format!("note_lo={note_lo}"), x, y0+5, None);
        to.blit(&format!("note_hi={note_hi}"), x, y0+6, None);
    }
})));

pub struct PianoHorizontalCursor<'a> {
    range: &'a MidiRangeModel,
    point: &'a MidiPointModel,
}
render!(|self: PianoHorizontalCursor<'a>|render(|to|Ok({
    let [x0, y0, w, _] = to.area().xywh();
    let note_hi    = self.range.note_hi();
    let note_len   = self.point.note_len();
    let note_lo    = self.range.note_lo();
    let note_point = self.point.note_point();
    let time_point = self.point.time_point();
    let time_start = self.range.time_start();
    let time_zoom  = self.range.time_zoom();
    let style = Some(Style::default().fg(Color::Rgb(0,255,0)));
    for (input_y, output_y, note) in (note_lo..note_hi).rev().enumerate().map(|(y, n)|(y, y0 + y as u16, n)) {
        if note == note_point {
            for x in 0..w {
                let output_x = x0 + x as u16;
                let time_1 = time_start + x as usize * time_zoom;
                let time_2 = time_1 + time_zoom;
                if time_1 <= time_point && time_point < time_2 {
                    to.blit(&"█", output_x, output_y, style);
                    let tail = note_len as u16 / time_zoom as u16;
                    for x_tail in (output_x + 1)..(output_x + tail) {
                        to.blit(&"▂", x_tail, output_y, style);
                    }
                    break
                }
            }
            break
        }
    }
})));

pub struct PianoHorizontalNotes<'a> {
    range:  &'a MidiRangeModel,
    buffer: &'a BigBuffer,
}
render!(|self: PianoHorizontalNotes<'a>|render(|to|Ok({
    let note_hi    = self.range.note_hi();
    let note_lo    = self.range.note_lo();
    let time_start = self.range.time_start();
    let source     = &self.buffer;
    let [x0, y0, w, h] = to.area().xywh();
    if h as usize != self.range.note_axis() {
        panic!("area height mismatch");
    }
    for (input_x, output_x) in (x0..x0+w).enumerate() {
        for (input_y, output_y, note) in (note_lo..note_hi).rev().enumerate().map(|(y, n)|(y, y0 + y as u16, n)) {
            if input_x % 10 == 0 {
                to.blit(&format!("{input_y} {note}"), output_x, output_y, None);
            }
        }

        //for (input_y, output_y) in (y0..=y0+h).enumerate() {
            //if note_hi < input_y {
                //continue
            //}
            //if note_hi > 127 {
                //continue
            //}
            //let note = note_hi - input_y;
            //if input_x % 4 == 0 {
                //to.blit(&format!("{note}"), output_x, output_y, None);
            //}
            ////if y >= note_hi {
                ////break
            ////}
            ////let source_x = time_start + x;
            ////let source_y = note_hi    - y;
            ////// TODO: enable loop rollover:
            //////let source_x = (time_start + x) % source.width.max(1);
            //////let source_y = (note_hi    - y) % source.height.max(1);
            ////let in_x = source_x < source.width;
            ////let in_y = source_y < source.height;
            ////if in_x && in_y {
                ////let output_cell = to.buffer.get_mut(output_x, output_y);
                ////if let Some(source_cell) = source.get(source_x, source_y) {
                    //*output_cell = source_cell.clone();
                ////}
            ////}
        //}
    }
    let debug = true;
    if debug {
        let x0=20+x0;
        to.blit(&format!("KYP                     "), x0, y0,   None);
        to.blit(&format!("x0={x0}                 "), x0, y0+1, None);
        to.blit(&format!("y0={y0}                 "), x0, y0+2, None);
        to.blit(&format!("note_lo={note_lo}, {}   ", to_note_name(note_lo)), x0, y0+3, None);
        to.blit(&format!("note_hi={note_hi}, {}   ", to_note_name(note_hi)), x0, y0+4, None);
        to.blit(&format!("time_start={time_start} "), x0, y0+5, None);
        return Ok(());
    }
})));

impl PianoHorizontal {
    /// Draw the piano roll foreground using full blocks on note on and half blocks on legato: █▄ █▄ █▄
    fn draw_bg (buf: &mut BigBuffer, phrase: &Phrase, zoom: usize, note_len: usize) {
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
    fn draw_fg (buf: &mut BigBuffer, phrase: &Phrase, zoom: usize) {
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
}

has_size!(<Tui>|self:PianoHorizontal|&self.size);

impl MidiRange for PianoHorizontal {
    fn time_zoom (&self) -> usize { self.range.time_zoom() }
    fn set_time_zoom (&mut self, x: usize) {
        self.range.set_time_zoom(x);
        self.redraw();
    }
    fn time_lock (&self) -> bool { self.range.time_lock() }
    fn set_time_lock (&self, x: bool) { self.range.set_time_lock(x); }
    fn time_start (&self) -> usize { self.range.time_start() }
    fn set_time_start (&self, x: usize) { self.range.set_time_start(x); }
    fn set_note_lo (&self, x: usize) { self.range.set_note_lo(x); }
    fn note_lo (&self) -> usize { self.range.note_lo() }
    fn note_axis (&self) -> usize { self.range.note_axis() }
    fn time_axis (&self) -> usize { self.range.time_axis() }
    fn note_hi (&self) -> usize { self.note_lo() + self.note_axis() }
}
impl MidiPoint for PianoHorizontal {
    fn note_len (&self) -> usize { self.point.note_len()}
    fn set_note_len (&self, x: usize) { self.point.set_note_len(x) }
    fn note_point (&self) -> usize { self.point.note_point() }
    fn set_note_point (&self, x: usize) { self.point.set_note_point(x) }
    fn time_point (&self) -> usize { self.point.time_point() }
    fn set_time_point (&self, x: usize) { self.point.set_time_point(x) }
}
impl PhraseViewMode for PianoHorizontal {
    fn phrase (&self) -> &Option<Arc<RwLock<Phrase>>> {
        &self.phrase
    }
    fn phrase_mut (&mut self) -> &mut Option<Arc<RwLock<Phrase>>> {
        &mut self.phrase
    }
    /// Determine the required space to render the phrase.
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize) {
        (phrase.length / self.range.time_zoom(), 128)
    }
    fn redraw (&mut self) {
        let buffer = if let Some(phrase) = self.phrase.as_ref() {
            let phrase     = phrase.read().unwrap();
            let buf_size   = self.buffer_size(&phrase);
            let mut buffer = BigBuffer::from(buf_size);
            let note_len   = self.point.note_len();
            let time_zoom  = self.range.time_zoom();
            PianoHorizontal::draw_bg(&mut buffer, &phrase, time_zoom, note_len);
            PianoHorizontal::draw_fg(&mut buffer, &phrase, time_zoom);
            buffer
        } else {
            Default::default()
        };
        self.buffer = buffer
    }
    fn set_phrase (&mut self, phrase: Option<&Arc<RwLock<Phrase>>>) {
        *self.phrase_mut() = phrase.map(|p|p.clone());
        self.color = phrase.map(|p|p.read().unwrap().color.clone())
            .unwrap_or(ItemPalette::from(ItemColor::from(TuiTheme::g(64))));
        self.redraw();
    }
}

impl std::fmt::Debug for PianoHorizontal {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PianoHorizontal")
            .field("time_zoom", &self.range.time_zoom)
            .field("buffer", &format!("{}x{}", self.buffer.width, self.buffer.height))
            .finish()
    }
}
        // Update sequencer playhead indicator
        //self.now().set(0.);
        //if let Some((ref started_at, Some(ref playing))) = self.player.play_phrase {
            //let phrase = phrase.read().unwrap();
            //if *playing.read().unwrap() == *phrase {
                //let pulse = self.current().pulse.get();
                //let start = started_at.pulse.get();
                //let now   = (pulse - start) % phrase.length as f64;
                //self.now().set(now);
            //}
        //}
