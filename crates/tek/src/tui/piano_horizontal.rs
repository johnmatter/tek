use crate::*;
use super::*;

/// A phrase, rendered as a horizontal piano roll.
pub struct PianoHorizontal {
    phrase:    Arc<RwLock<Option<Arc<RwLock<Phrase>>>>>,
    time_lock: bool,
    time_zoom: Arc<AtomicUsize>,
    note_len:  Arc<AtomicUsize>,
    buffer:    BigBuffer,
    /// Width and height of notes area at last render
    size:      Measure<Tui>,
}

impl PianoHorizontal {
    pub fn new (
        phrase: &Arc<RwLock<Option<Arc<RwLock<Phrase>>>>>,
        range:  &PhraseEditorRange,
        point:  &PhraseEditorPoint,
    ) -> Self {
        Self {
            phrase:    phrase.clone(),
            buffer:    Default::default(),
            time_lock: true,
            time_zoom: range.time_zoom.clone(),
            note_len:  point.note_len.clone(),
            size:      Measure::new()
        }
    }
}

render!(|self: PianoHorizontal|{
    let bg = TuiTheme::g(32);
    let fg = self.phrase().read().unwrap()
        .as_ref().map(|p|p.read().unwrap().color)
        .unwrap_or(ItemPalette::from(ItemColor::from(TuiTheme::g(64))));
    Tui::bg(bg, Tui::split_down(false, 1,
        Tui::bg(fg.dark.rgb, PianoHorizontalTimeline {
            start: "|0".into()
        }),
        Split::right(false, 5, PianoHorizontalKeys {
            color:      ItemPalette::random(),
            note_lo:    0,
            note_hi:    0,
            note_point: None
        }, lay!([
            //self.size,
            PianoHorizontalNotes {
                source:     &self.buffer,
                time_start: 0,
                note_hi:    0,
            },
            PianoHorizontalCursor {
                time_zoom:  0,
                time_point: 0,
                time_start: 0,
                note_point: 0,
                note_len:   0,
                note_hi:    0,
                note_lo:    0,
            },
        ])),
    ))
});

pub struct PianoHorizontalTimeline {
    start: String
}
render!(|self: PianoHorizontalTimeline|{
    Tui::fg(TuiTheme::g(224), Tui::push_x(5, self.start.as_str()))
});

pub struct PianoHorizontalKeys {
    color:      ItemPalette,
    note_lo:    usize,
    note_hi:    usize,
    note_point: Option<usize>,
}
render!(|self: PianoHorizontalKeys|render(|to|Ok({
    let [x, y0, _, _] = to.area().xywh();
    let key_style  = Some(Style::default().fg(Color::Rgb(192, 192, 192)).bg(Color::Rgb(0, 0, 0)));
    let off_style = Some(Style::default().fg(TuiTheme::g(160)));
    let on_style  = Some(Style::default().fg(TuiTheme::g(255)).bg(self.color.base.rgb).bold());
    for (y, note) in (self.note_lo..=self.note_hi).rev().enumerate().map(|(y, n)|(y0 + y as u16, n)) {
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
        
        if Some(note) == self.note_point {
            to.blit(&format!("{:<5}", to_note_name(note)), x, y, on_style)
        } else {
            to.blit(&to_note_name(note), x, y, off_style)
        };
    }
})));

pub struct PianoHorizontalCursor {
    time_zoom:  usize,
    time_point: usize,
    time_start: usize,
    note_point: usize,
    note_len:   usize,
    note_hi:    usize,
    note_lo:    usize,
}
render!(|self: PianoHorizontalCursor|render(|to|Ok({
    let [x0, y0, w, _] = to.area().xywh();
    let style = Some(Style::default().fg(Color::Rgb(0,255,0)));
    for (y, note) in (self.note_lo..=self.note_hi).rev().enumerate() {
        if note == self.note_point {
            for x in 0..w {
                let time_1 = self.time_start + x as usize * self.time_zoom;
                let time_2 = time_1 + self.time_zoom;
                if time_1 <= self.time_point && self.time_point < time_2 {
                    to.blit(&"█", x0 + x as u16, y0 + y as u16, style);
                    let tail = self.note_len as u16 / self.time_zoom as u16;
                    for x_tail in (x0 + x + 1)..(x0 + x + tail) {
                        to.blit(&"▂", x_tail, y0 + y as u16, style);
                    }
                    break
                }
            }
            break
        }
    }
})));

