use crate::*;

impl<F> Widget for Split<Tui, F>
where
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Widget<Engine = Tui>)->Usually<()>)->Usually<()>
{
    type Engine = Tui;
    fn layout (&self, to: [u16;4]) -> Perhaps<[u16;4]> {
        let mut w = 0;
        let mut h = 0;
        match self.1 {
            Direction::Down => {
                (self.0)(&mut |component| {
                    if h >= to.h() {
                        return Ok(())
                    }
                    if let Some([_, _, width, height]) = Offset::Y(
                        h, component as &dyn Widget<Engine = Tui>
                    ).layout(to)? {
                        h += height;
                        w = w.max(width)
                    }
                    Ok(())
                })?;
            },
            Direction::Right => {
                (self.0)(&mut |component| {
                    if w >= to.w() {
                        return Ok(())
                    }
                    if let Some([_, _, width, height]) = Offset::X(
                        w, component as &dyn Widget<Engine = Tui>
                    ).layout(to)? {
                        w += width;
                        h = h.max(height)
                    }
                    Ok(())
                })?;
            },
            _ => todo!()
        };
        Ok(Some([to.x(), to.y(), w, h]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        let mut w = 0;
        let mut h = 0;
        match self.1 {
            Direction::Down => {
                (self.0)(&mut |component| {
                    if h >= area.h() {
                        return Ok(())
                    }
                    if let Some([_, _, width, height]) = Offset::Y(
                        h, component as &dyn Widget<Engine = Tui>
                    ).render(to)? {
                        h += height;
                        w = w.max(width)
                    };
                    Ok(())
                })?;
            },
            Direction::Right => {
                (self.0)(&mut |component| {
                    if w >= area.w() {
                        return Ok(())
                    }
                    if let Some([_, _, width, height]) = Offset::X(
                        w, component as &dyn Widget<Engine = Tui>
                    ).render(to)? {
                        w += width;
                        h = h.max(height)
                    };
                    Ok(())
                })?;
            },
            _ => todo!()
        };
        Ok(Some([area.x(), area.y(), w, h]))
    }
}

impl<F> Widget for Layers<Tui, F>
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
            to.render_in(area, &layer)?;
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
                let offset_x = (outer_area.w() / 2).saturating_sub(w / 2);
                let offset_y = (outer_area.h() / 2).saturating_sub(h / 2);
                let result = [outer_area.x() + offset_x, outer_area.y() + offset_y, w, h];
                result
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
            .map(|area|to.render_in(area, self.inner()))
            .transpose()
            .map(|x|x.flatten())
    }
}
