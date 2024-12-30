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
        impl<E: Engine, T: Render<E>> $Enum<E, T> {
            fn content (&self) -> Option<impl Render<E>> {
                match self {
                    Self::_Unused(_) => None,
                    $(Self::$Variant(content) => Some(content)),+
                }
            }
        }
    }
}

/// Defines an enum that transforms its content
/// along either the X axis, the Y axis, or both.
macro_rules! transform_xy {
    (|$self:ident : $Enum:ident, $to:ident|$render:expr) => {
        content_enum!($Enum: X, Y, XY);
        impl<E: Engine, T: Render<E>> $Enum<E, T> {
            pub fn x (item: T) -> Self { Self::X(item) }
            pub fn y (item: T) -> Self { Self::Y(item) }
            pub fn xy (item: T) -> Self { Self::XY(item) }
        }
        impl<E: Engine, T: Render<E>> Render<E> for $Enum<E, T> {
            fn render (&$self, $to: &mut <E as Engine>::Output) {
                $render
            }
        }
    }
}

/// Defines an enum that transforms its content parametrically
/// along either the X axis, the Y axis, or both
macro_rules! transform_xy_unit {
    (|$self:ident : $Enum:ident, $to:ident|$render:expr) => {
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
        impl<E: Engine, T: Render<E>> $Enum<E, T> {
            fn content (&self) -> Option<impl Render<E>> {
                Some(match self {
                    Self::X(_, content)     => content,
                    Self::Y(_, content)     => content,
                    Self::XY(_, _, content) => content,
                })
            }
        }
        impl<E: Engine, T: Render<E>> Render<E> for $Enum<E, T> {
            fn render (&$self, $to: &mut E::Output) -> Usually<()> {
                $render
            }
        }
    }
}

transform_xy!(|self: Fill, to|todo!());

transform_xy_unit!(|self: Fixed, to|{
    let [x, y, w, h] = to.area().xywh();
    to.render_in(match self {
        Self::X(fw, _)      => [x, y, fw, h],
        Self::Y(fh, _)      => [x, y, w, fh],
        Self::XY(fw, fh, _) => [x, y, fw, fh],
    }, self.content())
});

transform_xy_unit!(|self: Shrink, to|to.render_in(
    [to.x(), to.y(), to.w().minus(self.dx()), to.h().minus(self.dy())],
    self.content()));

transform_xy_unit!(|self: Expand, to|to.render_in(
    [to.x(), to.y(), to.w() + self.dx(), to.h() + self.dy()],
    self.content()));

transform_xy_unit!(|self: Min, to|to.render_in(match self {
    Self::X(mw, _)      => [to.x(), to.y(), to.w().max(mw), to.h()],
    Self::Y(mh, _)      => [to.x(), to.y(), to.w(),         to.h().max(mh)],
    Self::XY(mw, mh, _) => [to.x(), to.y(), to.w().max(mw), to.h().max(mh)]
}, self.content()));

transform_xy_unit!(|self: Max, to|to.render_in(match self {
    Self::X(mw, _)      => [to.x(), to.y(), to.w().min(mw), to.h()],
    Self::Y(mh, _)      => [to.x(), to.y(), to.w(),         to.h().min(mh)],
    Self::XY(mw, mh, _) => [to.x(), to.y(), to.w().min(mw), to.h().min(mh)],
}, self.content()));

transform_xy_unit!(|self: Push, to|to.render_in(
    [to.x() + self.dx(), to.y() + self.dy(), to.w(), to.h()],
    self.content()));

transform_xy_unit!(|self: Pull, to|to.render_in(
    [to.x().minus(self.dx()), to.y().minus(self.dy()), to.w(), to.h()],
    self.content()));

transform_xy_unit!(|self: Margin, to|{
    let dx = self.dx();
    let dy = self.dy();
    to.render_in([
        to.x().minus(dx),
        to.y().minus(dy),
        to.w() + dy + dy,
        to.h() + dy + dy,
    ])
});

transform_xy_unit!(|self: Padding, to|{
    let dx = self.dx();
    let dy = self.dy();
    to.render_in([
        to.x() + dx,
        to.y() + dy,
        to.w().minus(dy + dy),
        to.h().minus(dy + dy),
    ])
});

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
