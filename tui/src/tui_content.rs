use crate::*;

impl Content<TuiOut> for &str {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to.center_xy([self.chars().count() as u16, 1])
    }
    fn render (&self, to: &mut TuiOut) {
        let [x, y, ..] = Content::layout(self, to.area());
        to.blit(self, x, y, None)
    }
}

impl Content<TuiOut> for String {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to.center_xy([self.chars().count() as u16, 1])
    }
    fn render (&self, to: &mut TuiOut) {
        let [x, y, ..] = Content::layout(self, to.area());
        to.blit(self, x, y, None)
    }
}

impl<T: Content<TuiOut>> Content<TuiOut> for std::sync::Arc<T> {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        Content::<TuiOut>::layout(&**self, to)
    }
    fn render (&self, to: &mut TuiOut) {
        Content::<TuiOut>::render(&**self, to)
    }
}

impl Content<TuiOut> for std::sync::RwLock<String> {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        Content::<TuiOut>::layout(&self.read().unwrap(), to)
    }
    fn render (&self, to: &mut TuiOut) {
        Content::<TuiOut>::render(&self.read().unwrap(), to)
    }
}

impl Content<TuiOut> for std::sync::RwLockReadGuard<'_, String> {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        Content::<TuiOut>::layout(&**self, to)
    }
    fn render (&self, to: &mut TuiOut) {
        Content::<TuiOut>::render(&**self, to)
    }
}

impl Content<TuiOut> for Arc<str> {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to.center_xy([self.chars().count() as u16, 1])
    }
    fn render (&self, to: &mut TuiOut) {
        to.blit(self, to.area.x(), to.area.y(), None)
    }
}

pub struct FieldH<T, U>(pub ItemPalette, pub T, pub U);
impl<T: Content<TuiOut>, U: Content<TuiOut>> Content<TuiOut> for FieldH<T, U> {
    fn content (&self) -> impl Render<TuiOut> {
        let Self(ItemPalette { darkest, dark, lighter, lightest, .. }, title, value) = self;
        row!(
            Tui::fg_bg(dark.rgb, darkest.rgb, "▐"),
            Tui::fg_bg(lighter.rgb, dark.rgb, Tui::bold(true, title)),
            Tui::fg_bg(dark.rgb, darkest.rgb, "▌"),
            Tui::fg_bg(lightest.rgb, darkest.rgb, value),
        )
    }
}

pub struct FieldV<T, U>(pub ItemPalette, pub T, pub U);
impl<T: Content<TuiOut>, U: Content<TuiOut>> Content<TuiOut> for FieldV<T, U> {
    fn content (&self) -> impl Render<TuiOut> {
        let Self(ItemPalette { darkest, dark, lighter, lightest, .. }, title, value) = self;
        let sep1  = Tui::bg(darkest.rgb, Tui::fg(dark.rgb, "▐"));
        let sep2  = Tui::bg(darkest.rgb, Tui::fg(dark.rgb, "▌"));
        let title = Tui::bg(dark.rgb, Tui::fg(lighter.rgb, Tui::bold(true, title)));
        let value = Tui::bg(darkest.rgb, Tui::fg(lightest.rgb, value));
        Bsp::e(Bsp::s(row!(sep1, title, sep2), value), " ")
    }
}

pub struct Repeat<'a>(pub &'a str);
impl Content<TuiOut> for Repeat<'_> {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to
    }
    fn render (&self, to: &mut TuiOut) {
        let [x, y, w, h] = to.area().xywh();
        let a = self.0.len();
        for (_v, y) in (y..y+h).enumerate() {
            for (u, x) in (x..x+w).enumerate() {
                if let Some(cell) = to.buffer.cell_mut(ratatui::prelude::Position::from((x, y))) {
                    let u = u % a;
                    cell.set_symbol(&self.0[u..u+1]);
                }
            }
        }
    }
}

pub struct RepeatV<'a>(pub &'a str);
impl Content<TuiOut> for RepeatV<'_> {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to
    }
    fn render (&self, to: &mut TuiOut) {
        let [x, y, _w, h] = to.area().xywh();
        for y in y..y+h {
            if let Some(cell) = to.buffer.cell_mut(ratatui::prelude::Position::from((x, y))) {
                cell.set_symbol(&self.0);
            }
        }
    }
}

pub struct RepeatH<'a>(pub &'a str);
impl Content<TuiOut> for RepeatH<'_> {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        to
    }
    fn render (&self, to: &mut TuiOut) {
        let [x, y, w, _h] = to.area().xywh();
        for x in x..x+w {
            if let Some(cell) = to.buffer.cell_mut(ratatui::prelude::Position::from((x, y))) {
                cell.set_symbol(&self.0);
            }
        }
    }
}

