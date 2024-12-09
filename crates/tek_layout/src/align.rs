use crate::*;

impl<E: Engine> LayoutAlign<E> for E {}

pub trait LayoutAlign<E: Engine> {
    fn center_x <W: Render<E>> (w: W) -> Align<W> { Align::X(w)      }
    fn center_y <W: Render<E>> (w: W) -> Align<W> { Align::Y(w)      }
    fn center   <W: Render<E>> (w: W) -> Align<W> { Align::Center(w) }
    fn at_n     <W: Render<E>> (w: W) -> Align<W> { Align::N(w)      }
    fn at_s     <W: Render<E>> (w: W) -> Align<W> { Align::S(w)      }
    fn at_e     <W: Render<E>> (w: W) -> Align<W> { Align::E(w)      }
    fn at_w     <W: Render<E>> (w: W) -> Align<W> { Align::W(w)      }
    fn at_nw    <W: Render<E>> (w: W) -> Align<W> { Align::NW(w)     }
    fn at_sw    <W: Render<E>> (w: W) -> Align<W> { Align::SW(w)     }
    fn at_ne    <W: Render<E>> (w: W) -> Align<W> { Align::NE(w)     }
    fn at_se    <W: Render<E>> (w: W) -> Align<W> { Align::SE(w)     }
}

/// Override X and Y coordinates, aligning to corner, side, or center of area
pub enum Align<L> {
    /// Draw at center of container
    Center(L),
    /// Draw at center of X axis
    X(L),
    /// Draw at center of Y axis
    Y(L),
    /// Draw at upper left corner of contaier
    NW(L),
    /// Draw at center of upper edge of container
    N(L), 
    /// Draw at right left corner of contaier
    NE(L),
    /// Draw at center of left edge of container
    W(L), 
    /// Draw at center of right edge of container
    E(L),
    /// Draw at lower left corner of container
    SW(L),
    /// Draw at center of lower edge of container
    S(L),
    /// Draw at lower right edge of container
    SE(L)
}

impl<T> Align<T> {
    pub fn inner (&self) -> &T {
        match self {
            Self::Center(inner) => inner,
            Self::X(inner) => inner,
            Self::Y(inner) => inner,
            Self::NW(inner) => inner,
            Self::N(inner)  => inner,
            Self::NE(inner) => inner,
            Self::W(inner)  => inner,
            Self::E(inner)  => inner,
            Self::SW(inner) => inner,
            Self::S(inner)  => inner,
            Self::SE(inner) => inner,
        }
    }
}

fn align<T, N: Coordinate, R: Area<N> + From<[N;4]>> (align: &Align<T>, outer: R, inner: R) -> Option<R> {
    if outer.w() < inner.w() || outer.h() < inner.h() {
        None
    } else {
        let [ox, oy, ow, oh] = outer.xywh();
        let [ix, iy, iw, ih] = inner.xywh();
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
        })
    }
}

impl<E: Engine, T: Render<E>> Render<E> for Align<T> {
    fn min_size (&self, outer_area: E::Size) -> Perhaps<E::Size> {
        self.inner().min_size(outer_area)
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        let outer_area = to.area();
        Ok(if let Some(inner_size) = self.min_size(outer_area.wh().into())? {
            let inner_area = outer_area.clip(inner_size);
            if let Some(aligned) = align(&self, outer_area.into(), inner_area.into()) {
                to.render_in(aligned, self.inner())?
            } else {
                ()
            }
        } else {
            ()
        })
    }
}
