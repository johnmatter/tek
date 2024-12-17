use crate::*;

/// Enforce fixed size of drawing area
pub enum Fixed<E: Engine, T: Render<E>> {
    _Unused(PhantomData<E>),
    /// Enforce fixed width
    X(E::Unit, T),
    /// Enforce fixed height
    Y(E::Unit, T),
    /// Enforce fixed width and height
    XY(E::Unit, E::Unit, T),
}

impl<E: Engine, T: Render<E>> Fixed<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
            _ => unreachable!(),
        }
    }
    pub fn w (x: E::Unit, w: T) -> Fixed<E, T> {
        Self::X(x, w)
    }
    pub fn h (y: E::Unit, w: T) -> Fixed<E, T> {
        Self::Y(y, w)
    }
    pub fn wh (x: E::Unit, y: E::Unit, w: T) -> Fixed<E, T> {
        Self::XY(x, y, w)
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Fixed<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(match self {
            Self::X(w, _) =>
                if to.w() >= *w { Some([*w, to.h()].into()) } else { None },
            Self::Y(h, _) =>
                if to.h() >= *h { Some([to.w(), *h].into()) } else { None },
            Self::XY(w, h, _)
                => if to.w() >= *w && to.h() >= *h { Some([*w, *h].into()) } else { None },
            _ => unreachable!(),
        })
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        // 🡘  🡙 ←🡙→
        if let Some(size) = self.min_size(to.area().wh().into())? {
            to.render_in(to.area().clip(size).into(), self.inner())
        } else {
            Ok(())
        }
    }
}
