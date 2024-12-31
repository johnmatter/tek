use crate::*;

/// Defines an enum that wraps the same renderable item
/// but discriminates on the variant which wraps it.
///
/// It also has a special `_Unused` variant which wraps
/// the engine type using `PhantomData` to permit the
/// double generic.
macro_rules! content_enum {
    ($Enum:ident: $($Variant:ident),+ $(,)?) => {
        pub enum $Enum<E: Engine, T: Content<E>> {
            _Unused(PhantomData<E>), $($Variant(T)),+
        }
    }
}

/// Defines an enum that transforms its content
/// along either the X axis, the Y axis, or both.
macro_rules! transform_xy {
    ($self:ident : $Enum:ident |$to:ident|$area:expr) => {
        content_enum!($Enum: X, Y, XY);
        impl<E: Engine, T: Content<E>> $Enum<E, T> {
            pub fn x (item: T) -> Self { Self::X(item) }
            pub fn y (item: T) -> Self { Self::Y(item) }
            pub fn xy (item: T) -> Self { Self::XY(item) }
        }
        impl<E: Engine, T: Content<E>> Content<E> for $Enum<E, T> {
            fn content (&self) -> impl Content<E> {
                match self {
                    Self::X(item)    => item,
                    Self::Y(item)    => item,
                    Self::XY(item)   => item,
                    _ => unreachable!()
                }
            }
            fn area (&$self, $to: <E as Engine>::Area) -> <E as Engine>::Area {
                $area
            }
        }
    }
}

transform_xy!(self: Fill |to|{
    let [x0, y0, wmax, hmax] = to.xywh();
    let [x, y, w, h] = Content::area(&self.content(), to).xywh();
    return match self {
        Self::X(_)  => [x0, y, wmax, h],
        Self::Y(_)  => [x, y0, w, hmax],
        Self::XY(_) => [x0, y0, wmax, hmax],
        _ => unreachable!()
    }.into()
});

