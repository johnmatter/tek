use crate::*;

/// Standard numeric type.
pub trait Coordinate: Send + Sync + Copy
    + Add<Self, Output=Self>
    + Sub<Self, Output=Self>
    + Mul<Self, Output=Self>
    + Div<Self, Output=Self>
    + Ord + PartialEq + Eq
    + Debug + Display + Default
    + From<u16> + Into<u16>
    + Into<usize>
    + Into<f64>
{
    fn minus (self, other: Self) -> Self {
        if self >= other {
            self - other
        } else {
            0.into()
        }
    }
    fn ZERO () -> Self {
        0.into()
    }
}

impl<T> Coordinate for T where T: Send + Sync + Copy
    + Add<Self, Output=Self>
    + Sub<Self, Output=Self>
    + Mul<Self, Output=Self>
    + Div<Self, Output=Self>
    + Ord + PartialEq + Eq
    + Debug + Display + Default
    + From<u16> + Into<u16>
    + Into<usize>
    + Into<f64>
{}

// TODO: return impl Point and impl Size instead of [N;x]
// to disambiguate between usage of 2-"tuple"s

pub trait Size<N: Coordinate> {
    fn x (&self) -> N;
    fn y (&self) -> N;
    #[inline] fn w (&self) -> N { self.x() }
    #[inline] fn h (&self) -> N { self.y() }
    #[inline] fn wh (&self) -> [N;2] { [self.x(), self.y()] }
    #[inline] fn clip_w (&self, w: N) -> [N;2] { [self.w().min(w.into()), self.h()] }
    #[inline] fn clip_h (&self, h: N) -> [N;2] { [self.w(), self.h().min(h.into())] }
    #[inline] fn expect_min (&self, w: N, h: N) -> Usually<&Self> {
        if self.w() < w || self.h() < h {
            Err(format!("min {w}x{h}").into())
        } else {
            Ok(self)
        }
    }
}
impl<N: Coordinate> Size<N> for (N, N) {
    fn x (&self) -> N { self.0 }
    fn y (&self) -> N { self.1 }
}
impl<N: Coordinate> Size<N> for [N;2] {
    fn x (&self) -> N { self[0] }
    fn y (&self) -> N { self[1] }
}

pub trait Area<N: Coordinate>: Copy {
    fn x  (&self) -> N;
    fn y  (&self) -> N;
    fn w  (&self) -> N;
    fn h  (&self) -> N;
    fn x2 (&self) -> N { self.x() + self.w() }
    fn y2 (&self) -> N { self.y() + self.h() }
    #[inline] fn wh       (&self) -> [N;2] { [self.w(), self.h()] }
    #[inline] fn xywh     (&self) -> [N;4] { [self.x(), self.y(), self.w(), self.h()] }
    #[inline] fn lrtb     (&self) -> [N;4] { [self.x(), self.x2(), self.y(), self.y2()] }
    #[inline] fn push_x   (&self, x: N) -> [N;4] { [self.x() + x, self.y(), self.w(), self.h()] }
    #[inline] fn push_y   (&self, y: N) -> [N;4] { [self.x(), self.y() + y, self.w(), self.h()] }
    #[inline] fn shrink_x (&self, x: N) -> [N;4] {
        [self.x(), self.y(), self.w().minus(x), self.h()]
    }
    #[inline] fn shrink_y (&self, y: N) -> [N;4] {
        [self.x(), self.y(), self.w(), self.h().minus(y)]
    }
    #[inline] fn set_w    (&self, w: N) -> [N;4] { [self.x(), self.y(), w, self.h()] }
    #[inline] fn set_h    (&self, h: N) -> [N;4] { [self.x(), self.y(), self.w(), h] }
    #[inline] fn clip_h   (&self, h: N) -> [N;4] {
        [self.x(), self.y(), self.w(), self.h().min(h.into())]
    }
    #[inline] fn clip_w   (&self, w: N) -> [N;4] {
        [self.x(), self.y(), self.w().min(w.into()), self.h()]
    }
    #[inline] fn clip     (&self, wh: impl Size<N>) -> [N;4] {
        [self.x(), self.y(), wh.w(), wh.h()]
    }
    #[inline] fn expect_min (&self, w: N, h: N) -> Usually<&Self> {
        if self.w() < w || self.h() < h {
            Err(format!("min {w}x{h}").into())
        } else {
            Ok(self)
        }
    }
    #[inline] fn split_fixed (&self, direction: Direction, a: N) -> ([N;4],[N;4]) {
        match direction {
            Direction::Up => (
                [self.x(), (self.y()+self.h()).minus(a), self.w(), a],
                [self.x(), self.y(), self.w(), self.h().minus(a)],
            ),
            Direction::Down => (
                [self.x(), self.y(), self.w(), a],
                [self.x(), self.y() + a, self.w(), self.h().minus(a)],
            ),
            Direction::Right => (
                [self.x(), self.y(), a, self.h()],
                [self.x() + a, self.y(), self.w().minus(a), self.h()],
            ),
            Direction::Left => (
                [self.x() + self.w() - a, self.y(), a, self.h()],
                [self.x(), self.y(), self.w() - a, self.h()],
            ),
        }
    }
}

impl<N: Coordinate> Area<N> for (N, N, N, N) {
    #[inline] fn x (&self) -> N { self.0 }
    #[inline] fn y (&self) -> N { self.1 }
    #[inline] fn w (&self) -> N { self.2 }
    #[inline] fn h (&self) -> N { self.3 }
}

impl<N: Coordinate> Area<N> for [N;4] {
    #[inline] fn x (&self) -> N { self[0] }
    #[inline] fn y (&self) -> N { self[1] }
    #[inline] fn w (&self) -> N { self[2] }
    #[inline] fn h (&self) -> N { self[3] }
}

#[derive(Copy, Clone, PartialEq)]
pub enum Direction { Up, Down, Left, Right, }
impl Direction {
    pub fn is_up    (&self) -> bool { match self { Self::Up    => true, _ => false } }
    pub fn is_down  (&self) -> bool { match self { Self::Down  => true, _ => false } }
    pub fn is_left  (&self) -> bool { match self { Self::Left  => true, _ => false } }
    pub fn is_right (&self) -> bool { match self { Self::Right => true, _ => false } }
    /// Return next direction clockwise
    pub fn cw (&self) -> Self {
        match self {
            Self::Up    => Self::Right,
            Self::Down  => Self::Left,
            Self::Left  => Self::Up,
            Self::Right => Self::Down,
        }
    }
    /// Return next direction counterclockwise
    pub fn ccw (&self) -> Self {
        match self {
            Self::Up    => Self::Left,
            Self::Down  => Self::Right,
            Self::Left  => Self::Down,
            Self::Right => Self::Up,
        }
    }
}
