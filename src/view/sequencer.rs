use crate::{core::*,model::*};

#[derive(Debug, Clone)]
pub enum SequencerMode { Tiny, Compact, Horizontal, Vertical, }

pub struct SequencerView<'a> {
    pub focused:     bool,
    /// Displayed phrase
    pub phrase:      Option<&'a Phrase>,
    /// Resolution of MIDI sequence
    pub ppq:         usize,
    /// Range of notes to display
    pub note_start:  usize,
    /// Position of cursor within note range
    pub note_cursor: usize,
    /// PPQ per display unit
    pub time_zoom:   usize,
    /// Range of time steps to display
    pub time_start:  usize,
    /// Position of cursor within time range
    pub time_cursor: usize,
    /// Current time
    pub now:         usize,

    /// Highlight input keys
    pub notes_in:  &'a [bool; 128],
    /// Highlight output keys
    pub notes_out: &'a [bool; 128],
}

impl<'a> SequencerView<'a> {
    pub fn new (app: &'a App) -> Self {
        let track  = match app.track_cursor {
            0 => None,
            _ => app.tracks.get(app.track_cursor - 1)
        };
        let phrase = app.phrase();
        Self {
            phrase,
            focused:     app.section == AppSection::Sequencer,
            ppq:         app.timebase.ppq() as usize,
            now:         app.timebase.frame_to_pulse(app.playhead as f64) as usize,
            time_cursor: app.time_cursor,
            time_start:  app.time_start,
            time_zoom:   app.time_zoom,
            note_cursor: app.note_cursor,
            note_start:  app.note_start,
            notes_in:    if let Some(track) = track { &track.notes_in } else { &[false;128] },
            notes_out:   if let Some(track) = track { &track.notes_out } else { &[false;128] },
        }
    }
}

impl<'a> Render for SequencerView<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let bg = if self.focused { Color::Rgb(20, 45, 5) } else { Color::Reset };
        fill_bg(buf, area, bg);
        self.horizontal_draw(buf, area)?;
        Ok(area)
    }
}

impl<'a> SequencerView<'a> {
    fn style_focus (&self) -> Option<Style> {
        Some(if self.focused {
            Style::default().green().not_dim()
        } else {
            Style::default().green().dim()
        })
    }
}

impl<'a> SequencerView<'a> {
    fn horizontal_draw (&self, buf: &mut Buffer, area: Rect) -> Usually<()> {
        self.horizontal_keys(buf, area)?;
        self.horizontal_quant(buf, area);
        if let Some(phrase) = self.phrase {
            self.horizontal_timer(buf, area, phrase);
            self.horizontal_lanes(buf, area, phrase);
        }
        self.horizontal_cursor(buf, area);
        Ok(())
    }

    fn horizontal_quant (&self, buf: &mut Buffer, area: Rect) {
        let quant = ppq_to_name(self.time_zoom);
        let quant_x = area.x + area.width - 1 - quant.len() as u16;
        let quant_y = area.y + area.height - 2;
        quant.blit(buf, quant_x, quant_y, self.style_focus());
    }

    fn horizontal_cursor (&self, buf: &mut Buffer, area: Rect) {
        let (time, note) = (self.time_cursor, self.note_cursor);
        let x = area.x + 5 + time as u16;
        let y = area.y + 1 + note as u16 / 2;
        let c = if note % 2 == 0 { "▀" } else { "▄" };
        c.blit(buf, x, y, self.style_focus());
    }

    fn horizontal_timer (&self, buf: &mut Buffer, area: Rect, phrase: &Phrase) {
        let (time0, time_z, now) =
            (self.time_start, self.time_zoom, self.now % phrase.length);
        let Rect { x, width, .. } = area;
        let offset = 5;
        for x in x+offset..x+width-offset {
            let step = (time0 + (x-offset) as usize) * time_z;
            let next_step = (time0 + (x-offset) as usize + 1) * time_z;
            let style = if step <= now && now < next_step {
                Style::default().yellow().bold().not_dim()
            } else {
                Style::default()
            };
            "-".blit(buf, x, area.y, Some(style))
        }
    }

