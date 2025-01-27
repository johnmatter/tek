use crate::*;
pub(crate) use std::fmt::Write;
macro_rules! def_sizes_iter {
    ($Type:ident => $($Item:ty),+) => {
        pub(crate) trait $Type<'a> =
            Iterator<Item=(usize, $(&'a $Item,)+ usize, usize)> + Send + Sync + 'a;}}
def_sizes_iter!(ScenesSizes  => Scene);
def_sizes_iter!(TracksSizes  => Track);
def_sizes_iter!(InputsSizes  => JackMidiIn);
def_sizes_iter!(OutputsSizes => JackMidiOut);
def_sizes_iter!(PortsSizes   => Arc<str>, [PortConnect]);
pub(crate) trait ScenesColors<'a> = Iterator<Item=SceneColor<'a>>;
pub(crate) type SceneColor<'a> = (usize, &'a Scene, usize, usize, Option<ItemPalette>);
view!(TuiOut: |self: Tek| self.size.of(View(self, self.view)); {
    ":editor"    => (&self.editor).boxed(),
    ":inputs"    => self.view_inputs().boxed(),
    ":outputs"   => self.view_outputs().boxed(),
    ":pool"      => self.view_pool().boxed(),
    ":sample"    => ().boxed(),//self.view_sample(self.is_editing()).boxed(),
    ":sampler"   => ().boxed(),//self.view_sampler(self.is_editing(), &self.editor).boxed(),
    ":scene-add" => self.view_scene_add().boxed(),
    ":scenes"    => self.view_scenes().boxed(),
    ":status"    => self.view_editor().boxed(),
    ":toolbar"   => self.view_clock().boxed(),
    ":tracks"    => self.view_tracks().boxed(),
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
#[macro_export] macro_rules! rewrite {
    ($buf:ident, $($rest:tt)*) => { |$buf,_,_|{$buf.clear();write!($buf, $($rest)*)} }
}
impl Tek {
    fn view_editor (&self) -> impl Content<TuiOut> + use<'_> {
        self.editor.as_ref()
            .map(|e|Bsp::e(e.clip_status(), e.edit_status()))
    }
    fn view_pool (&self) -> impl Content<TuiOut> + use<'_> {
        self.pool.as_ref()
            .map(|pool|Fixed::x(self.w_sidebar(), PoolView(self.is_editing(), pool)))
    }

    pub(crate) fn w (&self) -> u16 { self.size.w() as u16 }
    pub(crate) fn h (&self) -> u16 { self.size.h() as u16 }
    pub(crate) fn w_sidebar (&self) -> u16 { self.w() / if self.is_editing() { 16 } else { 8 } as u16 }
    pub(crate) fn w_tracks_area (&self) -> u16 { self.w().saturating_sub(2 * self.w_sidebar()) }
    pub(crate) fn h_tracks_area (&self) -> u16 { self.h().saturating_sub(self.h_inputs() + self.h_outputs() + 10) }
    pub(crate) fn row <'a> (
        &'a self, 
        w: u16,
        h: u16,
        a: impl Content<TuiOut> + 'a,
        b: impl Content<TuiOut> + 'a,
        c: impl Content<TuiOut> + 'a,
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::xy(Align::c(Fixed::x(w, Align::x(b)))),
            Bsp::a(
                Fill::xy(Align::w(Fixed::x(self.w_sidebar() as u16, a))),
                Fill::xy(Align::e(Fixed::x(self.w_sidebar() as u16, c))),
            ),
        ))
    }
    pub(crate) fn row_top <'a> (
        &'a self,
        w: u16,
        h: u16,
        a: impl Content<TuiOut> + 'a,
        b: impl Content<TuiOut> + 'a,
        c: impl Content<TuiOut> + 'a,
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::a(
            Fill::x(Align::n(Fixed::x(w, Align::x(Tui::bg(Green, b))))),
            Bsp::a(
                Fill::x(Align::nw(Fixed::x(self.w_sidebar() as u16, Tui::bg(Red, a)))),
                Fill::x(Align::ne(Fixed::x(self.w_sidebar() as u16, Tui::bg(Yellow, c)))),
            ),
        ))
    }
    pub(crate) fn io_ports <'a, T: PortsSizes<'a>> (
        &'a self, fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        Map::new(iter,
            move|(index, name, connections, y, y2), _|map_south(y as u16, (y2-y) as u16, Bsp::s(
                Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(Bsp::e(" 󰣲 ", name))))),
                Map::new(||connections.iter(), move|connect, index|map_south(index as u16, 1,
                    Fill::x(Align::w(Tui::bold(false, Tui::fg_bg(fg, bg,
                        &connect.info)))))))))}
    pub(crate) fn io_connections <'a, T: PortsSizes<'a>> (
        &'a self, fg: Color, bg: Color, iter: impl Fn()->T + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        Map::new(iter,
            move|(index, name, connections, y, y2), _|map_south(y as u16, (y2-y) as u16, Bsp::s(
                Fill::x(Tui::bold(true, Self::wrap(bg, fg, Fill::x(Align::w("▞▞▞▞ ▞▞▞▞"))))),
                Map::new(||connections.iter(), move|connect, index|map_south(index as u16, 1,
                    Fill::x(Align::w(Tui::bold(false, Self::wrap(bg, fg, Fill::x(""))))))))))}
    fn heading <'a> (
        &'a self, key: &'a str, label: &'a str, count: usize,
        content: impl Content<TuiOut> + Send + Sync + 'a
    ) -> impl Content<TuiOut> + 'a {
        let count = format!("{count}");
        Fill::xy(Align::w(Bsp::s(Fill::x(Align::w(self.button3(key, label, count))), content)))
    }
    pub(crate) fn button2 <'a, K, L> (&'a self, key: K, label: L) -> impl Content<TuiOut> + 'a
    where K: Content<TuiOut> + 'a, L: Content<TuiOut> + 'a {
        let key = Tui::fg_bg(Tui::g(0), Tui::orange(),
            Bsp::e(Tui::fg_bg(Tui::orange(), Reset, "▐"), Bsp::e(key, Tui::fg(Tui::g(96), "▐"))));
        Tui::bold(true, Bsp::e(key,
            When::new(!self.is_editing(), Tui::fg_bg(Tui::g(255), Tui::g(96), label)))) }
    pub(crate) fn button3 <'a, K, L, V> (&'a self, key: K, label: L, value: V) -> impl Content<TuiOut> + 'a
    where K: Content<TuiOut> + 'a, L: Content<TuiOut> + 'a, V: Content<TuiOut> + 'a {
        let editing = self.is_editing();
        let key = Tui::fg_bg(Tui::g(0), Tui::orange(),
            Bsp::e(Tui::fg_bg(Tui::orange(), Reset, "▐"), Bsp::e(key, Tui::fg(if editing {
                Tui::g(128)
            } else {
                Tui::g(96)
            }, "▐"))));
        Tui::bold(true, Bsp::e(key, Bsp::e(
            When::new(!editing, Bsp::e(
                Tui::fg_bg(Tui::g(255), Tui::g(96), label),
                Tui::fg_bg(Tui::g(128), Tui::g(96), "▐"),
            )),
            Bsp::e(
                Tui::fg_bg(Tui::g(224), Tui::g(128), value),
                Tui::fg_bg(Tui::g(128), Reset, "▌"),
            )
        ))) }
    pub(crate) fn wrap (bg: Color, fg: Color, content: impl Content<TuiOut>) -> impl Content<TuiOut> {
        Bsp::e(Tui::fg_bg(bg, Reset, "▐"), Bsp::w(Tui::fg_bg(bg, Reset, "▌"),
            Tui::fg_bg(fg, bg, content))) }
}
#[cfg(test)] mod test {
    use super::*;
    #[test] fn test_view () {
        let app = Tek::default();
        let _ = app.view_editor();
        let _ = app.view_pool();
        let _ = app.w();
        let _ = app.w_sidebar();
        let _ = app.w_tracks_area();
        let _ = app.h();
        let _ = app.h_tracks_area();
        let _ = app.row(0, 0, "", "", "");
        let _ = app.row_top(0, 0, "", "", "");
        //let _ = app.io_ports(Reset, Reset, ||[].iter());
        //let _ = app.io_connections(Reset, Reset, ||[].iter());
        let _ = app.button2("", "");
        let _ = app.button3("", "", "");
        let _ = app.heading("", "", 0, "");
        let _ = Tek::wrap(Reset, Reset, "");
    }
}
