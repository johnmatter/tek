use crate::core::*;
use crate::model::*;
use crate::view::{*, Direction};

pub struct ChainView<'a> {
    pub track:     Option<&'a Track>,
    pub direction: Direction,
    pub focused:   bool,
    pub entered:   bool,
}

impl<'a> ChainView<'a> {
    pub fn horizontal (app: &'a App) -> Self {
        Self::new(app, Direction::Right)
    }
    pub fn vertical (app: &'a App) -> Self {
        Self::new(app, Direction::Down)
    }
    pub fn new (app: &'a App, direction: Direction) -> Self {
        Self {
            direction,
            entered:  app.entered,
            focused:  app.section == AppSection::Chain,
            track:    match app.track_cursor {
                0 => None,
                _ => app.tracks.get(app.track_cursor - 1)
            },
        }
    }
}

impl<'a> Render for ChainView<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        if let Some(track) = self.track {
            match self.direction {
                Direction::Down  => area.width = area.width.min(40),
                Direction::Right => area.width = area.width.min(10),
            }
            fill_bg(buf, area, Nord::bg_lo(self.focused, self.entered));
            let area = self.direction
                .split_focus(0, track.devices.as_slice(), if self.focused {
                    Style::default().green().dim()
                } else {
                    Style::default().dim()
                })
                .render(buf, area)?;
            if self.focused && self.entered {
                Corners(Style::default().green().not_dim()).draw(buf, area)?;
            }
            Ok(area)
        } else {
            let Rect { x, y, width, height } = area;
            let label = "No track selected";
            let x = x + (width - label.len() as u16) / 2;
            let y = y + height / 2;
            label.blit(buf, x, y, Some(Style::default().dim().bold()))?;
            Ok(area)
        }
    }
}

type Renderables<'a> = &'a [JackDevice];

impl<'a> Direction {
    fn split_focus (&self, index: usize, items: Renderables<'a>, style: Style) -> SplitFocus<'a> {
        SplitFocus(*self, index, items, style)
    }
}

pub struct SplitFocus<'a>(pub Direction, pub usize, pub Renderables<'a>, pub Style);

impl<'a> Render for SplitFocus<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let Rect { mut x, mut y, mut width, mut height } = area;
        let mut results = vec![];
        for item in self.2.iter() {
            if width == 0 || height == 0 {
                break
            }
            let result = item.render(buf, Rect { x, y, width, height })?;
            results.push(result);
            match self.0 {
                Direction::Down => {
                    y = y + result.height;
                    height = height.saturating_sub(result.height);
                },
                Direction::Right => {
                    x = x + result.width;
                    width = width.saturating_sub(result.width);
                },
            }
        }
        results
            .get(self.1)
            .map(|focused|Lozenge(self.3).draw(buf, Rect { width, ..*focused }))
            .transpose()?;
        Ok(area)
    }
}