/// A phat line
pub fn phat_lo (fg: Color, bg: Color) -> impl Content<TuiOut> {
    Fixed::y(1, Tui::fg_bg(fg, bg, RepeatH(&"▄")))
}
/// A phat line
pub fn phat_hi (fg: Color, bg: Color) -> impl Content<TuiOut> {
    Fixed::y(1, Tui::fg_bg(fg, bg, RepeatH(&"▀")))
}
/// A cell that is 3-row on its own, but stacks, giving (N+1)*2 rows per N cells.
pub fn phat_cell <T: Content<TuiOut>> (
    color: ItemPalette, last: ItemPalette, field: T
) -> impl Content<TuiOut> {
    Bsp::s(phat_lo(color.base.rgb, last.base.rgb),
        Bsp::n(phat_hi(color.base.rgb, last.base.rgb),
            Fixed::y(1, Fill::x(Tui::fg_bg(color.lightest.rgb, color.base.rgb, field))),
        )
    )
}
pub fn phat_cell_3 <T: Content<TuiOut>> (
    field: T, top: Color, middle: Color, bottom: Color
) -> impl Content<TuiOut> {
    Bsp::s(phat_lo(middle, top),
        Bsp::n(phat_hi(middle, bottom),
            Fill::y(Fill::x(Tui::bg(middle, field))),
        )
    )
}
pub fn phat_sel_3 <T: Content<TuiOut>> (
    selected: bool, field_1: T, field_2: T,
    top: Option<Color>,
    mid: Color,
    low: Option<Color>,
) -> impl Content<TuiOut> {
    let border = Style::default().fg(Color::Rgb(255,255,255)).bg(mid);
    let top = top.map(|top|phat_lo(mid, top));
    let low = low.map(|low|phat_hi(mid, low));
    Either::new(
        selected,
        Tui::bg(mid, Outer(true, border).enclose(
            Align::w(Bsp::s("", Bsp::n("", Fill::y(field_1))))
        )),
        Bsp::s(Fixed::y(1, top), Bsp::n(Fixed::y(1, low),
            Fill::xy(Tui::bg(mid, field_2))
        )),
    )
}

pub trait TuiStyle {
    fn fg <R: Content<TuiOut>> (color: Color, w: R) -> Foreground<R> {
        Foreground(color, w)
    }
    fn bg <R: Content<TuiOut>> (color: Color, w: R) -> Background<R> {
        Background(color, w)
    }
    fn fg_bg <R: Content<TuiOut>> (fg: Color, bg: Color, w: R) -> Background<Foreground<R>> {
        Background(bg, Foreground(fg, w))
    }
    fn bold <R: Content<TuiOut>> (enable: bool, w: R) -> Bold<R> {
        Bold(enable, w)
    }
    fn border <R: Content<TuiOut>, S: BorderStyle> (enable: bool, style: S, w: R) -> Bordered<S, R> {
        Bordered(enable, style, w)
    }
}

impl TuiStyle for Tui {}

pub struct Bold<R: Content<TuiOut>>(pub bool, R);
impl<R: Content<TuiOut>> Content<TuiOut> for Bold<R> {
    fn content (&self) -> impl Render<TuiOut> { &self.1 }
    fn render (&self, to: &mut TuiOut) {
        to.fill_bold(to.area(), self.0);
        self.1.render(to)
    }
}

pub struct Foreground<R: Content<TuiOut>>(pub Color, R);
impl<R: Content<TuiOut>> Content<TuiOut> for Foreground<R> {
    fn content (&self) -> impl Render<TuiOut> { &self.1 }
    fn render (&self, to: &mut TuiOut) {
        to.fill_fg(to.area(), self.0);
        self.1.render(to)
    }
}

pub struct Background<R: Content<TuiOut>>(pub Color, R);
impl<R: Content<TuiOut>> Content<TuiOut> for Background<R> {
    fn content (&self) -> impl Render<TuiOut> { &self.1 }
    fn render (&self, to: &mut TuiOut) {
        to.fill_bg(to.area(), self.0);
        self.1.render(to)
    }
}

pub struct Styled<R: Content<TuiOut>>(pub Option<Style>, pub R);
impl<R: Content<TuiOut>> Content<TuiOut> for Styled<R> {
    fn content (&self) -> impl Render<TuiOut> { &self.1 }
    fn render (&self, to: &mut TuiOut) {
        to.place(self.content().layout(to.area()), &self.content());
        // TODO write style over area
    }
}

pub struct Bordered<S: BorderStyle, W: Content<TuiOut>>(pub bool, pub S, pub W);
content!(TuiOut: |self: Bordered<S: BorderStyle, W: Content<TuiOut>>|Fill::xy(
    lay!(When::new(self.0, Border(self.0, self.1)), Padding::xy(1, 1, &self.2))
));

