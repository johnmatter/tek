use crate::*;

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

// TODO
impl<'a> Split<'a, Tui> {
    pub fn render_areas (&self, to: &mut Tui) -> Usually<(Rect, Vec<Option<Rect>>)> {
        let area = to.area();
        let mut w = 0u16;
        let mut h = 0u16;
        let mut areas = vec![];
        Ok((match self.direction {
            Direction::Down => {
                for component in self.items.0.iter() {
                    if h >= area.h() {
                        break
                    }
                    let result = Offset::Y(h, component).render(to)?;
                    areas.push(result);
                    if let Some(Rect { width, height, .. }) = result {
                        h += height;
                        w = w.max(width)
                    }
                }
                Rect { x: area.x(), y: area.y(), width: w, height: h }
            },
            Direction::Right => {
                for component in self.items.0.iter() {
                    if w >= area.x() {
                        break
                    }
                    let result = Offset::X(w, component).render(to)?;
                    areas.push(result);
                    if let Some(Rect { width, height, .. }) = result {
                        w += width;
                        h = h.max(height)
                    }
                }
                Rect { x: area.x(), y: area.y(), width: w, height: h }
            },
            _ => todo!()
        }, areas))
    }
}
