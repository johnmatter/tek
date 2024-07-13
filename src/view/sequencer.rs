use crate::{core::*,model::*,view::*};

render!(Sequencer |self, buf, area| {
    fill_bg(buf, area, Nord::bg_lo(self.focused, self.entered));
    self.horizontal_draw(buf, area)?;
    if self.focused && self.entered {
        Corners(Style::default().green().not_dim()).draw(buf, area)?;
    }
    Ok(area)
});

impl Sequencer {
    fn style_focus (&self) -> Option<Style> {
        Some(if self.focused {
            Style::default().green().not_dim()
        } else {
            Style::default().green().dim()
        })
    }
    fn style_timer_step (now: usize, step: usize, next_step: usize) -> Style {
        if step <= now && now < next_step {
            Style::default().yellow().bold().not_dim()
        } else {
            Style::default()
        }
    }
    fn index_to_color (&self, index: u16, default: Color) -> Color {
        let index = index as usize;
        if self.keys_in[index] && self.keys_out[index] {
            Color::Yellow
        } else if self.keys_in[index] {
            Color::Red
        } else if self.keys_out[index] {
            Color::Green
        } else {
            default
        }
    }
}

/// Horizontal sequencer
impl Sequencer {

    const H_KEYS_OFFSET: u16 = 5;

    fn horizontal_draw (&self, buf: &mut Buffer, area: Rect) -> Usually<()> {
        self.horizontal_keys(buf, area)?;
        if let Some(ref phrase) = self.phrase {
            self.horizontal_timer(buf, area, phrase)?;
        }
        self.horizontal_notes(buf, area)?;
        self.horizontal_cursor(buf, area)?;
        self.horizontal_quant(buf, area)?;
        Ok(())
    }

    fn horizontal_notes (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let area = Rect {
            x:      area.x + Self::H_KEYS_OFFSET,
            y:      area.y + 1,
            width:  area.width - Self::H_KEYS_OFFSET,
            height: area.height - 2
        };
        buffer_update(buf, area, &|cell, x, y|{
            let src_x = (x + self.time_axis.start) * self.time_axis.scale;
            let src_y = y + self.note_axis.start;
            if src_x < self.buffer.area.width && src_y < self.buffer.area.height - 1 {
                let src = self.buffer.get(src_x, self.buffer.area.height - src_y);
                cell.set_symbol(src.symbol());
                cell.set_fg(src.fg);
            }
        });
        Ok(area)
    }

    fn horizontal_keys (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let area = Rect {
            x: area.x,
            y: area.y + 1,
            width: 5,
            height: area.height - 2
        };
        buffer_update(buf, area, &|cell, x, y|{
            let y = y + self.note_axis.start;
            if x < self.keys.area.width && y < self.keys.area.height {
                *cell = self.keys.get(x, y).clone()
            }
        });
        Ok(area)
    }

    fn horizontal_quant (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let quant = ppq_to_name(self.time_axis.scale);
        let quant_x = area.x + area.width - 1 - quant.len() as u16;
        let quant_y = area.y + area.height - 2;
        quant.blit(buf, quant_x, quant_y, self.style_focus())
    }

    fn horizontal_cursor (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        if let (Some(time), Some(note)) = (self.time_axis.point, self.note_axis.point) {
            let x = area.x + Self::H_KEYS_OFFSET + time as u16;
            let y = area.y + 1 + note as u16 / 2;
            let c = if note % 2 == 0 { "▀" } else { "▄" };
            c.blit(buf, x, y, self.style_focus())
        } else {
            Ok(Rect::default())
        }
    }

    fn horizontal_timer (
        &self, buf: &mut Buffer, area: Rect, phrase: &RwLock<Phrase>
    ) -> Usually<Rect> {
        let phrase = phrase.read().unwrap();
        let (time0, time_z, now) = (self.time_axis.start, self.time_axis.scale, self.now % phrase.length);
        let Rect { x, width, .. } = area;
        for x in x+Self::H_KEYS_OFFSET..x+width {
            let step = (time0 + (x-Self::H_KEYS_OFFSET)) * time_z;
            let next_step = (time0 + (x-Self::H_KEYS_OFFSET) + 1) * time_z;
            let style = Self::style_timer_step(now, step as usize, next_step as usize);
            "-".blit(buf, x, area.y, Some(style))?;
        }
        return Ok(Rect { x: area.x, y: area.y, width: area.width, height: 1 })
    }
}
