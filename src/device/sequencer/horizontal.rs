use crate::prelude::*;
use super::*;

pub fn draw (
    s: &Sequencer,
    buf: &mut Buffer,
    mut area: Rect,
    beat: usize
) -> Usually<Rect> {
    area.x = area.x + 13;
    let Rect { x, y, width, .. } = area;
    keys(s, buf, area)?;
    timer(s, buf, x, y, beat);
    let height = 32.max(s.note_axis.1 - s.note_axis.0) / 2;
    lanes(s, buf, x, y, width);
    cursor(s, buf, x, y, Style::default().green().not_dim());
    footer(s, buf, x, y, width, height);
    Ok(Rect {
        x:      x - 13,
        y:      y,
        width:  s.time_axis.1 - s.time_axis.0 + 19,
        height: height + 3
    })
}

pub fn timer (s: &Sequencer, buf: &mut Buffer, x: u16, y: u16, beat: usize) {
    let bw = Style::default().dim();
    let (time0, time1) = s.time_axis;
    for step in time0..time1 {
        buf.set_string(x + 6 + step, y - 1, &"-", if beat % s.steps == step as usize {
            Style::default().yellow().bold().not_dim()
        } else {
            Style::default()
        });
    }
}

pub fn keys (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let bw = Style::default().dim();
    let Rect { x, y, width, height } = area;
    let (note0, note1) = s.note_axis;
    let (time0, time1) = s.time_axis;
    let h = 32.max(height.saturating_sub(2)*2)/2;
    for i in 0..h {
        let y = y + i;
        buf.set_string(x + 1, y, KEYS_VERTICAL[(i % 6) as usize], bw);
        buf.set_string(x + 2, y, "█", bw);
        buf.set_string(x + 5, y, &"·".repeat(width.saturating_sub(6) as usize), bw.black());
        //buf.set_string(x + 3, y, &format!("{i}"), Style::default());
        if i % 6 == 0 {
            let octave = format!("C{}", ((note1 - i) / 6) as i8 - 4);
            buf.set_string(x + 3, y, &octave, Style::default());
        }
    }
    Ok(area)
}

pub fn lanes (s: &Sequencer, buf: &mut Buffer, x: u16, y: u16, width: u16) {
    let bg = Style::default();
    let bw = bg.dim();
    let wh = bg.white();
    let ppq = s.timebase.ppq() as u32;
    let (time0, time1) = s.time_axis;
    let (note0, note1) = s.note_axis;
    let notes = &s.sequences[s.sequence].notes;
    for step in time0..time1 {
        let (a, b) = (
            (step + 0) as u32 * ppq / s.resolution as u32,
            (step + 1) as u32 * ppq / s.resolution as u32,
        );
        if step % s.resolution as u16 == 0 {
            buf.set_string(x + 5 + step, y - 1, &format!("{}", step + 1), Style::default());
        }
        let h = (note1 - note0)/2;
        for k in 0..h {
            let (character, style) = match (
                contains_note_on(&s.sequences[s.sequence],
                    ::midly::num::u7::from_int_lossy((note0 + k * 2 + 0) as u8),
                    a, b),
                contains_note_on(&s.sequences[s.sequence],
                    ::midly::num::u7::from_int_lossy((note0 + k * 2 + 1) as u8),
                    a, b),
            ) {
              (true, true)   => ("█", wh),
              (true, false)  => ("▀", wh),
              (false, true)  => ("▄", wh),
              (false, false) => ("·", bw),
            };
            //let (character, style) = ("▄", bg);
            buf.set_string(x + 5 + step, y + h - k, character, style);
        }
        //for (_, (_, events)) in notes.range(time_start..time_end).enumerate() {
            //if events.len() > 0 {
                //buf.set_string(x + 6 + step as u16, y, "█", wh);
            //}
        //}
    }
}

pub fn cursor (s: &Sequencer, buf: &mut Buffer, x: u16, y: u16, style: Style) {
    buf.set_string(
        x + 5 + s.time_cursor,
        y + s.note_cursor / 2,
        if s.note_cursor % 2 == 0 { "▀" } else { "▄" },
        style
    );
}

pub fn footer (s: &Sequencer, buf: &mut Buffer, mut x: u16, y: u16, width: u16, height: u16) {
    let bw = Style::default().dim();
    let bg = Style::default();
    let (note0, note1) = s.note_axis;
    buf.set_string(x, y + height, format!("├{}┤", "-".repeat((width - 2).into())),
        Style::default().dim());
    buf.set_string(x, y + height + 2, format!("├{}┤", "-".repeat((width - 2).into())),
        Style::default().dim());
    x = x + 2;
    {
        for (i, [letter, title, value]) in [
            ["S", &format!("ync"),  &format!("<4/4>")],
            ["Q", &format!("uant"), &format!("<1/{}>", 4 * s.resolution)],
            ["N", &format!("ote"),  &format!("{} ({}-{})",
                s.note_axis.0 + s.note_cursor,
                s.note_axis.0,
                s.note_axis.1 - 1)],
            ["T", &format!("ime"),  &format!("{} ({}-{})",
                s.time_axis.0 + s.time_cursor + 1,
                s.time_axis.0 + 1,
                s.time_axis.1)],
        ].iter().enumerate() {
            buf.set_string(x, y + height + 1, letter, Style::default().bold().yellow().dim());
            x = x + 1;
            buf.set_string(x, y + height + 1, &title, Style::default().bold().dim());
            x = x + title.len() as u16 + 1;
            buf.set_string(x, y + height + 1, &value, Style::default().not_dim());
            x = x + value.len() as u16;
            buf.set_string(x, y + height + 1, "  ", Style::default().dim());
            x = x + 2;
        }
    }
}
