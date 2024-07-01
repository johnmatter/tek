use crate::core::*;
use super::*;

pub fn draw (
    buf:      &mut Buffer,
    area:     Rect,
    phrase:   Option<&Phrase>,
    ppq:      usize,
    time:     usize,
    time0:    usize,
    timeZ:    usize,
    note:     usize,
    note0:    usize,
    style:    Option<Style>,
) -> Usually<Rect> {
    let now   = 0;
    let notes = &[];
    keys(buf, area, note0, notes)?;
    timer(buf, area, time0, now);
    if let Some(phrase) = phrase {
        lanes(buf, area, phrase, ppq, timeZ, time0, note0);
    }
    let style = style.unwrap_or_else(||{Style::default().green().not_dim()});
    cursor(buf, area, style, time, note);
    //footer(buf, area, note0, note, time0, time, timeZ);
    Ok(area)
}

pub fn timer (
    buf:   &mut Buffer,
    area:  Rect,
    time0: usize,
    now:   usize
) {
    let x = area.x + 5;
    for step in time0..(time0+area.width as usize).saturating_sub(5) {
        buf.set_string(x + step as u16, area.y, &"-", if step == now {
            Style::default().yellow().bold().not_dim()
        } else {
            Style::default()
        });
    }
}

pub fn keys (
    buf:   &mut Buffer,
    area:  Rect,
    note0: usize,
    notes: &[bool],
) -> Usually<Rect> {
    let bw = Style::default().dim();
    let Rect { x, y, width, height } = area;
    let h = height.saturating_sub(2);
    for i in 0..h {
        let y = y + i + 1;
        let key = KEYS_VERTICAL[(i % 6) as usize];
        key.blit(buf, x + 1, y, Some(bw));
        "█".blit(buf, x + 2, y, Some(bw));
        "|---".repeat(width.saturating_sub(6) as usize).blit(buf, x + 5, y, Some(bw.black()));
        //buf.set_string(x + 3, y, &format!("{i}"), Style::default());
        if i % 6 == 0 {
            let octave = format!("C{}", ((note0 - i as usize) / 6) as i8 - 4);
            buf.set_string(x + 3, y, &octave, Style::default());
        }
    }
    Ok(area)
}

pub fn lanes (
    buf:       &mut Buffer,
    area:      Rect,
    phrase:    &Phrase,
    ppq:       usize,
    time_zoom: usize,
    time0:     usize,
    note0:     usize,
) {
    let Rect { x, y, width, height } = area;
    let time1    = time0 + width  as usize;
    let note1    = note0 + height as usize;
    let bg       = Style::default();
    let (bw, wh) = (bg.dim(), bg.white());
    for step in time0..time1 {
        let x = x as usize + 5 + step;
        let (a, b) = ((step + 0) * ppq / time_zoom, (step + 1) * ppq / time_zoom,);
        if step % 4 == 0 {
            "|".blit(buf, x as u16, y, Some(Style::default().dim()));
        }
        if step % (time_zoom * 4) == 0 {
            format!("{}", step / time_zoom / 4 + 1)
                .blit(buf, x as u16, y, Some(Style::default().bold().not_dim()));
        }
        let h = ((note1-note0)/2).saturating_sub(y as usize);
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
            let y = y as usize + k;
            character.blit(buf, x as u16, y as u16, Some(style));
        }
    }
}

pub fn cursor (
    buf:   &mut Buffer,
    area:  Rect,
    style: Style,
    time:  usize,
    note:  usize
) {
    let x = area.x + 5 + time as u16;
    let y = area.y + 1 + note as u16 / 2;
    let c = if note % 2 == 0 { "▀" } else { "▄" };
    c.blit(buf, x, y, Some(style));
}

pub fn footer (
    buf:   &mut Buffer,
    area:  Rect,
    note0: usize,
    note:  usize,
    time0: usize,
    time:  usize,
    timeZ: usize,
) {
    let Rect { mut x, y, width, height } = area;
    buf.set_string(x, y + height, format!("├{}┤", "-".repeat((width - 2).into())),
        Style::default().dim());
    buf.set_string(x, y + height + 2, format!("├{}┤", "-".repeat((width - 2).into())),
        Style::default().dim());
    x = x + 2;
    {
        for (_, [letter, title, value]) in [
            ["S", &format!("ync"),  &format!("<4/4>")],
            ["Q", &format!("uant"), &format!("<1/{}>", 4 * timeZ)],
            ["N", &format!("ote"),  &format!("{} ({}-{})", note0 + note, note0, "X")],
            ["T", &format!("ime"),  &format!("{} ({}-{})", time0 + time, time0 + 1, "X")],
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
