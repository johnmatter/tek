use crate::*;

impl<E: Engine, W: Render<E>> LayoutFill<E> for W {}

pub trait LayoutFill<E: Engine>: Render<E> + Sized {
    fn fill_x (self) -> Fill<E, Self> {
        Fill::X(self)
    }
    fn fill_y (self) -> Fill<E, Self> {
        Fill::Y(self)
    }
    fn fill_xy (self) -> Fill<E, Self> {
        Fill::XY(self)
    }
}

pub enum Fill<E: Engine, W: Render<E>> {
    X(W),
    Y(W),
    XY(W),
    _Unused(PhantomData<E>)
}

impl<E: Engine, W: Render<E>> Fill<E, W> {
    fn inner (&self) -> &W {
        match self {
            Self::X(inner)  => &inner,
            Self::Y(inner)  => &inner,
            Self::XY(inner) => &inner,
            _ => unreachable!(),
        }
    }
}

impl<E: Engine, W: Render<E>> Render<E> for Fill<E, W> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        let area = self.inner().min_size(to.into())?;
        if let Some(area) = area {
            Ok(Some(match self {
                Self::X(_)  => [to.w().into(), area.h()],
                Self::Y(_)  => [area.w(), to.h().into()],
                Self::XY(_) => [to.w().into(), to.h().into()],
                _ => unreachable!(),
            }.into()))
        } else {
            Ok(None)
        }
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        self.inner().render(to)
    }
}
