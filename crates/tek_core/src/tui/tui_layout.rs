use crate::*;

impl<'a> Widget for Split<'a, Tui> {
    type Engine = Tui;
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        todo!()
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        Ok(Some(self.render_areas(to)?.0))
    }
}

// TODO
impl<'a> Split<'a, Tui> {
    pub fn render_areas (&self, to: &mut Tui) -> Usually<([u16;4], Vec<Option<[u16;4]>>)> {
        let area = to.area();
        let mut w = 0;
        let mut h = 0;
        let mut areas = vec![];
        Ok((match self.direction {
            Direction::Down => {
                for component in self.items.0.iter() {
                    if h >= area.h() {
                        break
                    }
                    let offset = Offset::Y(h, component as &dyn Widget<Engine = Tui>);
                    let result = offset.render(to)?;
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
                    let offset = Offset::X(w, component as &dyn Widget<Engine = Tui>);
                    let result = offset.render(to)?;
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

impl<'a, const N: usize> Widget for Layers<'a, Tui, N> {
    type Engine = Tui;
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        let [x, y, ..] = area;
        let mut w = 0;
        let mut h = 0;
        for layer in self.0.iter() {
            if let Some(layer_area) = layer.layout(area)? {
                w = w.max(layer_area.w());
                h = h.max(layer_area.h());
            }
        }
        Ok(Some([x, y, w, h]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        self.layout(to.area())?
            .map(|area| {
                for layer in self.0.iter() {
                    layer.render(to.with_rect(area))?;
                }
                Ok(area)
            })
            .transpose()
    }
}

impl<F> Widget for Layers2<Tui, F>
where
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Widget<Engine = Tui>)->Usually<()>)->Usually<()>
{
    type Engine = Tui;
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        let [x, y, ..] = area;
        let mut w = 0;
        let mut h = 0;
        (self.0)(&mut |layer| {
            if let Some(layer_area) = layer.layout(area)? {
                w = w.max(layer_area.w());
                h = h.max(layer_area.h());
            }
            Ok(())
        })?;
        Ok(Some([x, y, w, h]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        self.layout(to.area())?
            .map(|area|(self.0)(&mut |layer| {
                layer.render(to.with_rect(area))?;
                Ok(())
            }).map(|_|area))
            .transpose()
    }
}

impl<T: Widget<Engine = Tui>> Widget for Align<T> {
    type Engine = Tui;
    fn layout (&self, outer_area: [u16;4]) -> Perhaps<[u16;4]> {
        Ok(self.inner().layout(outer_area)?.map(|inner_area|match self {
            Self::Center(_) => {
                let [_, _, w, h] = inner_area.xywh();
                let offset_x = (outer_area.w() - w) / 2;
                let offset_y = (outer_area.h() - h) / 2;
                [outer_area.x() + offset_x, outer_area.y() + offset_y, w, h]
            },
            Self::NW(_) => { todo!() },
            Self::N(_)  => { todo!() },
            Self::NE(_) => { todo!() },
            Self::W(_)  => { todo!() },
            Self::E(_)  => { todo!() },
            Self::SW(_) => { todo!() },
            Self::S(_)  => { todo!() },
            Self::SE(_) => { todo!() },
        }))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        self.layout(to.area())?
            .map(|area|to.with_area(area.x(), area.y(), area.w(), area.h()))
            .map(|to|self.inner().render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}
