use crate::*;

impl Rectangle<u16> for Rect {
    fn x (&self) -> u16 { self.x }
    fn y (&self) -> u16 { self.y }
    fn w (&self) -> u16 { self.width }
    fn h (&self) -> u16 { self.height }
}

impl<R> Render<Tui> for Min<<Tui as Engine>::Unit, R> where R: Render<Tui> + Layout<Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        self.layout(to.area())?
            .map(|area|to.with_area(area.x(), area.y(), area.w(), area.h()))
            .map(|to|match self {
                Self::W(_, inner) => inner,
                Self::H(_, inner) => inner,
                Self::WH(_, _, inner) => inner,
            }.render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

impl<R> Render<Tui> for Max<<Tui as Engine>::Unit, R> where R: Render<Tui> + Layout<Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        self.layout(to.area())?
            .map(|area|to.with_area(area.x(), area.y(), area.w(), area.h()))
            .map(|to|match self {
                Self::W(_, inner) => inner,
                Self::H(_, inner) => inner,
                Self::WH(_, _, inner) => inner,
            }.render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

impl<R> Render<Tui> for Inset<<Tui as Engine>::Unit, R> where R: Render<Tui> + Layout<Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        self.layout(to.area())?
            .map(|area|to.with_area(area.x(), area.y(), area.w(), area.h()))
            .map(|to|match self {
                Self::W(_, inner) => inner,
                Self::H(_, inner) => inner,
                Self::WH(_, _, inner) => inner,
            }.render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

impl<R> Render<Tui> for Outset<<Tui as Engine>::Unit, R> where R: Render<Tui> + Layout<Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        self.layout(to.area())?
            .map(|area|to.with_area(area.x(), area.y(), area.w(), area.h()))
            .map(|to|match self {
                Self::W(_, inner) => inner,
                Self::H(_, inner) => inner,
                Self::WH(_, _, inner) => inner,
            }.render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

impl<R> Render<Tui> for Offset<<Tui as Engine>::Unit, R> where R: Render<Tui> + Layout<Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        self.layout(to.area())?
            .map(|area|to.with_area(area.x(), area.y(), area.w(), area.h()))
            .map(|to|match self {
                Self::X(_, inner) => inner,
                Self::Y(_, inner) => inner,
                Self::XY(_, _, inner) => inner,
            }.render(to))
            .transpose()
            .map(|x|x.flatten())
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
