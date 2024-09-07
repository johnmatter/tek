use crate::*;

pub enum Collected<'a, E: Engine> {
    Box(Box<dyn Layout<E> + 'a>),
    Ref(&'a (dyn Layout<E> + 'a)),
}

impl<'a, E: Engine> Render<E> for Collected<'a, E> {
    fn render (&self, to: &mut E) -> Perhaps<E::Rendered> {
        match self {
            Self::Box(inner) => (*inner).render(to),
            Self::Ref(inner) => (*inner).render(to),
        }
    }
}

impl<'a, E: Engine> Layout<E> for &Collected<'a, E> {
    fn layout (&self, area: E::Area) -> Perhaps<E::Area> {
        match *self {
            Collected::Box(inner) => (*inner).layout(area),
            Collected::Ref(inner) => (*inner).layout(area),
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
    fn add_box (self, item: Box<dyn Layout<E> + 'a>) -> Self;
    fn add_ref (self, item: &'a dyn Layout<E>) -> Self;
    fn add <R: Layout<E> + Sized + 'a> (self, item: R) -> Self
        where Self: Sized
    {
        self.add_box(Box::new(item))
    }
}

impl<'a, E: Engine> Collect<'a, E> for Collection<'a, E> {
    fn add_box (mut self, item: Box<dyn Layout<E> + 'a>) -> Self {
        self.0.push(Collected::Box(item));
        self
    }
    fn add_ref (mut self, item: &'a dyn Layout<E>) -> Self {
        self.0.push(Collected::Ref(item));
        self
    }
}

pub struct Layers<'a, E: Engine>(pub &'a [&'a dyn Render<E>]);

// this actually works, except for the type inference
//pub struct Layers<'a, E: Engine + 'a, I: std::iter::IntoIterator<Item = &'a dyn Render<E>>>(
    //pub &'a I
//);

pub struct Layered<'a, E: Engine>(pub Collection<'a, E>);

impl<'a, E: Engine> Layered<'a, E> {
    pub fn new () -> Self {
        Self(Collection::new())
    }
}

impl<'a, E: Engine> Collect<'a, E> for Layered<'a, E> {
    fn add_box (mut self, item: Box<dyn Layout<E> + 'a>) -> Self {
        self.0 = self.0.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Layout<E>) -> Self {
        self.0 = self.0.add_ref(item);
        self
    }
}

#[derive(Copy, Clone)]
pub enum Direction { Up, Down, Left, Right }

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
    fn add_box (mut self, item: Box<dyn Layout<E> + 'a>) -> Self {
        self.items = self.items.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Layout<E>) -> Self {
        self.items = self.items.add_ref(item);
        self
    }
}
