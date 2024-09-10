use crate::*;

pub enum Collected<'a, E: Engine> {
    Box(Box<dyn Widget<Engine = E> + 'a>),
    Ref(&'a (dyn Widget<Engine = E> + 'a)),
}

impl<'a, E: Engine> Widget for Collected<'a, E> {
    type Engine = E;
    fn layout (&self, area: E::Area) -> Perhaps<E::Area> {
        match self {
            Self::Box(inner) => (*inner).layout(area),
            Self::Ref(inner) => (*inner).layout(area),
        }
    }
    fn render (&self, to: &mut E) -> Perhaps<E::Area> {
        match self {
            Self::Box(inner) => (*inner).render(to),
            Self::Ref(inner) => (*inner).render(to),
        }
    }
}

pub struct Collection<'a, E: Engine>(
    pub Vec<Collected<'a, E>>
);

impl<'a, E: Engine> Collection<'a, E> {
    pub fn new () -> Self {
        Self(vec![])
    }
}

pub trait Collect<'a, E: Engine> {
    fn add_box (self, item: Box<dyn Widget<Engine = E> + 'a>) -> Self;
    fn add_ref (self, item: &'a dyn Widget<Engine = E>) -> Self;
    fn add <R: Widget<Engine = E> + Sized + 'a> (self, item: R) -> Self
        where Self: Sized
    {
        self.add_box(Box::new(item))
    }
}

impl<'a, E: Engine> Collect<'a, E> for Collection<'a, E> {
    fn add_box (mut self, item: Box<dyn Widget<Engine = E> + 'a>) -> Self {
        self.0.push(Collected::Box(item));
        self
    }
    fn add_ref (mut self, item: &'a dyn Widget<Engine = E>) -> Self {
        self.0.push(Collected::Ref(item));
        self
    }
}

pub struct Layers<
    E: Engine,
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Widget<Engine = E>)->Usually<()>)->Usually<()>
>(pub F, PhantomData<E>);

impl<
    E: Engine,
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Widget<Engine = E>)->Usually<()>)->Usually<()>
> Layers<E, F> {
    pub fn new (build: F) -> Self {
        Self(build, Default::default())
    }
}

#[derive(Copy, Clone)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn is_down (&self) -> bool {
        match self { Self::Down => true, _ => false }
    }
    pub fn is_right (&self) -> bool {
        match self { Self::Right => true, _ => false }
    }
}

pub struct Split<'a, E: Engine> {
    pub items:     Collection<'a, E>,
    pub direction: Direction,
    pub focus:     Option<usize>
}

impl<'a, E: Engine> Split<'a, E> {
    pub fn new (direction: Direction) -> Self {
        Self {
            items: Collection::new(),
            direction,
            focus: None
        }
    }
    pub fn down () -> Self {
        Self::new(Direction::Down)
    }
    pub fn right () -> Self {
        Self::new(Direction::Right)
    }
    pub fn focus (mut self, focus: Option<usize>) -> Self {
        self.focus = focus;
        self
    }
}

impl<'a, E: Engine> Collect<'a, E> for Split<'a, E> {
    fn add_box (mut self, item: Box<dyn Widget<Engine = E> + 'a>) -> Self {
        self.items = self.items.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Widget<Engine = E>) -> Self {
        self.items = self.items.add_ref(item);
        self
    }
}

/// Override X and Y coordinates, aligning to corner, side, or center of area
pub enum Align<L> {
    Center(L),
    NW(L),
    N(L), 
    NE(L),
    W(L), 
    E(L),
    SW(L),
    S(L),
    SE(L)
}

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
pub enum Min<U: Number, T> {
    /// Enforce minimum width
    W(U, T),
    /// Enforce minimum height
    H(U, T),
    /// Enforce minimum width and height
    WH(U, U, T),
}

impl<N: Number, T> Min<N, T> {
    fn inner (&self) -> &T {
        match self {
            Self::W(_, inner) => inner,
            Self::H(_, inner) => inner,
            Self::WH(_, _, inner) => inner,
        }
    }
}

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
            .map(|to|self.inner().render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

/// Enforce maximum size of drawing area
pub enum Max<U: Number, T> {
    /// Enforce maximum width
    W(U, T),
    /// Enforce maximum height
    H(U, T),
    /// Enforce maximum width and height
    WH(U, U, T),
}

impl<N: Number, T> Max<N, T> {
    fn inner (&self) -> &T {
        match self {
            Self::W(_, inner) => inner,
            Self::H(_, inner) => inner,
            Self::WH(_, _, inner) => inner,
        }
    }
}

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
            .map(|to|self.inner().render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

/// Expand drawing area
pub enum Outset<N: Number, T> {
    /// Increase width
    W(N, T),
    /// Increase height
    H(N, T),
    /// Increase width and height
    WH(N, N, T)
}

impl<N: Number, T> Outset<N, T> {
    fn inner (&self) -> &T {
        match self {
            Self::W(_, inner) => inner,
            Self::H(_, inner) => inner,
            Self::WH(_, _, inner) => inner,
        }
    }
}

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
                item.layout([area.x()- *w, area.y() - *h, area.w() + *w, area.h() + *h].into())
            }
        }
    }
    fn render (&self, to: &mut E) -> Perhaps<E::Area> {
        self.layout(to.area())?
            .map(|area|to.with_area(area.x(), area.y(), area.w(), area.h()))
            .map(|to|self.inner().render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

/// Shrink drawing area
pub enum Inset<N: Number, T> {
    /// Decrease width
    W(N, T),
    /// Decrease height
    H(N, T),
    /// Decrease width and height
    WH(N, N, T),
}

impl<N: Number, T: Widget> Inset<N, T> {
    fn inner (&self) -> &T {
        match self {
            Self::W(_, inner) => inner,
            Self::H(_, inner) => inner,
            Self::WH(_, _, inner) => inner,
        }
    }
}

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
            .map(|to|self.inner().render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}

/// Move origin point of drawing area
pub enum Offset<N: Number, T: Widget> {
    X(N, T),
    Y(N, T),
    XY(N, N, T),
}

impl<N: Number, T: Widget> Offset<N, T> {
    fn inner (&self) -> &T {
        match self {
            Self::X(_, inner) => inner,
            Self::Y(_, inner) => inner,
            Self::XY(_, _, inner) => inner,
        }
    }
}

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
            .map(|to|self.inner().render(to))
            .transpose()
            .map(|x|x.flatten())
    }
}
