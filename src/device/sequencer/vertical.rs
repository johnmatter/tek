use crate::core::*;
use super::*;

pub fn draw (
    s: &Sequencer,
    buf: &mut Buffer,
    mut area: Rect,
    beat: usize
) -> Usually<Rect> {
    area.x = area.x + 13;
    let Rect { x, y, .. } = area;
    keys(s, buf, area, beat);
    steps(s, buf, area, beat);
    let height = (s.time_axis.1-s.time_axis.0)/2;
    footer(s, buf, x, y, height);
    playhead(s, buf, x, y);
    Ok(Rect { x, y, width: area.width, height: height + 3 })
}

pub fn steps (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: usize) {
    if s.sequence.is_none() {
        return
    }
    let ppq = s.timebase.ppq() as u32;
    let bg = Style::default();
    let bw = bg.dim();
    let wh = bg.white();
    let Rect { x, y, .. } = area;
    let (time0, time1) = s.time_axis;
    let (note0, note1) = s.note_axis;
    for step in time0..time1 {
        let y = y - time0 + step / 2;
        let step = step as usize;
        //buf.set_string(x + 5, y, &" ".repeat(32.max(note1-note0)as usize), bg);
        if step % s.resolution == 0 {
            buf.set_string(x + 2, y, &format!("{:2} ", step + 1), Style::default());
        }
        for k in note0..note1 {
            let key = ::midly::num::u7::from_int_lossy(k as u8);
            if step % 2 == 0 {
                let (a, b, c) = (
                    (step + 0) as u32 * ppq / s.resolution as u32,
                    (step + 1) as u32 * ppq / s.resolution as u32,
                    (step + 2) as u32 * ppq / s.resolution as u32,
                );
                let (character, style) = match (
                    contains_note_on(&s.phrases[s.sequence.unwrap()], key, a, b),
                    contains_note_on(&s.phrases[s.sequence.unwrap()], key, b, c),
                ) {
                    (true, true)   => ("█", wh),
                    (true, false)  => ("▀", wh),
                    (false, true)  => ("▄", wh),
                    (false, false) => ("·", bw),
                };
                buf.set_string(x + 5 + k - note0, y, character, style);
            }
        }
        if beat % s.steps == step as usize {
            buf.set_string(x + 4, y, if beat % 2 == 0 { "▀" } else { "▄" }, Style::default().yellow());
            for key in note0..note1 {
                let _color = if s.notes_on[key as usize] {
                    Style::default().red()
                } else {
                    KEY_STYLE[key as usize % 12]
                };
            }
        }
    }
}

pub fn footer (s: &Sequencer, buf: &mut Buffer, x: u16, y: u16, height: u16) {
    buf.set_string(x + 2, y + height + 1, format!(
        "Q 1/{} | N {} ({}-{}) | T {} ({}-{})",
        4 * s.resolution,
        s.note_axis.0 + s.note_cursor,
        s.note_axis.0,
        s.note_axis.1 - 1,
        s.time_axis.0 + s.time_cursor + 1,
        s.time_axis.0 + 1,
        s.time_axis.1,
    ), Style::default().dim());
}

pub fn playhead (s: &Sequencer, buf: &mut Buffer, x: u16, y: u16) {
    buf.set_string(
        x + 5 + s.note_cursor,
        y + s.time_cursor / 2,
        if s.time_cursor % 2 == 0 { "▀" } else { "▄" },
        Style::default()
    );
}

pub fn keys (s: &Sequencer, buf: &mut Buffer, area: Rect, beat: usize) {
    let ppq = s.timebase.ppq() as u32;
    let Rect { x, y, .. } = area;
    let (note0, note1) = s.note_axis;
    for key in note0..note1 {
        let x = x + 5 + key - note0;
        if key % 12 == 0 {
            let octave = format!("C{}", (key / 12) as i8 - 4);
            buf.set_string(x, y, &octave, Style::default());
        }
        let mut color = KEY_STYLE[key as usize % 12];
        let mut is_on = s.notes_on[key as usize];
        let step = beat % s.steps;
        let (a, b, c) = (
            (step + 0) as u32 * ppq / s.resolution as u32,
            (step + 1) as u32 * ppq / s.resolution as u32,
            (step + 2) as u32 * ppq / s.resolution as u32,
        );
        let key = ::midly::num::u7::from(key as u8);
        is_on = is_on || contains_note_on(&s.phrases[s.sequence.unwrap()], key, a, b);
        is_on = is_on || contains_note_on(&s.phrases[s.sequence.unwrap()], key, b, c);
        if is_on {
            color = Style::default().red();
        }
        buf.set_string(x, y - 1, &format!("▄"), color);
    }
}