    fn horizontal_keys (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let (note0, notes_in, notes_out) = (self.note_start, self.notes_in, self.notes_out);
        let dim    = Style::default().not_dim();
        let red    = Style::default().red();
        let yellow = Style::default().yellow();
        let green  = Style::default().green();

        let mut cell_bg = Cell::default();
        cell_bg.set_char('░');
        cell_bg.set_style(dim.black());

        let mut cell_full = Cell::default();
        cell_full.set_char('█');
        cell_full.set_style(dim);

        let mut cell_hi = Cell::default();
        cell_hi.set_char('▀');
        cell_hi.set_style(dim);

        let mut cell_lo = Cell::default();
        cell_lo.set_char('▄');
        cell_lo.set_style(dim);

        let cell_keys = [&cell_lo, &cell_lo, &cell_full, &cell_hi, &cell_hi, &cell_hi];

        let Rect { x, y, width, height } = area;
        let height = height.min(128);
        let h = height.saturating_sub(3);
        let index_to_color = |index: usize, default: Color|
            if notes_in[index] && notes_out[index] {
                Color::Yellow
            } else if notes_in[index] {
                Color::Red
            } else if notes_out[index] {
                Color::Green
            } else {
                default
            };

        for index in 0..h {
            let y = y + h - index;
            match index % 6 {
                0 => {
                    let key1 = buf.get_mut(x + 1, y);
                    *key1 = cell_lo.clone();
                    key1.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key1.set_bg(index_to_color(index as usize * 2 + 1, Color::Black));
                    let key2 = buf.get_mut(x + 2, y);
                    *key2 = cell_lo.clone();
                    key2.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key2.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                },
                1 => {
                    let key1 = buf.get_mut(x + 1, y);
                    *key1 = cell_lo.clone();
                    key1.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key1.set_bg(index_to_color(index as usize * 2 + 1, Color::Black));
                    let key2 = buf.get_mut(x + 2, y);
                    *key2 = cell_lo.clone();
                    key2.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key2.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                },
                2 => {
                    let key1 = buf.get_mut(x + 1, y);
                    *key1 = cell_lo.clone();
                    key1.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key1.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                    let key2 = buf.get_mut(x + 2, y);
                    *key2 = cell_lo.clone();
                    key2.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key2.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                },
                3 => {
                    let key1 = buf.get_mut(x + 1, y);
                    *key1 = cell_lo.clone();
                    key1.set_fg(index_to_color(index as usize * 2,     Color::Black));
                    key1.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                    let key2 = buf.get_mut(x + 2, y);
                    *key2 = cell_lo.clone();
                    key2.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key2.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                },
                4 => {
                    let key1 = buf.get_mut(x + 1, y);
                    *key1 = cell_lo.clone();
                    key1.set_fg(index_to_color(index as usize * 2,     Color::Black));
                    key1.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                    let key2 = buf.get_mut(x + 2, y);
                    *key2 = cell_lo.clone();
                    key2.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key2.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                },
                5 => {
                    let key1 = buf.get_mut(x + 1, y);
                    *key1 = cell_lo.clone();
                    key1.set_fg(index_to_color(index as usize * 2,     Color::Black));
                    key1.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                    let key2 = buf.get_mut(x + 2, y);
                    *key2 = cell_lo.clone();
                    key2.set_fg(index_to_color(index as usize * 2,     Color::White));
                    key2.set_bg(index_to_color(index as usize * 2 + 1, Color::White));
                },
                _ => { unreachable!(); }
            }
            for x in x+5..x+width-1 {
                *buf.get_mut(x, y) = cell_bg.clone();
            }
            let note_a = note0 + (index * 2) as usize;
            if note_a % 12 == 0 {
                let octave = format!("C{}", (note_a / 12) as i8 - 2);
                octave.blit(buf, x + 3, y, None);
                continue
            }
            let note_b = note0 + (index * 2) as usize;
            if note_b % 12 == 0 {
                let octave = format!("C{}", (note_b / 12) as i8 - 2);
                octave.blit(buf, x + 3, y, None);
                continue
            }
        }
        Ok(area)
    }