pub struct Border<S: BorderStyle>(pub bool, pub S);
render!(TuiOut: |self: Border<S: BorderStyle>, to| {
    if self.0 {
        let area = to.area();
        if area.w() > 0 && area.y() > 0 {
            to.blit(&self.1.nw(), area.x(), area.y(), self.1.style());
            to.blit(&self.1.ne(), area.x() + area.w() - 1, area.y(), self.1.style());
            to.blit(&self.1.sw(), area.x(), area.y() + area.h() - 1, self.1.style());
            to.blit(&self.1.se(), area.x() + area.w() - 1, area.y() + area.h() - 1, self.1.style());
            for x in area.x()+1..area.x()+area.w()-1 {
                to.blit(&self.1.n(), x, area.y(), self.1.style());
                to.blit(&self.1.s(), x, area.y() + area.h() - 1, self.1.style());
            }
            for y in area.y()+1..area.y()+area.h()-1 {
                to.blit(&self.1.w(), area.x(), y, self.1.style());
                to.blit(&self.1.e(), area.x() + area.w() - 1, y, self.1.style());
            }
        }
    }
});

pub trait BorderStyle: Send + Sync + Copy {
    fn enabled (&self) -> bool;
    fn enclose <W: Content<TuiOut>> (self, w: W) -> impl Content<TuiOut> {
        Bsp::b(Fill::xy(Border(self.enabled(), self)), w)
    }
    fn enclose2 <W: Content<TuiOut>> (self, w: W) -> impl Content<TuiOut> {
        Bsp::b(Margin::xy(1, 1, Fill::xy(Border(self.enabled(), self))), w)
    }
    fn enclose_bg <W: Content<TuiOut>> (self, w: W) -> impl Content<TuiOut> {
        Tui::bg(self.style().unwrap().bg.unwrap_or(Color::Reset),
            Bsp::b(Fill::xy(Border(self.enabled(), self)), w))
    }
    const NW: &'static str = "";
    const N:  &'static str = "";
    const NE: &'static str = "";
    const E:  &'static str = "";
    const SE: &'static str = "";
    const S:  &'static str = "";
    const SW: &'static str = "";
    const W:  &'static str = "";

    const N0: &'static str = "";
    const S0: &'static str = "";
    const W0: &'static str = "";
    const E0: &'static str = "";

    fn n (&self) -> &str { Self::N }
    fn s (&self) -> &str { Self::S }
    fn e (&self) -> &str { Self::E }
    fn w (&self) -> &str { Self::W }
    fn nw (&self) -> &str { Self::NW }
    fn ne (&self) -> &str { Self::NE }
    fn sw (&self) -> &str { Self::SW }
    fn se (&self) -> &str { Self::SE }
    #[inline] fn draw <'a> (
        &self, to: &mut TuiOut
    ) -> Usually<()> {
        if self.enabled() {
            self.draw_horizontal(to, None)?;
            self.draw_vertical(to, None)?;
            self.draw_corners(to, None)?;
        }
        Ok(())
    }
    #[inline] fn draw_horizontal (
        &self, to: &mut TuiOut, style: Option<Style>
    ) -> Usually<[u16;4]> {
        let area = to.area();
        let style = style.or_else(||self.style_horizontal());
        let [x, x2, y, y2] = area.lrtb();
        for x in x..x2.saturating_sub(1) {
            to.blit(&Self::N, x, y, style);
            to.blit(&Self::S, x, y2.saturating_sub(1), style)
        }
        Ok(area)
    }
    #[inline] fn draw_vertical (
        &self, to: &mut TuiOut, style: Option<Style>
    ) -> Usually<[u16;4]> {
        let area = to.area();
        let style = style.or_else(||self.style_vertical());
        let [x, x2, y, y2] = area.lrtb();
        let h = y2 - y;
        if h > 1 {
            for y in y..y2.saturating_sub(1) {
                to.blit(&Self::W, x, y, style);
                to.blit(&Self::E, x2.saturating_sub(1), y, style);
            }
        } else if h > 0 {
            to.blit(&Self::W0, x, y, style);
            to.blit(&Self::E0, x2.saturating_sub(1), y, style);
        }
        Ok(area)
    }
    #[inline] fn draw_corners (
        &self, to: &mut TuiOut, style: Option<Style>
    ) -> Usually<[u16;4]> {
        let area = to.area();
        let style = style.or_else(||self.style_corners());
        let [x, y, width, height] = area.xywh();
        if width > 1 && height > 1 {
            to.blit(&Self::NW, x, y, style);
            to.blit(&Self::NE, x + width - 1, y, style);
            to.blit(&Self::SW, x, y + height - 1, style);
            to.blit(&Self::SE, x + width - 1, y + height - 1, style);
        }
        Ok(area)
    }
    #[inline] fn style            (&self) -> Option<Style> { None }
    #[inline] fn style_horizontal (&self) -> Option<Style> { self.style() }
    #[inline] fn style_vertical   (&self) -> Option<Style> { self.style() }
    #[inline] fn style_corners    (&self) -> Option<Style> { self.style() }
}

