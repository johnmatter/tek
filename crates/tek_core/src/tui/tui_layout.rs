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
        // FIXME very shitty code
        let Rect { mut x, mut y, mut width, mut height } = to.area();
        let mut areas = vec![];
        match self.direction {
            Direction::Down  => { width = 0 },
            Direction::Right => { height = 0 },
            _ => unimplemented!()
        }
        for (index, item) in self.items.0.iter().enumerate() {
            match self.direction {
                Direction::Down => { if height == 0 { break } },
                Direction::Right => { if width == 0 { break } },
                _ => unimplemented!()
            }
            let result = item.render(to.with_area(x, y, width, height))?.unwrap_or(Rect::default());
            let Rect { width: w, height: h, .. } = result;
            match self.direction {
                Direction::Down => {
                    y += h;
                    height = height.saturating_sub(h);
                    width = width.max(w);
                },
                Direction::Right => {
                    x += w;
                    width = width.saturating_sub(w);
                    height = height.max(h);
                },
                _ => unimplemented!()
            };
            areas.push(result);
            if self.focus == Some(index) {
                Corners(Style::default().green().not_dim()).draw(to.with_rect(result))?;
            }
        }
        let area = match self.direction {
            Direction::Down => Rect { x: to.area.x, y: to.area.y, width, height: y },
            Direction::Right => Rect { x: to.area.x, y: to.area.y, width: x, height },
            _ => unimplemented!()
        };
        //panic!("{:?}", Rect { x: to.area.x, y: to.area.y, width: x, height });
        Ok((Rect { x, y, width, height }, areas))
    }
}
