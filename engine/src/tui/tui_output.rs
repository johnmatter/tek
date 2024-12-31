use crate::{*, tui::*};

pub struct TuiOut {
    pub buffer: Buffer,
    pub area:   [u16;4]
}

impl Output<Tui> for TuiOut {
    #[inline] fn area (&self) -> [u16;4] { self.area }
    #[inline] fn area_mut (&mut self) -> &mut [u16;4] { &mut self.area }
    #[inline] fn place (&mut self, area: [u16;4], content: &impl Content<Tui>) {
        let last = self.area().xywh().clone();
        //panic!("a {last:?} {area:?} {:?}", self.area);
        *self.area_mut() = area.xywh().clone();
        //panic!("b {last:?} {area:?} {:?}", self.area);
        content.render(self);
        //panic!("c {last:?} {area:?} {:?}", self.area);
        *self.area_mut() = last;
        //panic!("placed");
    }
}

impl TuiOut {
    pub fn buffer_update (&mut self, area: [u16;4], callback: &impl Fn(&mut Cell, u16, u16)) {
        buffer_update(&mut self.buffer, area, callback);
    }
    pub fn fill_bold (&mut self, area: [u16;4], on: bool) {
        if on {
            self.buffer_update(area, &|cell,_,_|cell.modifier.insert(Modifier::BOLD))
        } else {
            self.buffer_update(area, &|cell,_,_|cell.modifier.remove(Modifier::BOLD))
        }
    }
    pub fn fill_bg (&mut self, area: [u16;4], color: Color) {
        self.buffer_update(area, &|cell,_,_|{cell.set_bg(color);})
    }
    pub fn fill_fg (&mut self, area: [u16;4], color: Color) {
        self.buffer_update(area, &|cell,_,_|{cell.set_fg(color);})
    }
    pub fn fill_ul (&mut self, area: [u16;4], color: Color) {
        self.buffer_update(area, &|cell,_,_|{
            cell.modifier = ratatui::prelude::Modifier::UNDERLINED;
            cell.underline_color = color;
        })
    }
    pub fn fill_char (&mut self, area: [u16;4], c: char) {
        self.buffer_update(area, &|cell,_,_|{cell.set_char(c);})
    }
    pub fn make_dim (&mut self) {
        for cell in self.buffer.content.iter_mut() {
            cell.bg = ratatui::style::Color::Rgb(30,30,30);
            cell.fg = ratatui::style::Color::Rgb(100,100,100);
            cell.modifier = ratatui::style::Modifier::DIM;
        }
    }
    pub fn blit (
        &mut self, text: &impl AsRef<str>, x: u16, y: u16, style: Option<Style>
    ) {
        let text = text.as_ref();
        let buf = &mut self.buffer;
        if x < buf.area.width && y < buf.area.height {
            buf.set_string(x, y, text, style.unwrap_or(Style::default()));
        }
    }
    #[inline]
    pub fn with_rect (&mut self, area: [u16;4]) -> &mut Self {
        self.area = area;
        self
    }
}

impl Content<Tui> for &str {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        let w = self.chars().count() as u16;
        let y = to.y() + to.h() / 2;
        let x = (to.x() + to.w() / 2).minus(w / 2);
        [x, y, w, 1]
    }
    fn render (&self, to: &mut TuiOut) {
        to.blit(self, to.area.x(), to.area.y(), None)
    }
}

impl Content<Tui> for String {
    fn layout (&self, to: [u16;4]) -> [u16;4] {
        let w = self.chars().count() as u16;
        let y = to.y() + to.h() / 2;
        let x = (to.x() + to.w() / 2).minus(w / 2);
        [x, y, w, 1]
    }
    fn render (&self, to: &mut TuiOut) {
        to.blit(self, to.area.x(), to.area.y(), None)
    }
}

pub fn buffer_update (buf: &mut Buffer, area: [u16;4], callback: &impl Fn(&mut Cell, u16, u16)) {
    for row in 0..area.h() {
        let y = area.y() + row;
        for col in 0..area.w() {
            let x = area.x() + col;
            if x < buf.area.width && y < buf.area.height {
                callback(buf.get_mut(x, y), col, row);
            }
        }
    }
}

///////////////////////////////////////////////////////////////////////////////////////////////////

//impl Area<u16> for Rect {
    //fn x (&self) -> u16 { self.x }
    //fn y (&self) -> u16 { self.y }
    //fn w (&self) -> u16 { self.width }
    //fn h (&self) -> u16 { self.height }
//}

pub fn half_block (lower: bool, upper: bool) -> Option<char> {
    match (lower, upper) {
        (true, true)  => Some('█'),
        (true, false) => Some('▄'),
        (false, true) => Some('▀'),
        _ => None
    }
}

//impl<T: Content<Tui>> Render<Tui> for T {}
