use crate::*;

impl Sequencer {

    const H_KEYS_OFFSET: usize = 5;

    pub(crate) fn horizontal_draw <'a> (&self, to: &mut TuiOutput<'a>) -> Usually<()> {
        let mut area = to.area;
        Split::down()
            .add_ref(&SequenceName(&self))
            .add_ref(&SequenceRange)
            .add_ref(&SequenceLoopRange)
            .add_ref(&SequenceNoteRange)
            .render(&mut TuiOutput {
                buffer: to.buffer,
                area: Rect {
                    x: area.x, 
                    y: area.y,
                    height: area.height,
                    width:  10,
                }
            })?;
        area.x = area.x + 10;
        area.width = area.width.saturating_sub(10);
        area.height = area.height.min(66);
        Lozenge(Style::default().fg(Nord::BG2)).draw(to.buffer, area)?;
        area.x = area.x + 1;
        area.width = area.width.saturating_sub(1);
        Layered::new()
            .add_ref(&SequenceKeys(&self))
            .add_ref(&self.phrase.as_ref().map(|phrase|SequenceTimer(&self, phrase.clone())))
            .add_ref(&SequenceNotes(&self))
            .add_ref(&SequenceCursor(&self))
            .add_ref(&SequenceZoom(&self))
            .render(&mut TuiOutput { buffer: to.buffer, area: area })?;
        Ok(())
    }

}

const STYLE_LABEL: Option<Style> = Some(Style {
    fg: Some(Color::Reset),
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::empty(),
    sub_modifier:    Modifier::BOLD,
});

const STYLE_VALUE: Option<Style> = Some(Style {
    fg: Some(Color::White),
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::BOLD,
    sub_modifier:    Modifier::DIM,
});

struct SequenceName<'a>(&'a Sequencer);

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceName<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let Rect { x, y, .. } = to.area;
        let frame = Rect { x, y, width: 10, height: 4 };
        Lozenge(Style::default().fg(Nord::BG2)).draw(to.buffer, frame)?;
        "Name:".blit(to.buffer, x + 1, y + 1, STYLE_LABEL)?;
        self.0.name.read().unwrap().blit(to.buffer, x + 1, y + 2, STYLE_VALUE)?;
        Ok(Some(frame))
    }
}

struct SequenceRange;

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceRange {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let Rect { x, y, .. } = to.area;
        let frame = Rect { x, y, width: 10, height: 6 };
        Lozenge(Style::default().fg(Nord::BG2)).draw(to.buffer, frame)?;
        "Start:  ".blit(to.buffer, x + 1, y + 1, STYLE_LABEL)?;
        "   1.1.1".blit(to.buffer, x + 1, y + 2, STYLE_VALUE)?;
        "End:    ".blit(to.buffer, x + 1, y + 3, STYLE_LABEL)?;
        "   2.1.1".blit(to.buffer, x + 1, y + 4, STYLE_VALUE)?;
        Ok(Some(frame))
    }
}

struct SequenceLoopRange;

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceLoopRange {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let Rect { x, y, .. } = to.area;
        let range = Rect { x, y, width: 10, height: 7 };
        Lozenge(Style::default().fg(Nord::BG2)).draw(to.buffer, range)?;
        "Loop [ ]".blit(to.buffer, x + 1, y + 1, STYLE_LABEL)?;
        "From:   ".blit(to.buffer, x + 1, y + 2, STYLE_LABEL)?;
        "   1.1.1".blit(to.buffer, x + 1, y + 3, STYLE_VALUE)?;
        "Length: ".blit(to.buffer, x + 1, y + 4, STYLE_LABEL)?;
        "   1.0.0".blit(to.buffer, x + 1, y + 5, STYLE_VALUE)?;
        Ok(Some(range))
    }
}

