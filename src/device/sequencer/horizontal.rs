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
    keys(buf, area, s.note_axis.1)?;
    timer(buf, x + 6, y - 1, beat, s.steps, s.time_axis.0, s.time_axis.1);
    let height = 32.max(s.note_axis.1 - s.note_axis.0) / 2;
    if let Some(phrase) = s.phrase() {
        lanes(buf, x, y,
            phrase,
            s.timebase.ppq() as u32,
            s.resolution  as u32,
            s.time_axis.0 as u32,
            s.time_axis.1 as u32,
            s.note_axis.0 as u32,
            s.note_axis.1 as u32,
        );
    }
    cursor(buf, x, y, Style::default().green().not_dim(),
        s.time_cursor,
        s.note_cursor
    );
    footer(s, buf, x, y, width, height);
    Ok(Rect {
        x:      x - 13,
        y:      y,
        width:  s.time_axis.1 - s.time_axis.0 + 19,
        height: height + 3
    })
}

pub fn timer (buf: &mut Buffer, x: u16, y: u16, beat: usize, steps: usize, time0: u16, time1: u16) {
    for step in time0..time1 {
        buf.set_string(x + step, y, &"-", if beat % steps == step as usize {
            Style::default().yellow().bold().not_dim()
        } else {
            Style::default()
        });
    }
}

pub fn keys (buf: &mut Buffer, area: Rect, note1: u16) -> Usually<Rect> {
    let bw = Style::default().dim();
    let Rect { x, y, width, height } = area;
    let h = height.saturating_sub(2);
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

pub fn lanes (
    buf:       &mut Buffer,
    x:         u16,
    y:         u16,
    phrase:    &Phrase,
    ppq:       u32,
    time_zoom: u32,
    time0:     u32,
    time1:     u32,
    note0:     u32,
    note1:     u32,
) {
    let bg = Style::default();
    let (bw, wh) = (bg.dim(), bg.white());
    for step in time0..time1 {
        let x = x as u32 + 5 + step;
        let (a, b) = ((step + 0) * ppq / time_zoom, (step + 1) * ppq / time_zoom,);
        if step % 4 == 0 {
            "|".blit(buf, x as u16, y - 1, Some(Style::default().dim()));
        }
        if step % (time_zoom * 4) == 0 {
            format!("{}", step / time_zoom / 4 + 1)
                .blit(buf, x as u16, y - 1, Some(Style::default().bold().not_dim()));
        }
        let h = ((note1-note0)/2).saturating_sub(y as u32);
        for k in 0..h {
            let (character, style) = match (
                contains_note_on(phrase, u7::from_int_lossy((note0 + k * 2 + 0) as u8), a, b),
                contains_note_on(phrase, u7::from_int_lossy((note0 + k * 2 + 1) as u8), a, b),
            ) {
              (true, true)   => ("█", wh),
              (true, false)  => ("▀", wh),
              (false, true)  => ("▄", wh),
              (false, false) => ("·", bw),
            };
            let y = y as u32 + k;
            character.blit(buf, x as u16, y as u16, Some(style));
        }
    }
}

pub fn cursor (buf: &mut Buffer, x: u16, y: u16, style: Style, time_cursor: u16, note_cursor: u16) {
    buf.set_string(
        x + 5 + time_cursor,
        y + note_cursor / 2,
        if note_cursor % 2 == 0 { "▀" } else { "▄" },
        style
    );
}

pub fn footer (s: &Sequencer, buf: &mut Buffer, mut x: u16, y: u16, width: u16, height: u16) {
    buf.set_string(x, y + height, format!("├{}┤", "-".repeat((width - 2).into())),
        Style::default().dim());
    buf.set_string(x, y + height + 2, format!("├{}┤", "-".repeat((width - 2).into())),
        Style::default().dim());
    x = x + 2;
    {
        for (_, [letter, title, value]) in [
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
