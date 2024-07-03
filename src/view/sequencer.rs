use crate::{core::*,model::*,view::*};

pub mod horizontal;
pub mod vertical;

pub struct SequencerView<'a> {
    pub focused: bool,
    pub phrase:  Option<&'a Phrase>,
    pub track:   Option<&'a Track>,
    pub ppq:     usize,
}

impl<'a> Render for SequencerView<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Rect { x, y, width, height } = area;
        let style = Some(Style::default().green().dim());
        if self.focused {
            lozenge_left(buf, x, y, height, style);
            lozenge_right(buf, x + width - 1, y, height, style);
        }
        if let Some(ref track) = self.track {
            self::horizontal::draw(
                buf,
                area,
                self.phrase,
                self.ppq,
                track.sequencer.time_cursor,
                track.sequencer.time_start,
                track.sequencer.time_zoom,
                track.sequencer.note_cursor,
                track.sequencer.note_start,
                Some(if self.focused {
                    Style::default().green().not_dim()
                } else {
                    Style::default().green().dim()
                })
            )?;
        }
        Ok(area)
    }
}

pub fn render (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let Rect { x, y, width, height } = area;
    let header = draw_header(s, buf, area)?;
    let piano  = match s.view {
        SequencerMode::Tiny     => Rect { x, y, width, height: 0 },
        SequencerMode::Compact  => Rect { x, y, width, height: 0 },
        SequencerMode::Vertical => self::vertical::draw(s, buf, Rect {
            x, y: y + header.height, width, height,
        })?,
        SequencerMode::Horizontal => self::horizontal::draw(
            buf,
            Rect { x, y: y + header.height, width, height, },
            s.phrase(),
            s.timebase.ppq() as usize,
            s.time_cursor,
            s.time_start,
            s.time_zoom,
            s.note_cursor,
            s.note_start,
            None
        )?,
    };
    Ok(draw_box(buf, Rect {
        x, y,
        width:  header.width.max(piano.width),
        height: header.height + piano.height
    }))
}

pub fn draw_header (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let Rect { x, y, width, .. } = area;
    let style = Style::default().gray();
    crate::view::TransportView {
        timebase: &s.timebase,
        playing:  s.playing,
        record:   s.recording,
        overdub:  s.overdub,
        monitor:  s.monitoring,
        frame:    0
    }.render(buf, area)?;
    let separator = format!("├{}┤", "-".repeat((width - 2).into()));
    separator.blit(buf, x, y + 2, Some(style.dim()));
    let _ = draw_clips(s, buf, area)?;
    Ok(Rect { x, y, width, height: 3 })
}

pub fn draw_clips (s: &Sequencer, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
    let Rect { x, y, .. } = area;
    let style = Style::default().gray();
    for (i, sequence) in s.phrases.iter().enumerate() {
        let label = format!("▶ {}", &sequence.name);
        label.blit(buf, x + 2, y + 3 + (i as u16)*2, Some(if Some(i) == s.sequence {
            match s.playing {
                TransportState::Rolling => style.white().bold(),
                _ => style.not_dim().bold()
            }
        } else {
            style.dim()
        }));
    }
    Ok(Rect { x, y, width: 14, height: 14 })
}
