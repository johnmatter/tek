use crate::*;
use tek_core::Direction;

pub struct ChainView<'a> {
    pub chain:     Option<&'a Chain>,
    pub direction: Direction,
    pub focused:   bool,
    pub entered:   bool,
}

impl<'a> Render for ChainView<'a> {
    fn render (&self, buf: &mut Buffer, mut area: Rect) -> Usually<Rect> {
        if let Some(chain) = self.chain {
            match self.direction {
                Direction::Down  => area.width = area.width.min(40),
                Direction::Right => area.width = area.width.min(10),
            }
            fill_bg(buf, area, Nord::bg_lo(self.focused, self.entered));
            let devices: Vec<&(dyn Render + Send + Sync)> = chain.devices.as_slice()
                .iter()
                .map(|d|d as &(dyn Render + Send + Sync))
                .collect();
            let (area, areas) = self.direction
                .split_focus(0, devices.as_slice(), if self.focused {
                    Style::default().green().dim()
                } else {
                    Style::default().dim()
                })
                .render_areas(buf, area)?;
            if self.focused && self.entered && areas.len() > 0 {
                Corners(Style::default().green().not_dim()).draw(buf, areas[0])?;
            }
            Ok(area)
        } else {
            let Rect { x, y, width, height } = area;
            let label = "No chain selected";
            let x = x + (width - label.len() as u16) / 2;
            let y = y + height / 2;
            label.blit(buf, x, y, Some(Style::default().dim().bold()))?;
            Ok(area)
        }
    }
}

//impl<'a> ChainView<'a> {
    //pub fn horizontal (app: &'a App) -> Self {
        //Self::new(app, Direction::Right)
    //}
    //pub fn vertical (app: &'a App) -> Self {
        //Self::new(app, Direction::Down)
    //}
    //pub fn new (app: &'a App, direction: Direction) -> Self {
        //Self {
            //direction,
            //entered:  app.entered,
            //focused:  app.section == AppFocus::Chain,
            //chain:    app.arranger.chain()
        //}
    //}
//}
