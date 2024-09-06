use crate::*;

pub enum Collected<'a, E: Engine> {
    Box(Box<dyn Render<E> + 'a>),
    Ref(&'a (dyn Render<E> + 'a)),
}

impl<'a, E: Engine> Render<E> for Collected<'a, E> {
    fn render (&self, to: &mut E::RenderInput) -> Perhaps<E::Rendered> {
        match self {
            Self::Box(item) => (*item).render(to),
            Self::Ref(item) => (*item).render(to),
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
    fn add_box (self, item: Box<dyn Render<E> + 'a>) -> Self;
    fn add_ref (self, item: &'a dyn Render<E>) -> Self;
    fn add <R: Render<E> + Sized + 'a> (self, item: R) -> Self
        where Self: Sized
    {
        self.add_box(Box::new(item))
    }
}

impl<'a, E: Engine> Collect<'a, E> for Collection<'a, E> {
    fn add_box (mut self, item: Box<dyn Render<E> + 'a>) -> Self {
        self.0.push(Collected::Box(item));
        self
    }
    fn add_ref (mut self, item: &'a dyn Render<E>) -> Self {
        self.0.push(Collected::Ref(item));
        self
    }
}

pub struct Layered<'a, E: Engine>(pub Collection<'a, E>);

impl<'a, E: Engine> Layered<'a, E> {
    pub fn new () -> Self {
        Self(Collection::new())
    }
}

impl<'a, E: Engine> Collect<'a, E> for Layered<'a, E> {
    fn add_box (mut self, item: Box<dyn Render<E> + 'a>) -> Self {
        self.0 = self.0.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Render<E>) -> Self {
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
    fn add_box (mut self, item: Box<dyn Render<E> + 'a>) -> Self {
        self.items = self.items.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Render<E>) -> Self {
        self.items = self.items.add_ref(item);
        self
    }
}