pub struct PianoHorizontalNotes<'a> {
    source:     &'a BigBuffer,
    time_start: usize,
    note_hi:    usize,
}
render!(|self: PianoHorizontalNotes<'a>|render(|to|Ok({
    let [x0, y0, w, h] = to.area().xywh();
    let target = &mut to.buffer;
    for (x, target_x) in (x0..x0+w).enumerate() {
        for (y, target_y) in (y0..y0+h).enumerate() {
            if y > self.note_hi {
                break
            }
            let source_x = self.time_start + x;
            let source_y = self.note_hi - y;
            // TODO: enable loop rollover:
            //let source_x = (time_start + x) % source.width.max(1);
            //let source_y = (note_hi    - y) % source.height.max(1);
            if source_x < self.source.width && source_y < self.source.height {
                let target_cell = target.get_mut(target_x, target_y);
                if let Some(source_cell) = self.source.get(source_x, source_y) {
                    *target_cell = source_cell.clone();
                }
            }
        }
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

impl PhraseViewMode for PianoHorizontal {
    fn phrase (&self) -> &Arc<RwLock<Option<Arc<RwLock<Phrase>>>>> {
        &self.phrase
    }
    fn time_zoom (&self) -> usize {
        self.time_zoom.load(Ordering::Relaxed)
    }
    fn set_time_zoom (&mut self, time_zoom: usize) {
        self.time_zoom.store(time_zoom, Ordering::Relaxed);
        self.redraw()
    }
    fn time_zoom_lock (&self) -> bool {
        self.time_lock
    }
    fn set_time_zoom_lock (&mut self, time_lock: bool) {
        self.time_lock = time_lock;
        self.redraw()
    }
    /// Determine the required space to render the phrase.
    fn buffer_size (&self, phrase: &Phrase) -> (usize, usize) {
        (phrase.length / self.time_zoom(), 128)
    }
    fn redraw (&mut self) {
        let buffer = if let Some(phrase) = &*self.phrase().read().unwrap() {
            let phrase = phrase.read().unwrap();
            let mut buffer = BigBuffer::from(self.buffer_size(&phrase));
            let note_len = self.note_len.load(Ordering::Relaxed);
            PianoHorizontal::draw_bg(&mut buffer, &phrase, self.time_zoom(), note_len);
            PianoHorizontal::draw_fg(&mut buffer, &phrase, self.time_zoom());
            buffer
        } else {
            Default::default()
        };
        self.buffer = buffer
    }
}

impl std::fmt::Debug for PianoHorizontal {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("PianoHorizontal")
            .field("time_zoom", &self.time_zoom)
            .field("buffer", &format!("{}x{}", self.buffer.width, self.buffer.height))
            .finish()
    }
}

    //fn render_cursor (
        //&self,
        //to: &mut TuiOutput,
        //time_point: usize,
        //time_start: usize,
        //note_point: usize,
        //note_len:   usize,
        //note_hi:    usize,
        //note_lo:    usize,
    //) {
        //let time_zoom = self.time_zoom;
        //let [x0, y0, w, h] = to.area().xywh();
        //let style = Some(Style::default().fg(Color::Rgb(0,255,0)));
        //for (y, note) in (note_lo..=note_hi).rev().enumerate() {
            //if note == note_point {
                //for x in 0..w {
                    //let time_1 = time_start + x as usize * time_zoom;
                    //let time_2 = time_1 + time_zoom;
                    //if time_1 <= time_point && time_point < time_2 {
                        //to.blit(&"█", x0 + x as u16, y0 + y as u16, style);
                        //let tail = note_len as u16 / time_zoom as u16;
                        //for x_tail in (x0 + x + 1)..(x0 + x + tail) {
                            //to.blit(&"▂", x_tail, y0 + y as u16, style);
                        //}
                        //break
                    //}
                //}
                //break
            //}
        //}
    //}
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
