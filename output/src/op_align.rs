use crate::*;
#[derive(Debug, Copy, Clone, Default)] pub enum Alignment { #[default] Center, X, Y, NW, N, NE, E, SE, S, SW, W }
pub struct Align<A>(Alignment, A);
try_from_expr!(<'a, E>: Align<RenderBox<'a, E>>: |state, iter| {
    if let Some((Token { value: Value::Key(key), .. }, iter)) = iter.next() {
        match key {
            "align/c"  => return Some(Self::c(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/x"  => return Some(Self::x(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/y"  => return Some(Self::y(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/n"  => return Some(Self::n(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/s"  => return Some(Self::s(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/e"  => return Some(Self::e(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/w"  => return Some(Self::w(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/nw" => return Some(Self::nw(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/ne" => return Some(Self::ne(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/sw" => return Some(Self::sw(state.get_content(&iter.next()?.0.value).expect("no content"))),
            "align/se" => return Some(Self::se(state.get_content(&iter.next()?.0.value).expect("no content"))),
            _ => return None
        }
    }
});
impl<A> Align<A> {
    pub fn c  (a: A) -> Self { Self(Alignment::Center, a) }
    pub fn x  (a: A) -> Self { Self(Alignment::X,      a) }
    pub fn y  (a: A) -> Self { Self(Alignment::Y,      a) }
    pub fn n  (a: A) -> Self { Self(Alignment::N,      a) }
    pub fn s  (a: A) -> Self { Self(Alignment::S,      a) }
    pub fn e  (a: A) -> Self { Self(Alignment::E,      a) }
    pub fn w  (a: A) -> Self { Self(Alignment::W,      a) }
    pub fn nw (a: A) -> Self { Self(Alignment::NW,     a) }
    pub fn sw (a: A) -> Self { Self(Alignment::SW,     a) }
    pub fn ne (a: A) -> Self { Self(Alignment::NE,     a) }
    pub fn se (a: A) -> Self { Self(Alignment::SE,     a) }
}
impl<E: Output, A: Content<E>> Content<E> for Align<A> {
    fn content (&self) -> impl Render<E> {
        &self.1
    }
    fn layout (&self, on: E::Area) -> E::Area {
        use Alignment::*;
        let it = Render::layout(&self.content(), on).xywh();
        let cx = on.x()+(on.w().minus(it.w())/2.into());
        let cy = on.y()+(on.h().minus(it.h())/2.into());
        let fx = (on.x()+on.w()).minus(it.w());
        let fy = (on.y()+on.h()).minus(it.h());
        let [x, y] = match self.0 {
            Center => [cx, cy],
            X =>  [cx, it.y()],
            Y =>  [it.x(), cy],
            NW => [on.x(), on.y()],
            N  => [cx,     on.y()],
            NE => [fx,     on.y()],
            W  => [on.x(), cy],
            E  => [fx,     cy],
            SW => [on.x(), fy],
            S  => [cx,     fy],
            SE => [fx,     fy],
        }.into();
        [x, y, it.w(), it.h()].into()
    }
    fn render (&self, to: &mut E) {
        to.place(Content::layout(self, to.area()), &self.content())
    }
}
