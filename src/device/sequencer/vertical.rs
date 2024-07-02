use crate::core::*;
use super::*;

pub fn draw (
    s: &Sequencer,
    buf: &mut Buffer,
    mut area: Rect,
) -> Usually<Rect> {
    area.x = area.x + 13;
    keys(s, buf, area, 0);
    steps(s, buf, area, 0);
    playhead(s, buf, area.x, area.y);
    Ok(area)
}

pub fn steps (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: usize) {
    if s.sequence.is_none() {
        return
    }
    let ppq = s.timebase.ppq() as usize;
    let bg = Style::default();
    let bw = bg.dim();
    let wh = bg.white();
    let Rect { x, y, .. } = area;
    for step in s.time_start..s.time_start+area.height as usize {
        let y = y - (s.time_start + step / 2) as u16;
        let step = step as usize;
        //buf.set_string(x + 5, y, &" ".repeat(32.max(note1-s.note_start)as usize), bg);
        if step % s.time_zoom == 0 {
            buf.set_string(x + 2, y, &format!("{:2} ", step + 1), Style::default());
        }
        for k in s.note_start..s.note_start+area.width as usize {
            let key = ::midly::num::u7::from_int_lossy(k as u8);
            if step % 2 == 0 {
                let (a, b, c) = (
                    (step + 0) as usize * ppq / s.time_zoom as usize,
                    (step + 1) as usize * ppq / s.time_zoom as usize,
                    (step + 2) as usize * ppq / s.time_zoom as usize,
                );
                let phrase = &s.phrases[s.sequence.unwrap()];
                let (character, style) = match (
                    phrase.contains_note_on(key, a, b),
                    phrase.contains_note_on(key, b, c),
                ) {
                    (true, true)   => ("█", wh),
                    (true, false)  => ("▀", wh),
                    (false, true)  => ("▄", wh),
                    (false, false) => ("·", bw),
                };
                character.blit(buf, x + (5 + k - s.note_start) as u16, y, Some(style));
            }
        }
        if beat == step as usize {
            buf.set_string(x + 4, y, if beat % 2 == 0 { "▀" } else { "▄" }, Style::default().yellow());
            for key in s.note_start..s.note_start+area.width as usize {
                let _color = if s.notes_on[key as usize] {
                    Style::default().red()
                } else {
                    KEY_STYLE[key as usize % 12]
                };
            }
        }
    }
}

pub fn playhead (s: &Sequencer, buf: &mut Buffer, x: u16, y: u16) {
    let x = x + 5 + s.note_cursor as u16;
    let y = y + s.time_cursor as u16 / 2;
    let c = if s.time_cursor % 2 == 0 { "▀" } else { "▄" };
    buf.set_string(x, y, c, Style::default());
}

pub fn keys (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: usize) {
    let ppq = s.timebase.ppq() as usize;
    let Rect { x, y, .. } = area;
    for key in s.note_start..s.note_start+area.width as usize {
        let x = x + (5 + key - s.note_start) as u16;
        if key % 12 == 0 {
            let octave = format!("C{}", (key / 12) as i8 - 4);
            buf.set_string(x, y, &octave, Style::default());
        }
        let mut color = KEY_STYLE[key as usize % 12];
        let mut is_on = s.notes_on[key as usize];
        let step = beat;
        let (a, b, c) = (
            (step + 0) as usize * ppq / s.time_zoom as usize,
            (step + 1) as usize * ppq / s.time_zoom as usize,
            (step + 2) as usize * ppq / s.time_zoom as usize,
        );
        let key = ::midly::num::u7::from(key as u8);
        let phrase = &s.phrases[s.sequence.unwrap()];
        is_on = is_on || phrase.contains_note_on(key, a, b);
        is_on = is_on || phrase.contains_note_on(key, b, c);
        if is_on {
            color = Style::default().red();
        }
        buf.set_string(x, y - 1, &format!("▄"), color);
    }
}