    fn horizontal_lanes (&self, buf: &mut Buffer, area: Rect, phrase: &Phrase) {
        let (ppq, time_z, time0, note0) =
            (self.ppq, self.time_zoom, self.time_start, self.note_start);
        let bg = Style::default();
        let (bw, wh) = (bg.dim(), bg.white().not_dim());

        let Rect { x, y, width, height } = area;

        let offset   = 5;
        let phrase_area = Rect {
            x: x + offset, y, width: width - offset, height: height - 2
        };

        let mut cell_bg = Cell::default();
        cell_bg.set_char('·');
        cell_bg.set_style(bw);

        let mut cell_bg_tick = Cell::default();
        cell_bg_tick.set_char('|');
        cell_bg_tick.set_style(bw);

        let mut cell_a = Cell::default();
        cell_a.set_char('▄');
        cell_a.set_style(wh);

        let mut cell_b = Cell::default();
        cell_b.set_char('▀');
        cell_b.set_style(wh);

        let mut cell_ab = Cell::default();
        cell_ab.set_char('█');
        cell_ab.set_style(wh);

        let mut steps = vec![];
        for x in phrase_area.x .. phrase_area.x + phrase_area.width {
            let step = (time0 + (x-offset) as usize) * time_z;
            let next_step = (1 + time0 + (x-offset) as usize) * time_z;
            if step > phrase.length {
                break
            }
            steps.push((x, step, next_step));
            let cell = if step % ppq == 0 {
                &cell_bg_tick
            } else {
                &cell_bg
            };
            for y in phrase_area.y .. phrase_area.y + phrase_area.height {
                if y == phrase_area.y {
                    if step % (4 * ppq) == 0 {
                        format!("{}", 1 + step / (4 * ppq)).blit(buf, x, y, None);
                    } else if step % ppq == 0 {
                        *buf.get_mut(x, y) = cell.clone();
                    }
                } else {
                    *buf.get_mut(x, y) = cell.clone();
                }
            }
        }

        for index in 0..height-2 {
            let note_a = note0 + index as usize * 2;
            let note_b = note0 + index as usize * 2 + 1;
            for (x, step, next_step) in steps.iter() {
                let (a, b) = (
                    phrase.contains_note_on(u7::from_int_lossy(note_a as u8), *step, *next_step),
                    phrase.contains_note_on(u7::from_int_lossy(note_b as u8), *step, *next_step),
                );
                let cell = if a && b {
                    &cell_ab
                } else if a {
                    &cell_a
                } else if b {
                    &cell_b
                } else {
                    continue
                };
                let y = y + height.saturating_sub(index+2) as u16;
                *buf.get_mut(*x, y) = cell.clone()
            }
        }
    }
}

    //pub fn footer (
        //buf:    &mut Buffer,
        //area:   Rect,
        //note0:  usize,
        //note:   usize,
        //time0:  usize,
        //time:   usize,
        //time_z: usize,
    //) {
        //let Rect { mut x, y, width, height } = area;
        //buf.set_string(x, y + height, format!("├{}┤", "-".repeat((width - 2).into())),
            //Style::default().dim());
        //buf.set_string(x, y + height + 2, format!("├{}┤", "-".repeat((width - 2).into())),
            //Style::default().dim());
        //x = x + 2;
        //{
            //for (_, [letter, title, value]) in [
                //["S", &format!("ync"),  &format!("<4/4>")],
                //["Q", &format!("uant"), &format!("<1/{}>", 4 * time_z)],
                //["N", &format!("ote"),  &format!("{} ({}-{})", note0 + note, note0, "X")],
                //["T", &format!("ime"),  &format!("{} ({}-{})", time0 + time, time0 + 1, "X")],
            //].iter().enumerate() {
                //buf.set_string(x, y + height + 1, letter, Style::default().bold().yellow().dim());
                //x = x + 1;
                //buf.set_string(x, y + height + 1, &title, Style::default().bold().dim());
                //x = x + title.len() as u16 + 1;
                //buf.set_string(x, y + height + 1, &value, Style::default().not_dim());
                //x = x + value.len() as u16;
                //buf.set_string(x, y + height + 1, "  ", Style::default().dim());
                //x = x + 2;
            //}
        //}
    //}

