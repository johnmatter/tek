use crate::*;

pub trait BorderStyle {
    const NW: &'static str = "";
    const N:  &'static str = "";
    const NE: &'static str = "";
    const E:  &'static str = "";
    const SE: &'static str = "";
    const S:  &'static str = "";
    const SW: &'static str = "";
    const W:  &'static str = "";

    #[inline]
    fn draw <'a> (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        self.draw_horizontal(to.buffer, to.area, None)?;
        self.draw_vertical(to.buffer, to.area, None)?;
        self.draw_corners(to.buffer, to.area, None)?;
        Ok(Some(to.area))
    }

    #[inline]
    fn draw_horizontal (&self, buf: &mut Buffer, area: Rect, style: Option<Style>) -> Usually<Rect> {
        let style = style.or_else(||self.style_horizontal());
        for x in area.x..(area.x+area.width).saturating_sub(1) {
            self.draw_north(buf, x, area.y, style)?;
            self.draw_south(buf, x, (area.y + area.height).saturating_sub(1), style)?;
        }
        Ok(area)
    }
    #[inline]
    fn draw_north (&self, buf: &mut Buffer, x: u16, y: u16, style: Option<Style>) -> Perhaps<Rect> {
        Self::N.blit(buf, x, y, style)
    }
    #[inline]
    fn draw_south (&self, buf: &mut Buffer, x: u16, y: u16, style: Option<Style>) -> Perhaps<Rect> {
        Self::S.blit(buf, x, y, style)
    }

    #[inline]
    fn draw_vertical (&self, buf: &mut Buffer, area: Rect, style: Option<Style>) -> Usually<Rect> {
        let style = style.or_else(||self.style_vertical());
        for y in area.y..(area.y+area.height).saturating_sub(1) {
            Self::W.blit(buf, area.x, y, style)?;
            Self::E.blit(buf, area.x + area.width - 1, y, style)?;
        }
        Ok(area)
    }

    #[inline]
    fn draw_corners (&self, buf: &mut Buffer, area: Rect, style: Option<Style>) -> Usually<Rect> {
        let style = style.or_else(||self.style_corners());
        if area.width > 0 && area.height > 0 {
            Self::NW.blit(buf, area.x, area.y, style)?;
            Self::NE.blit(buf, area.x + area.width - 1, area.y, style)?;
            Self::SW.blit(buf, area.x, area.y + area.height - 1, style)?;
            Self::SE.blit(buf, area.x + area.width - 1, area.y + area.height - 1, style)?;
        }
        Ok(area)
    }

    #[inline]
    fn style (&self) -> Option<Style> {
        None
    }
    #[inline]
    fn style_horizontal (&self) -> Option<Style> {
        self.style()
    }
    #[inline]
    fn style_vertical (&self) -> Option<Style> {
        self.style()
    }
    #[inline]
    fn style_corners (&self) -> Option<Style> {
        self.style()
    }
}

macro_rules! border {
    ($($T:ty {
        $nw:literal $n:literal $ne:literal $w:literal $e:literal $sw:literal $s:literal $se:literal
        $($x:tt)*
    }),+) => {
        $(impl BorderStyle for $T {
            const NW: &'static str = $nw;
            const N:  &'static str = $n;
            const NE: &'static str = $ne;
            const W:  &'static str = $w;
            const E:  &'static str = $e;
            const SW: &'static str = $sw;
            const S:  &'static str = $s;
            const SE: &'static str = $se;
            $($x)*
        })+
    }
}

pub struct Lozenge(pub Style);
pub struct LozengeV(pub Style);
pub struct LozengeDotted(pub Style);
pub struct Quarter(pub Style);
pub struct QuarterV(pub Style);
pub struct Chamfer(pub Style);
pub struct Corners(pub Style);

border! {
    Lozenge {
        "╭" "─" "╮"
        "│"     "│"
        "╰" "─" "╯"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    LozengeV {
        "╭" "" "╮"
        "│"    "│"
        "╰" "" "╯"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    LozengeDotted {
        "╭" "┅" "╮"
        "┇"     "┇"
        "╰" "┅" "╯"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Quarter {
        "▎" "▔" "🮇"
        "▎"     "🮇"
        "▎" "▁" "🮇"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    QuarterV {
        "▎" "" "🮇"
        "▎"    "🮇"
        "▎" "" "🮇"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Chamfer {
        "🭂" "▔" "🭍"
        "▎"     "🮇"
        "🭓" "▁" "🭞"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Corners {
        "🬆" "" "🬊" // 🬴 🬸
        ""     ""
        "🬱" "" "🬵"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    }
}
