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

impl<F> Widget for Layers<Tui, F>
where
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Widget<Engine = Tui>)->Usually<()>)->Usually<()>
{
    type Engine = Tui;
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        to.blit(&format!("L1 {area:?}"), 10, 10, None)?;
        let area = self.layout(to.area())?;
        to.blit(&format!("L2 {area:?}"), 10, 11, None)?;
        area.map(|area|(self.0)(&mut |layer| {
            to.blit(&format!("L3 {area:?}"), 10, 12, None)?;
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
            .map(|area|to.render_in(area, self.inner()))
            .transpose()
            .map(|x|x.flatten())
    }
}
