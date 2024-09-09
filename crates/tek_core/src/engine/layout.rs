use crate::*;

/// Override X and Y coordinates, aligning to corner, side, or center of area
pub enum Align<L> { Center(L), NW(L), N(L), NE(L), W(L), E(L), SW(L), S(L), SE(L) }

impl<T> Align<T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::Center(inner) => inner,
            Self::NW(inner) => inner,
            Self::N(inner)  => inner,
            Self::NE(inner) => inner,
            Self::W(inner)  => inner,
            Self::E(inner)  => inner,
            Self::SW(inner) => inner,
            Self::S(inner)  => inner,
            Self::SE(inner) => inner,
        }
    }
}

/// Enforce minimum size of drawing area
pub enum Min<U: Number, T> { W(U, T), H(U, T), WH(U, U, T), }

impl<E: Engine, T: Widget<Engine = E>> Widget for Min<E::Unit, T> {
    type Engine = E;
    fn layout (&self, area: E::Area) -> Perhaps<E::Area> {
        match self {
            Self::W(w, item) => if area.w() < *w { Ok(None) } else {
                // TODO: axis clamp (subtract from x if width goes out of area
                item.layout([area.x(), area.y(), area.w().max(*w), area.h()].into())
            },
            Self::H(h, item) => if area.w() < *h { Ok(None) } else {
                // TODO: axis clamp (subtract from x if width goes out of area
                item.layout([area.x(), area.y(), area.w(), area.h().max(*h)].into())
            },
            Self::WH(w, h, item) => if area.w() < *w || area.h() < *h { Ok(None) } else {
                item.layout([area.x(), area.y(), area.w().max(*w), area.h().max(*h)].into())
            }
        }
    }
    fn render (&self, to: &mut E) -> Perhaps<E::Area> {
        // 🡘  🡙 ←🡙→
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

/// Enforce maximum size of drawing area
pub enum Max<U: Number, T> { W(U, T), H(U, T), WH(U, U, T), }

impl<E: Engine, T: Widget<Engine = E>> Widget for Max<E:: Unit, T> {
    type Engine = E;
    fn layout (&self, area: E::Area) -> Perhaps<E::Area> {
        match self {
            Self::W(w, item) => {
                // TODO: axis clamp (subtract from x if width goes out of area
                item.layout([area.x(), area.y(), area.w().min(*w), area.h()].into())
            },
            Self::H(h, item) => {
                // TODO: axis clamp (subtract from x if width goes out of area
                item.layout([area.x(), area.y(), area.w(), area.h().min(*h)].into())
            },
            Self::WH(w, h, item) => {
                item.layout([area.x(), area.y(), area.w().min(*w), area.h().min(*h)].into())
            }
        }
    }
    fn render (&self, to: &mut E) -> Perhaps<E::Area> {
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

/// Expand drawing area
pub enum Outset<U: Number, T> { W(U, T), H(U, T), WH(U, U, T), }

impl<E: Engine, T: Widget<Engine = E>> Widget for Outset<E::Unit, T> {
    type Engine = E;
    fn layout (&self, area: E::Area) -> Perhaps<E::Area> {
        match self {
            Self::W(w, item) => if area.x() < *w { Ok(None) } else {
                item.layout([area.x() - *w, area.y(), area.w() + *w, area.h()].into())
            },
            Self::H(h, item) => if area.y() < *h { Ok(None) } else {
                item.layout([area.x(), area.y() - *h, area.w(), area.h() + *h].into())
            },
            Self::WH(w, h, item) => if area.x() < *w || area.y() < *h { Ok(None) } else {
                item.layout([area.x()-*w, area.y() - *h, area.w() + *w, area.h() + *h].into())
            }
        }
    }
    fn render (&self, to: &mut E) -> Perhaps<E::Area> {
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

/// Shrink drawing area
pub enum Inset<U: Number, T> { W(U, T), H(U, T), WH(U, U, T), }

impl<E: Engine, T: Widget<Engine = E>> Widget for Inset<E::Unit, T> {
    type Engine = E;
    fn layout (&self, area: E::Area) -> Perhaps<E::Area> {
        match self {
            Self::W(w, item) => if area.w() < *w { Ok(None) } else {
                item.layout([area.x() + *w, area.y(), area.w() - *w, area.h()].into())
            },
            Self::H(h, item) => if area.h() < *h { Ok(None) } else {
                item.layout([area.x(), area.y() + *h, area.w(), area.h() - *h].into())
            },
            Self::WH(w, h, item) => if area.w() < *w || area.h() < *h { Ok(None) } else {
                item.layout([area.x() - *w, area.y() - *h, area.w() + *w, area.h() + *h].into())
            }
        }
    }
    fn render (&self, to: &mut E) -> Perhaps<E::Area> {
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

/// Move origin point of drawing area
pub enum Offset<U: Number, T: Widget> { X(U, T), Y(U, T), XY(U, U, T), }

impl<E: Engine, T: Widget<Engine = E>> Widget for Offset<E::Unit, T> {
    type Engine = E;
    fn layout (&self, area: E::Area) -> Perhaps<E::Area> {
        match self {
            Self::X(x, item) => if area.w() < *x { Ok(None) } else {
                item.layout([area.x() + *x, area.y(), area.w() - *x, area.h()].into())
            },
            Self::Y(y, item) => if area.h() < *y { Ok(None) } else {
                item.layout([area.x(), area.y() + *y, area.w(), area.h() - *y].into())
            },
            Self::XY(x, y, item) => if area.w() < *x || area.h() < *y { Ok(None) } else {
                item.layout([area.x() + *x, area.y() + *y, area.w() - *x, area.h() - *y].into())
            }
        }
    }
    fn render (&self, to: &mut E) -> Perhaps<E::Area> {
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