//mod vertical {
    //use super::*;

    //pub fn draw (
        //s: &Sequencer,
        //buf: &mut Buffer,
        //mut area: Rect,
    //) -> Usually<Rect> {
        //area.x = area.x + 13;
        //keys(s, buf, area, 0);
        //steps(s, buf, area, 0);
        //playhead(s, buf, area.x, area.y);
        //Ok(area)
    //}

    //pub fn steps (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: usize) {
        //if s.sequence.is_none() {
            //return
        //}
        //let ppq = s.timebase.ppq() as usize;
        //let bg = Style::default();
        //let bw = bg.dim();
        //let wh = bg.white();
        //let Rect { x, y, .. } = area;
        //for step in s.time_start..s.time_start+area.height as usize {
            //let y = y - (s.time_start + step / 2) as u16;
            //let step = step as usize;
            ////buf.set_string(x + 5, y, &" ".repeat(32.max(note1-s.note_start)as usize), bg);
            //if step % s.time_zoom == 0 {
                //buf.set_string(x + 2, y, &format!("{:2} ", step + 1), Style::default());
            //}
            //for k in s.note_start..s.note_start+area.width as usize {
                //let key = ::midly::num::u7::from_int_lossy(k as u8);
                //if step % 2 == 0 {
                    //let (a, b, c) = (
                        //(step + 0) as usize * ppq / s.time_zoom as usize,
                        //(step + 1) as usize * ppq / s.time_zoom as usize,
                        //(step + 2) as usize * ppq / s.time_zoom as usize,
                    //);
                    //let phrase = &s.phrases[s.sequence.unwrap()];
                    //let (character, style) = match (
                        //phrase.contains_note_on(key, a, b),
                        //phrase.contains_note_on(key, b, c),
                    //) {
                        //(true, true)   => ("█", wh),
                        //(true, false)  => ("▀", wh),
                        //(false, true)  => ("▄", wh),
                        //(false, false) => ("·", bw),
                    //};
                    //character.blit(buf, x + (5 + k - s.note_start) as u16, y, Some(style));
                //}
            //}
            //if beat == step as usize {
                //buf.set_string(x + 4, y, if beat % 2 == 0 { "▀" } else { "▄" }, Style::default().yellow());
                //for key in s.note_start..s.note_start+area.width as usize {
                    //let _color = if s.notes_on[key as usize] {
                        //Style::default().red()
                    //} else {
                        //KEY_STYLE[key as usize % 12]
                    //};
                //}
            //}
        //}
    //}

    //pub fn playhead (s: &Sequencer, buf: &mut Buffer, x: u16, y: u16) {
        //let x = x + 5 + s.note_cursor as u16;
        //let y = y + s.time_cursor as u16 / 2;
        //let c = if s.time_cursor % 2 == 0 { "▀" } else { "▄" };
        //buf.set_string(x, y, c, Style::default());
    //}

//pub const KEY_WHITE: Style = Style {
    //fg: Some(Color::Gray),
    //bg: None,
    //underline_color: None,
    //add_modifier: ::ratatui::style::Modifier::empty(),
    //sub_modifier: ::ratatui::style::Modifier::empty(),
//};