/// Defines an enum that transforms its content parametrically
/// along either the X axis, the Y axis, or both
macro_rules! transform_xy_unit {
    (|$self:ident : $Enum:ident, $to:ident|$area:expr) => {
        pub enum $Enum<E: Engine, T: Content<E>> {
            X(E::Unit, T), Y(E::Unit, T), XY(E::Unit, E::Unit, T),
        }
        impl<E: Engine, T: Content<E>> $Enum<E, T> {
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
        impl<E: Engine, T: Content<E>> Content<E> for $Enum<E, T> {
            fn content (&self) -> impl Content<E> {
                Some(match self {
                    Self::X(_, content)     => content,
                    Self::Y(_, content)     => content,
                    Self::XY(_, _, content) => content,
                })
            }
            fn area (&$self, $to: E::Area) -> E::Area {
                $area.into()
            }
        }
    }
}

transform_xy_unit!(|self: Fixed, area|{
    let area = self.content().area(area);
    match self {
        Self::X(fw, _) => [area.x(), area.y(), *fw, area.h()],
        Self::Y(fh, _) => [area.x(), area.y(), area.w(), *fh],
        Self::XY(fw, fh, _) => [area.x(), area.y(), *fw, *fh], // tagn
    }
});

transform_xy_unit!(|self: Shrink, area|{
    let area = self.content().area(area);
    [area.x(), area.y(), area.w().minus(self.dx()), area.h().minus(self.dy())]
});

transform_xy_unit!(|self: Expand, area|{
    let area = self.content().area(area);
    [area.x(), area.y(), area.w() + self.dx(), area.h() + self.dy()]
});

transform_xy_unit!(|self: Min, area|{
    let area = self.content().area(area);
    match self {
        Self::X(mw, _)      => [area.x(), area.y(), area.w().max(*mw), area.h()],
        Self::Y(mh, _)      => [area.x(), area.y(), area.w(),          area.h().max(*mh)],
        Self::XY(mw, mh, _) => [area.x(), area.y(), area.w().max(*mw), area.h().max(*mh)]
    }});

transform_xy_unit!(|self: Max, area|{
    let area = self.content().area(area);
    match self {
        Self::X(mw, _)      => [area.x(), area.y(), area.w().min(*mw), area.h()],
        Self::Y(mh, _)      => [area.x(), area.y(), area.w(),          area.h().min(*mh)],
        Self::XY(mw, mh, _) => [area.x(), area.y(), area.w().min(*mw), area.h().min(*mh)],
    }});

transform_xy_unit!(|self: Push, area|{
    let area = self.content().area(area);
    [area.x() + self.dx(), area.y() + self.dy(), area.w(), area.h()]
});

transform_xy_unit!(|self: Pull, area|{
    let area = self.content().area(area);
    [area.x().minus(self.dx()), area.y().minus(self.dy()), area.w(), area.h()]
});

transform_xy_unit!(|self: Margin, area|{
    let area = self.content().area(area);
    let dx = self.dx();
    let dy = self.dy();
    [area.x().minus(dx), area.y().minus(dy), area.w() + dy + dy, area.h() + dy + dy]
});

transform_xy_unit!(|self: Padding, area|{
    let area = self.content().area(area);
    let dx = self.dx();
    let dy = self.dy();
    [area.x() + dx, area.y() + dy, area.w().minus(dy + dy), area.h().minus(dy + dy), ]
});

#[derive(Default, Debug, Copy, Clone)]
pub enum Alignment { #[default] Center, X, Y, NW, N, NE, E, SE, S, SW, W }

pub struct Align<E: Engine, T: Content<E>>(Alignment, T, PhantomData<E>);

impl<E: Engine, T: Content<E>> Align<E, T> {
    pub fn c  (w: T) -> Self { Self(Alignment::Center, w, Default::default()) }
    pub fn x  (w: T) -> Self { Self(Alignment::X, w, Default::default())      }
    pub fn y  (w: T) -> Self { Self(Alignment::Y, w, Default::default())      }
    pub fn n  (w: T) -> Self { Self(Alignment::N, w, Default::default())      }
    pub fn s  (w: T) -> Self { Self(Alignment::S, w, Default::default())      }
    pub fn e  (w: T) -> Self { Self(Alignment::E, w, Default::default())      }
    pub fn w  (w: T) -> Self { Self(Alignment::W, w, Default::default())      }
    pub fn nw (w: T) -> Self { Self(Alignment::NW, w, Default::default())     }
    pub fn sw (w: T) -> Self { Self(Alignment::SW, w, Default::default())     }
    pub fn ne (w: T) -> Self { Self(Alignment::NE, w, Default::default())     }
    pub fn se (w: T) -> Self { Self(Alignment::SE, w, Default::default())     }
}

impl<E: Engine, T: Content<E>> Content<E> for Align<E, T> {
    fn area (&self, outer: E::Area) -> E::Area {
        align_areas(self.0, outer.xywh(), Content::area(&self.content(), outer).xywh()).into()
    }
    fn render (&self, render: &mut E::Output) {
        render.place(self.area(render.area()), &self.content())
    }
}

pub fn align_areas<N: Coordinate>(alignment: Alignment, on: [N;4], it: [N;4]) -> [N;4] {
    let [cfx, cfy] = on.center();
    let [cmx, cmy] = it.center();
    let center     = |cf, cm, m: N|if cf >= cm { m + (cf - cm) } else { m.minus(cm - cf) };
    let center_x   = center(cfx, cmx, it.x());
    let center_y   = center(cfy, cmy, it.y());
    let east_x     = on.x() + on.w().minus(it.w());
    let south_y    = on.y() + on.h().minus(it.h());
    match alignment {
        Alignment::Center => [center_x, center_y, it.w(), it.h()],
        Alignment::X      => [center_x, it.y(),   it.w(), it.h()],
        Alignment::Y      => [it.x(),   center_y, it.w(), it.h()],

        Alignment::NW     => [on.x(),   on.y(),   it.w(), it.h()],
        Alignment::N      => [center_x, on.y(),   it.w(), it.h()],
        Alignment::NE     => [east_x,   on.y(),   it.w(), it.h()],
        Alignment::E      => [east_x,   center_y, it.w(), it.h()],
        Alignment::SE     => [east_x,   south_y,  it.w(), it.h()],
        Alignment::S      => [center_x, south_y,  it.w(), it.h()],
        Alignment::SW     => [on.x(),   south_y,  it.w(), it.h()],
        Alignment::W      => [on.x(),   center_y, it.w(), it.h()],
    }
}

//fn align<E: Engine, T: Content<E>, N: Coordinate, R: Area<N> + From<[N;4]>> (align: &Align<E, T>, outer: R, content: R) -> Option<R> {
    //if outer.w() < content.w() || outer.h() < content.h() {
        //None
    //} else {
        //let [ox, oy, ow, oh] = outer.xywh();
        //let [ix, iy, iw, ih] = content.xywh();
        //Some(match align {
            //Align::Center(_) => [ox + (ow - iw) / 2.into(), oy + (oh - ih) / 2.into(), iw, ih,].into(),
            //Align::X(_)  => [ox + (ow - iw) / 2.into(), iy, iw, ih,].into(),
            //Align::Y(_)  => [ix, oy + (oh - ih) / 2.into(), iw, ih,].into(),
            //Align::NW(_) => [ox, oy, iw, ih,].into(),
            //Align::N(_)  => [ox + (ow - iw) / 2.into(), oy, iw, ih,].into(),
            //Align::NE(_) => [ox + ow - iw, oy, iw, ih,].into(),
            //Align::W(_)  => [ox, oy + (oh - ih) / 2.into(), iw, ih,].into(),
            //Align::E(_)  => [ox + ow - iw, oy + (oh - ih) / 2.into(), iw, ih,].into(),
            //Align::SW(_) => [ox, oy + oh - ih, iw, ih,].into(),
            //Align::S(_)  => [ox + (ow - iw) / 2.into(), oy + oh - ih, iw, ih,].into(),
            //Align::SE(_) => [ox + ow - iw, oy + oh - ih, iw, ih,].into(),
            //_ => unreachable!()
        //})
    //}
//}