macro_rules! border {
    ($($T:ident {
        $nw:literal $n:literal $ne:literal $w:literal $e:literal $sw:literal $s:literal $se:literal
        $($x:tt)*
    }),+) => {$(
        impl BorderStyle for $T {
            const NW: &'static str = $nw;
            const N:  &'static str = $n;
            const NE: &'static str = $ne;
            const W:  &'static str = $w;
            const E:  &'static str = $e;
            const SW: &'static str = $sw;
            const S:  &'static str = $s;
            const SE: &'static str = $se;
            $($x)*
            fn enabled (&self) -> bool { false }
        }
        #[derive(Copy, Clone)] pub struct $T(pub bool, pub Style);
        impl Content<TuiOut> for $T {
            fn render (&self, to: &mut TuiOut) {
                if self.enabled() { let _ = self.draw(to); }
            }
        }
    )+}
}

border! {
    Square {
        "┌" "─" "┐"
        "│"     "│"
        "└" "─" "┘" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    SquareBold {
        "┏" "━" "┓"
        "┃"     "┃"
        "┗" "━" "┛" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    TabLike {
        "╭" "─" "╮"
        "│"     "│"
        "│" " " "│" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Lozenge {
        "╭" "─" "╮"
        "│"     "│"
        "╰" "─" "╯" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Brace {
        "╭" "" "╮"
        "│"    "│"
        "╰" "" "╯" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    LozengeDotted {
        "╭" "┅" "╮"
        "┇"     "┇"
        "╰" "┅" "╯" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Quarter {
        "▎" "▔" "🮇"
        "▎"     "🮇"
        "▎" "▁" "🮇" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    QuarterV {
        "▎" "" "🮇"
        "▎"    "🮇"
        "▎" "" "🮇" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Chamfer {
        "🭂" "▔" "🭍"
        "▎"     "🮇"
        "🭓" "▁" "🭞" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Corners {
        "🬆" "" "🬊" // 🬴 🬸
        ""     ""
        "🬱" "" "🬵" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    CornersTall {
        "🭽" "" "🭾"
        ""     ""
        "🭼" "" "🭿" fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Outer {
        "🭽" "▔" "🭾"
        "▏"     "▕"
        "🭼" "▁" "🭿"
        const W0: &'static str = "[";
        const E0: &'static str = "]";
        const N0: &'static str = "⎴";
        const S0: &'static str = "⎵";
        fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Phat {
        "▄" "▄" "▄"
        "█"     "█"
        "▀" "▀" "▀"
        fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Rugged {
        "▄" "▂" "▄"
        "▐"     "▌"
        "▀" "🮂" "▀"
        fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Skinny {
        "▗" "▄" "▖"
        "▐"     "▌"
        "▝" "▀" "▘"
        fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Brackets {
        "⎡" "" "⎤"
        ""     ""
        "⎣" "" "⎦"
        const W0: &'static str = "[";
        const E0: &'static str = "]";
        const N0: &'static str = "⎴";
        const S0: &'static str = "⎵";
        fn style (&self) -> Option<Style> { Some(self.1) }
    },
    Reticle {
        "⎡" "" "⎤"
        ""     ""
        "⎣" "" "⎦"
        const W0: &'static str = "╟";
        const E0: &'static str = "╢";
        const N0: &'static str = "┯";
        const S0: &'static str = "┷";
        fn style (&self) -> Option<Style> { Some(self.1) }
    }
}

//pub trait TuiStyle: Render<TuiOut> + Sized {
    //fn fg (self, color: Color) -> impl Render<TuiOut> {
        //Layers::new(move |add|{ add(&Foreground(color))?; add(&self) })
    //}
    //fn bg (self, color: Color) -> impl Render<TuiOut> {
        //Layers::new(move |add|{ add(&Background(color))?; add(&self) })
    //}
    //fn bold (self, on: bool) -> impl Render<TuiOut> {
        //Layers::new(move |add|{ add(&Bold(on))?; add(&self) })
    //}
    //fn border <S: BorderStyle> (self, style: S) -> impl Render<TuiOut> {
        //Bordered(style, self)
    //}
//}

//impl<R: Content<TuiOut>> TuiStyle for R {}

//impl<S: BorderStyle> Content<TuiOut> for Border<S> {
//}

//impl<S: BorderStyle, R: Content<TuiOut>> Content<TuiOut> for Bordered<S, R> {
    //fn content (&self) -> impl Render<TuiOut> {
        //let content: &dyn Content<TuiOut> = &self.1;
        //lay! { content.padding_xy(1, 1), Border(self.0) }.fill_xy()
    //}
//}
