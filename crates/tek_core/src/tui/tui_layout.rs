use crate::*;

impl<T: Layout<Tui>> Layout<Tui> for Option<T> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        match self {
            Some(layout) => layout.layout(area),
            None => ().layout(area)
        }
    }
}

impl<'a> Render<Tui> for Layers<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        for layer in self.0.iter() {
            layer.render(to)?;
        }
        Ok(Some(area))
    }
}

impl<'a> Render<Tui> for Layered<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        for layer in self.0.0.iter() {
            layer.render(to)?;
        }
        Ok(Some(area))
    }
}

impl<'a> Render<Tui> for Split<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        Ok(Some(self.render_areas(to)?.0))
    }
}

impl<'a> Layout<Tui> for Split<'a, Tui> {
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
}

// TODO
impl<'a> Split<'a, Tui> {
    pub fn render_areas (&self, to: &mut Tui) -> Usually<([u16;4], Vec<Option<[u16;4]>>)> {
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
                    if let Some([_, _, width, height]) = result {
                        h += height;
                        w = w.max(width)
                    }
                }
                [area.x(), area.y(), w, h]
            },
            Direction::Right => {
                for component in self.items.0.iter() {
                    if w >= area.x() {
                        break
                    }
                    let result = Offset::X(w, component).render(to)?;
                    areas.push(result);
                    if let Some([_, _, width, height]) = result {
                        w += width;
                        h = h.max(height)
                    }
                }
                [area.x(), area.y(), w, h]
            },
            _ => todo!()
        }, areas))
    }
}
