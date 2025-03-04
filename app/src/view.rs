use crate::*;
mod view_arranger; pub use self::view_arranger::*;
mod view_clock;    pub use self::view_clock::*;
mod view_color;    pub use self::view_color::*;
mod view_iter;     pub use self::view_iter::*;
mod view_memo;     pub use self::view_memo::*;
mod view_meter;    pub use self::view_meter::*;
mod view_sizes;    pub use self::view_sizes::*;
pub(crate) use std::fmt::Write;
pub(crate) use ::tek_tui::ratatui::prelude::Position;
pub(crate) trait ScenesColors<'a> = Iterator<Item=SceneWithColor<'a>>;
pub(crate) type  SceneWithColor<'a> = (usize, &'a Scene, usize, usize, Option<ItemPalette>);
view!(TuiOut: |self: Tek| self.size.of(View(self, self.view)); {
    ":arranger"  => self.view_arranger().boxed(),
    ":editor"    => self.editor.as_ref().map(|e|Bsp::e(e.clip_status(), e.edit_status())).boxed(),
    ":inputs"    => self.view_inputs().boxed(),
    ":outputs"   => self.view_outputs().boxed(),
    ":sample"    => ().boxed(),//self.view_sample(self.is_editing()).boxed(),
    ":sampler"   => ().boxed(),//self.view_sampler(self.is_editing(), &self.editor).boxed(),
    ":scene-add" => self.view_scene_add().boxed(),
    ":scenes"    => self.view_scenes().boxed(),
    ":transport" => self.view_transport().boxed(),
    ":status"    => self.view_status().boxed(),
    ":tracks"    => self.view_tracks().boxed(),
    ":pool"      => self.pool.as_ref()
        .map(|pool|Fixed::x(self.w_sidebar(), PoolView(self.is_editing(), pool)))
        .boxed(),
});
provide_num!(u16: |self: Tek| {
    ":h-ins"     => self.h_inputs(),
    ":h-outs"    => self.h_outputs(),
    ":h-sample"  => if self.is_editing() { 0 } else { 5 },
    ":w-samples" => if self.is_editing() { 4 } else { 11 },
    ":w-sidebar" => self.w_sidebar(),
    ":y-ins"     => (self.size.h() as u16).saturating_sub(self.h_inputs() + 1),
    ":y-outs"    => (self.size.h() as u16).saturating_sub(self.h_outputs() + 1),
    ":y-samples" => if self.is_editing() { 1 } else { 0 },
});
pub(crate) fn row <'a> (
    w: u16,
    h: u16,
    s: u16,
    a: impl Content<TuiOut> + 'a,
    b: impl Content<TuiOut> + 'a,
    c: impl Content<TuiOut> + 'a,
) -> impl Content<TuiOut> + 'a {
    Fixed::y(h, Bsp::a(
        Fill::xy(Align::c(Fixed::x(w, Align::x(b)))),
        Bsp::a(
            Fill::xy(Align::w(Fixed::x(s, a))),
            Fill::xy(Align::e(Fixed::x(s, c))),
        ),
    ))
}
pub(crate) fn row_top <'a> (
    w: u16,
    h: u16,
    s: u16,
    a: impl Content<TuiOut> + 'a,
    b: impl Content<TuiOut> + 'a,
    c: impl Content<TuiOut> + 'a,
) -> impl Content<TuiOut> + 'a {
    Fixed::y(h, Bsp::a(
        Fill::x(Align::n(Fixed::x(w, Align::x(Tui::bg(Reset, b))))),
        Bsp::a(
            Fill::x(Align::nw(Fixed::x(s, Tui::bg(Reset, a)))),
            Fill::x(Align::ne(Fixed::x(s, Tui::bg(Reset, c)))),
        ),
    ))
}
pub(crate) fn wrap (
    bg: Color,
    fg: Color,
    content: impl Content<TuiOut>
) -> impl Content<TuiOut> {
    Bsp::e(Tui::fg_bg(bg, Reset, "▐"),
        Bsp::w(Tui::fg_bg(bg, Reset, "▌"),
            Tui::fg_bg(fg, bg, content)))
}
pub(crate) fn button_2 <'a, K, L> (
    key:     K,
    label:   L,
    editing: bool,
) -> impl Content<TuiOut> + 'a where
    K: Content<TuiOut> + 'a,
    L: Content<TuiOut> + 'a,
{
    let key = Tui::fg_bg(Tui::g(0), Tui::orange(), Bsp::e(
        Tui::fg_bg(Tui::orange(), Reset, "▐"),
        Bsp::e(key, Tui::fg(Tui::g(96), "▐"))
    ));
    let label = When::new(!editing, Tui::fg_bg(Tui::g(255), Tui::g(96), label));
    Tui::bold(true, Bsp::e(key, label))
}
pub(crate) fn button_3 <'a, K, L, V> (
    key:     K,
    label:   L,
    value:   V,
    editing: bool,
) -> impl Content<TuiOut> + 'a where
    K: Content<TuiOut> + 'a,
    L: Content<TuiOut> + 'a,
    V: Content<TuiOut> + 'a,
{
    let key = Tui::fg_bg(Tui::g(0), Tui::orange(),
        Bsp::e(Tui::fg_bg(Tui::orange(), Reset, "▐"), Bsp::e(key, Tui::fg(if editing {
            Tui::g(128)
        } else {
            Tui::g(96)
        }, "▐"))));
    let label = Bsp::e(
        When::new(!editing, Bsp::e(
            Tui::fg_bg(Tui::g(255), Tui::g(96), label),
            Tui::fg_bg(Tui::g(128), Tui::g(96), "▐"),
        )),
        Bsp::e(
            Tui::fg_bg(Tui::g(224), Tui::g(128), value),
            Tui::fg_bg(Tui::g(128), Reset, "▌"),
        ));
    Tui::bold(true, Bsp::e(key, label))
}
fn heading <'a> (
    key:     &'a str,
    label:   &'a str,
    count:   usize,
    content: impl Content<TuiOut> + Send + Sync + 'a,
    editing: bool,
) -> impl Content<TuiOut> + 'a {
    let count = format!("{count}");
    Fill::xy(Align::w(Bsp::s(Fill::x(Align::w(button_3(key, label, count, editing))), content)))
}
#[cfg(test)] mod test {
    use super::*;
    #[test] fn test_view () {
        let _ = button_2("", "", true);
        let _ = button_2("", "", false);
        let _ = button_3("", "", "", true);
        let _ = button_3("", "", "", false);
        let _ = heading("", "", 0, "", true);
        let _ = heading("", "", 0, "", false);
        let _ = wrap(Reset, Reset, "");
        let _ = row(0, 0, 0, "", "", "");
        let _ = row_top(0, 0, 0, "", "", "");
    }
}