//pub const KEY_BLACK: Style = Style {
    //fg: Some(Color::Black),
    //bg: None,
    //underline_color: None,
    //add_modifier: ::ratatui::style::Modifier::empty(),
    //sub_modifier: ::ratatui::style::Modifier::empty(),
//};

//pub const KEY_STYLE: [Style;12] = [
    //KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE,
    //KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE,
//];

    //pub fn keys (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: usize) {
        //let ppq = s.timebase.ppq() as usize;
        //let Rect { x, y, .. } = area;
        //for key in s.note_start..s.note_start+area.width as usize {
            //let x = x + (5 + key - s.note_start) as u16;
            //if key % 12 == 0 {
                //let octave = format!("C{}", (key / 12) as i8 - 4);
                //buf.set_string(x, y, &octave, Style::default());
            //}
            //let mut color = KEY_STYLE[key as usize % 12];
            //let mut is_on = s.notes_on[key as usize];
            //let step = beat;
            //let (a, b, c) = (
                //(step + 0) as usize * ppq / s.time_zoom as usize,
                //(step + 1) as usize * ppq / s.time_zoom as usize,
                //(step + 2) as usize * ppq / s.time_zoom as usize,
            //);
            //let key = ::midly::num::u7::from(key as u8);
            //let phrase = &s.phrases[s.sequence.unwrap()];
            //is_on = is_on || phrase.contains_note_on(key, a, b);
            //is_on = is_on || phrase.contains_note_on(key, b, c);
            //if is_on {
                //color = Style::default().red();
            //}
            //buf.set_string(x, y - 1, &format!("▄"), color);
        //}
    //}

////pub fn render (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    ////let Rect { x, y, width, height } = area;
    ////let header = draw_header(s, buf, area)?;
    ////let piano  = match s.view {
        ////SequencerMode::Tiny     => Rect { x, y, width, height: 0 },
        ////SequencerMode::Compact  => Rect { x, y, width, height: 0 },
        ////SequencerMode::Vertical => self::vertical::draw(s, buf, Rect {
            ////x, y: y + header.height, width, height,
        ////})?,
        ////SequencerMode::Horizontal => self::horizontal::draw(
            ////buf,
            ////Rect { x, y: y + header.height, width, height, },
            ////s.phrase(),
            ////s.timebase.ppq() as usize,
            ////s.time_cursor,
            ////s.time_start,
            ////s.time_zoom,
            ////s.note_cursor,
            ////s.note_start,
            ////None
        ////)?,
    ////};
    ////Ok(draw_box(buf, Rect {
        ////x, y,
        ////width:  header.width.max(piano.width),
        ////height: header.height + piano.height
    ////}))
////}

////pub fn draw_header (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    ////let Rect { x, y, width, .. } = area;
    ////let style = Style::default().gray();
    ////crate::view::TransportView {
        ////timebase: &s.timebase,
        ////playing:  s.playing,
        ////record:   s.recording,
        ////overdub:  s.overdub,
        ////monitor:  s.monitoring,
        ////frame:    0
    ////}.render(buf, area)?;
    ////let separator = format!("├{}┤", "-".repeat((width - 2).into()));
    ////separator.blit(buf, x, y + 2, Some(style.dim()));
    ////let _ = draw_clips(s, buf, area)?;
    ////Ok(Rect { x, y, width, height: 3 })
////}

////pub fn draw_clips (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    ////let Rect { x, y, .. } = area;
    ////let style = Style::default().gray();
    ////for (i, sequence) in s.phrases.iter().enumerate() {
        ////let label = format!("▶ {}", &sequence.name);
        ////label.blit(buf, x + 2, y + 3 + (i as u16)*2, Some(if Some(i) == s.sequence {
            ////match s.playing {
                ////TransportState::Rolling => style.white().bold(),
                ////_ => style.not_dim().bold()
            ////}
        ////} else {
            ////style.dim()
        ////}));
    ////}
    ////Ok(Rect { x, y, width: 14, height: 14 })
////}
//}
