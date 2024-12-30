use crate::*;

/// Defines an enum that wraps the same renderable item
/// but discriminates on the variant which wraps it.
///
/// It also has a special `_Unused` variant which wraps
/// the engine type using `PhantomData` to permit the
/// double generic.
macro_rules! content_enum {
    ($Enum:ident: $($Variant:ident),+ $(,)?) => {
        pub enum $Enum<E: Engine, T: Render<E>> {
            _Unused(PhantomData<E>), $($Variant(T)),+
        }
        impl<E: Engine, T: Render<E>> Content<E> for $Enum<E, T> {
            fn content (&self) -> Option<impl Render<E>> {
                match self {
                    Self::_Unused(_) => None,
                    $(Self::$Variant(content) => Some(content)),+
                }
            }
        }
    }
}

macro_rules! transform_xy {
    ($Enum:ident) => {
        content_enum!($Enum: X, Y, XY);
        impl<E: Engine, T: Render<E>> $Enum<E, T> {
            pub fn x (item: T) -> Self { Self::X(item) }
            pub fn y (item: T) -> Self { Self::Y(item) }
            pub fn xy (item: T) -> Self { Self::XY(item) }
        }
    }
}

macro_rules! transform_xy_unit {
    ($Enum:ident $(
        |$self1:ident, $to1:ident|$min_size:expr,
        |$self2:ident, $to2:ident|$render:expr
    )?) => {
        pub enum $Enum<E: Engine, T: Render<E>> {
            X(E::Unit, T), Y(E::Unit, T), XY(E::Unit, E::Unit, T),
        }
        impl<E: Engine, T: Render<E>> $Enum<E, T> {
            pub fn x (x: E::Unit, item: T) -> Self { Self::X(x, item) }
            pub fn y (y: E::Unit, item: T) -> Self { Self::Y(y, item) }
            pub fn xy (x: E::Unit, y: E::Unit, item: T) -> Self { Self::XY(x, y, item) }
            pub fn dx (&self) -> E::Unit {
                match self {
                    Self::X(x, _)     => *x,
                    Self::Y(_, _)     => E::Unit::zero(),
                    Self::XY(x, _, _) => *x,
                }
            }
            pub fn dy (&self) -> E::Unit {
                match self {
                    Self::X(_, _)     => E::Unit::zero(),
                    Self::Y(y, _)     => *y,
                    Self::XY(_, y, _) => *y,
                }
            }
        }
        impl<E: Engine, T: Render<E>> Content<E> for $Enum<E, T> {
            fn content (&self) -> Option<impl Render<E>> {
                Some(match self {
                    Self::X(_, content) => content,
                    Self::Y(_, content) => content,
                    Self::XY(_, _, content) => content,
                })
            }
        }
        $(
            impl<E: Engine, T: Render<E>> Render<E> for $Enum<E, T> {
                fn min_size (&$self1, $to1: E::Size) -> Perhaps<E::Size> {
                    $min_size
                }
                fn render (&$self2, $to2: &mut E::Output) -> Usually<()> {
                    $render
                }
            }
        )?
    }
}

transform_xy!(Fill);

transform_xy_unit!(Fixed);

transform_xy_unit!(Shrink);

transform_xy_unit!(Expand);

transform_xy_unit!(Min);

transform_xy_unit!(Max);

transform_xy_unit!(Push
    |self, to|self.content().min_size(to),
    |self, to|Ok(if let Some(size) = self.min_size(to.area().wh().into())? {
        to.render_in([
            to.area().x() + self.dx(),
            to.area().y() + self.dy(),
            size.w(),
            size.h(),
        ].into(), &self.content())?;
    }));

transform_xy_unit!(Pull
    |self, to|self.content().min_size(to),
    |self, to|Ok(if let Some(size) = self.min_size(to.area().wh().into())? {
        to.render_in([
            to.area().x().minus(self.dx()),
            to.area().y().minus(self.dy()),
            size.w(),
            size.h(),
        ].into(), &self.content())?;
    }));

transform_xy_unit!(Padding);
impl<E: Engine, T: Render<E>> Render<E> for Padding<E, T> {
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        match self {
            Self::X(x, content) => Push::x(*x, Shrink::x(*x, content)),
            Self::Y(y, content) => Push::y(*y, Shrink::y(*y, content)),
            Self::XY(x, y, content) => Push::xy(*x, *y, Shrink::xy(*x, *y, content)),
        }.render(to)
    }
}

transform_xy_unit!(Margin);
impl<E: Engine, T: Render<E>> Render<E> for Margin<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        match *self {
            Self::X(x, ref content) => Expand::x(x + x, content),
            Self::Y(y, ref content) => Expand::y(y + y, content),
            Self::XY(x, y, ref content) => Expand::xy(x + x, y + y, content),
        }.min_size(to)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        match *self {
            Self::X(x, ref content) => Push::x(x, content),
            Self::Y(y, ref content) => Push::y(y, content),
            Self::XY(x, y, ref content) => Push::xy(x, y, content),
        }.render(to)
    }
}

