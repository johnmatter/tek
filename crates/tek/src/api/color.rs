use crate::*;

pub trait HasColor {
    fn color (&self) -> ItemColor;
    fn color_mut (&self) -> &mut ItemColor;
}
