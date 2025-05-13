use crate::*;

pub trait RenderTracks {
}

impl<T: HasTracks> Audio for T {
}