content_enum!(Align: Center, X, Y, NW, N, NE, E, SE, S, SW, W);
impl<E: Engine, T: Render<E>> Align<E, T> {
    pub fn c  (w: T) -> Self { Self::Center(w) }
    pub fn x  (w: T) -> Self { Self::X(w)      }
    pub fn y  (w: T) -> Self { Self::Y(w)      }
    pub fn n  (w: T) -> Self { Self::N(w)      }
    pub fn s  (w: T) -> Self { Self::S(w)      }
    pub fn e  (w: T) -> Self { Self::E(w)      }
    pub fn w  (w: T) -> Self { Self::W(w)      }
    pub fn nw (w: T) -> Self { Self::NW(w)     }
    pub fn sw (w: T) -> Self { Self::SW(w)     }
    pub fn ne (w: T) -> Self { Self::NE(w)     }
    pub fn se (w: T) -> Self { Self::SE(w)     }
}

fn align<E: Engine, T: Render<E>, N: Coordinate, R: Area<N> + From<[N;4]>> (align: &Align<E, T>, outer: R, content: R) -> Option<R> {
    if outer.w() < content.w() || outer.h() < content.h() {
        None
    } else {
        let [ox, oy, ow, oh] = outer.xywh();
        let [ix, iy, iw, ih] = content.xywh();
        Some(match align {
            Align::Center(_) => [ox + (ow - iw) / 2.into(), oy + (oh - ih) / 2.into(), iw, ih,].into(),
            Align::X(_)  => [ox + (ow - iw) / 2.into(), iy, iw, ih,].into(),
            Align::Y(_)  => [ix, oy + (oh - ih) / 2.into(), iw, ih,].into(),
            Align::NW(_) => [ox, oy, iw, ih,].into(),
            Align::N(_)  => [ox + (ow - iw) / 2.into(), oy, iw, ih,].into(),
            Align::NE(_) => [ox + ow - iw, oy, iw, ih,].into(),
            Align::W(_)  => [ox, oy + (oh - ih) / 2.into(), iw, ih,].into(),
            Align::E(_)  => [ox + ow - iw, oy + (oh - ih) / 2.into(), iw, ih,].into(),
            Align::SW(_) => [ox, oy + oh - ih, iw, ih,].into(),
            Align::S(_)  => [ox + (ow - iw) / 2.into(), oy + oh - ih, iw, ih,].into(),
            Align::SE(_) => [ox + ow - iw, oy + oh - ih, iw, ih,].into(),
            _ => unreachable!()
        })
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Align<E, T> {
    fn min_size (&self, outer_area: E::Size) -> Perhaps<E::Size> {
        self.content().min_size(outer_area)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        let outer_area = to.area();
        Ok(if let Some(content_size) = self.min_size(outer_area.wh().into())? {
            let content_area = outer_area.clip(content_size);
            if let Some(aligned) = align(&self, outer_area.into(), content_area.into()) {
                to.render_in(aligned, &self.content())?
            }
        })
    }
}

impl<E: Engine, T: Render<E>> Shrink<E, T> {
    fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Expand<E, T> {
    fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Shrink<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [
                if to.w() > w { to.w() - w } else { 0.into() },
                to.h()
            ],
            Self::Y(h, _)     => [
                to.w(),
                if to.h() > h { to.h() - h } else { 0.into() }
            ],
            Self::XY(w, h, _) => [
                if to.w() > w { to.w() - w } else { 0.into() },
                if to.h() > h { to.h() - h } else { 0.into() }
            ],
        }.into()))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Expand<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [to.w() + w, to.h()],
            Self::Y(h, _)     => [to.w(), to.h() + h],
            Self::XY(w, h, _) => [to.w() + w, to.h() + h],
        }.into()))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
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
    pub fn w (fill: W) -> Self {
        Self::X(fill)
    }
    pub fn h (fill: W) -> Self {
        Self::Y(fill)
    }
    pub fn wh (fill: W) -> Self {
        Self::XY(fill)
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

impl<E: Engine, T: Render<E>> Fixed<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
    pub fn w (x: E::Unit, w: T) -> Self {
        Self::X(x, w)
    }
    pub fn h (y: E::Unit, w: T) -> Self {
        Self::Y(y, w)
    }
    pub fn wh (x: E::Unit, y: E::Unit, w: T) -> Self {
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

impl<E: Engine, T: Render<E>> Min<E, T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Min<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [to.w().max(w), to.h()],
            Self::Y(h, _)     => [to.w(), to.h().max(h)],
            Self::XY(w, h, _) => [to.w().max(w), to.h().max(h)],
        }.into()))
    }
    // TODO: 🡘  🡙 ←🡙→
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
}

impl<E: Engine, T: Render<E>> Max<E, T> {
    fn inner (&self) -> &T {
        match self {
            Self::X(_, i) => i,
            Self::Y(_, i) => i,
            Self::XY(_, _, i) => i,
        }
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Max<E, T> {
    fn min_size (&self, to: E::Size) -> Perhaps<E::Size> {
        Ok(self.inner().min_size(to)?.map(|to|match *self {
            Self::X(w, _)     => [to.w().min(w), to.h()],
            Self::Y(h, _)     => [to.w(), to.h().min(h)],
            Self::XY(w, h, _) => [to.w().min(w), to.h().min(h)],
        }.into()))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        Ok(self.min_size(to.area().wh().into())?
            .map(|size|to.render_in(to.area().clip(size).into(), self.inner()))
            .transpose()?.unwrap_or(()))
    }
}
