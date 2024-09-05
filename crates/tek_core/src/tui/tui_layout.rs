use crate::*;

impl<R: Render<Tui>> Render<Tui> for (Offset<u16>, R) {
    fn render (&self, engine: &mut Tui) -> Perhaps<Rect> {
        self.1.render(engine.alter_area(|x, y, width, height|(
            x + self.0.0,
            y + self.0.1,
            width.saturating_sub(self.0.0),
            height.saturating_sub(self.0.1),
        )))
    }
}

impl<R: Render<Tui>> Render<Tui> for (Inset<u16>, R) {
    fn render (&self, engine: &mut Tui) -> Perhaps<Rect> {
        self.1.render(engine.alter_area(|x, y, width, height|(
            x + self.0.0,
            y + self.0.1,
            width.saturating_sub(self.0.0 + self.0.2),
            height.saturating_sub(self.0.1 + self.0.3),
        )))
    }
}

impl<R: Render<Tui>> Render<Tui> for (Outset<u16>, R) {
    fn render (&self, engine: &mut Tui) -> Perhaps<Rect> {
        self.1.render(engine.alter_area(|x, y, width, height|(
            x.saturating_sub(self.0.0),
            y.saturating_sub(self.0.1),
            width  + self.0.0 + self.0.2,
            height + self.0.1 + self.0.3,
        )))
    }
}

impl<'a> Render<Tui> for Layered<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let area = to.area();
        for layer in self.0.0.iter() {
            layer.render(to)?;
        }
        Ok(Some(area))
    }
}

impl<'a> Render<Tui> for Split<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        Ok(Some(self.render_areas(to)?.0))
    }
}

impl<'a> Split<'a, Tui> {
    pub fn render_areas (&self, to: &mut Tui) -> Usually<(Rect, Vec<Rect>)> {
        //Ok((Rect::default(), vec![]))
        let Rect { mut x, mut y, mut width, mut height } = to.area();
        let mut areas = vec![];
        for (index, item) in self.items.0.iter().enumerate() {
            if width == 0 || height == 0 {
                break
            }
            if let Some(result) = item.render(to.with_area(x, y, width, height))? {
                match self.direction {
                    Direction::Down => {
                        y += result.height;
                        height = height.saturating_sub(result.height);
                    },
                    Direction::Right => {
                        x += result.width;
                        width = width.saturating_sub(result.width);
                    },
                    _ => unimplemented!()
                };
                areas.push(result);
                if self.focus == Some(index) {
                    Corners(Style::default().green().not_dim()).draw(to.with_rect(result))?;
                }
            }
        }
        Ok((to.area, areas))
    }
}
