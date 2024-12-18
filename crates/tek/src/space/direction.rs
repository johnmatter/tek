use crate::*;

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
