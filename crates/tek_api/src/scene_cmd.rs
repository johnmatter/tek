use crate::*;

#[derive(Clone)]
pub enum SceneCommand {
    Next,
    Prev,
    Add,
    Delete,
    MoveForward,
    MoveBack,
    RandomColor,
    SetSize(usize),
    SetZoom(usize),
}