struct SequenceNoteRange;

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceNoteRange {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let Rect { x, y, .. } = to.area;
        let range = Rect { x, y, width: 10, height: 9 };
        Lozenge(Style::default().fg(Nord::BG2)).draw(to.buffer, range)?;
        "Notes:  ".blit(to.buffer, x + 1, y + 1, STYLE_LABEL)?;
        "C#0-C#9 ".blit(to.buffer, x + 1, y + 2, STYLE_VALUE)?;
        "[  /2  ]".blit(to.buffer, x + 1, y + 3, STYLE_LABEL)?;
        "[  x2  ]".blit(to.buffer, x + 1, y + 4, STYLE_LABEL)?;
        "[ Rev  ]".blit(to.buffer, x + 1, y + 5, STYLE_LABEL)?;
        "[ Inv  ]".blit(to.buffer, x + 1, y + 6, STYLE_LABEL)?;
        "[ Dup  ]".blit(to.buffer, x + 1, y + 7, STYLE_LABEL)?;
        Ok(Some(to.area))
    }
}

struct SequenceKeys<'a>(&'a Sequencer);

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceKeys<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        if to.area.height < 2 {
            return Ok(Some(to.area))
        }
        let area = Rect {
            x: to.area.x,
            y: to.area.y + 1,
            width: 5,
            height: to.area.height - 2
        };
        buffer_update(to.buffer, area, &|cell, x, y|{
            let y = y + self.0.note_axis.start as u16;
            if x < self.0.keys.area.width && y < self.0.keys.area.height {
                *cell = self.0.keys.get(x, y).clone()
            }
        });
        Ok(Some(to.area))
    }
}

struct SequenceNotes<'a>(&'a Sequencer);

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceNotes<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        if to.area.height < 2 {
            return Ok(Some(to.area))
        }
        let area = Rect {
            x:      to.area.x + Sequencer::H_KEYS_OFFSET as u16,
            y:      to.area.y + 1,
            width:  to.area.width - Sequencer::H_KEYS_OFFSET as u16,
            height: to.area.height - 2
        };
        buffer_update(to.buffer, area, &move |cell, x, y|{
            let src_x = ((x as usize + self.0.time_axis.start) * self.0.time_axis.scale) as usize;
            let src_y = (y as usize + self.0.note_axis.start) as usize;
            if src_x < self.0.buffer.width && src_y < self.0.buffer.height - 1 {
                let src = self.0.buffer.get(src_x, self.0.buffer.height - src_y);
                src.map(|src|{
                    cell.set_symbol(src.symbol());
                    cell.set_fg(src.fg);
                });
            }
        });
        Ok(Some(to.area))
    }
}

struct SequenceCursor<'a>(&'a Sequencer);

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceCursor<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        if let (Some(time), Some(note)) = (self.0.time_axis.point, self.0.note_axis.point) {
            let x = to.area.x + Sequencer::H_KEYS_OFFSET as u16 + time as u16;
            let y = to.area.y + 1 + note as u16 / 2;
            let c = if note % 2 == 0 { "▀" } else { "▄" };
            c.blit(to.buffer, x, y, self.0.style_focus())
        } else {
            Ok(Some(Rect::default()))
        }
    }
}

struct SequenceZoom<'a>(&'a Sequencer);

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceZoom<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let quant = ppq_to_name(self.0.time_axis.scale);
        let quant_x = to.area.x + to.area.width - 1 - quant.len() as u16;
        let quant_y = to.area.y + to.area.height - 2;
        quant.blit(to.buffer, quant_x, quant_y, self.0.style_focus())
    }
}

struct SequenceTimer<'a>(&'a Sequencer, Arc<RwLock<Phrase>>);

impl<'a> Render<TuiOutput<'a>, Rect> for SequenceTimer<'a> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let phrase = self.1.read().unwrap();
        let (time0, time_z, now) = (
            self.0.time_axis.start, self.0.time_axis.scale, self.0.now % phrase.length
        );
        let Rect { x, width, .. } = to.area;
        let x2 = x as usize + Sequencer::H_KEYS_OFFSET;
        let x3 = x as usize + width as usize;
        for x in x2..x3 {
            let step = (time0 + x2) * time_z;
            let next_step = (time0 + x2 + 1) * time_z;
            let style = Sequencer::style_timer_step(now, step as usize, next_step as usize);
            "-".blit(to.buffer, x as u16, to.area.y, Some(style))?;
        }
        return Ok(Some(Rect { x: to.area.x, y: to.area.y, width: to.area.width, height: 1 }))
    }
}
