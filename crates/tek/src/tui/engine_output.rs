use crate::*;
use ratatui::buffer::Cell;

/// Every struct that has [Content]<[Tui]> is a renderable [Render]<[Tui]>.
//impl<C: Content<Tui>> Render<Tui> for C {
    //fn min_size (&self, to: [u16;2]) -> Perhaps<E::Size> {
        //self.content().min_size(to)
    //}
    //fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        //match self.min_size(to.area().wh().into())? {
            //Some(wh) => to.render_in(to.area().clip(wh).into(), &self.content()),
            //None => Ok(())
        //}
    //}
//}

pub struct TuiOutput {
    pub buffer: Buffer,
    pub area:   [u16;4]
}

impl Output<Tui> for TuiOutput {
    #[inline] fn area (&self) -> [u16;4] { self.area }
    #[inline] fn area_mut (&mut self) -> &mut [u16;4] { &mut self.area }
    #[inline] fn render_in (&mut self,
        area:   [u16;4],
        widget: &dyn Render<Tui>
    ) -> Usually<()> {
        let last = self.area();
        *self.area_mut() = area;
        widget.render(self)?;
        *self.area_mut() = last;
        Ok(())
    }
}

impl TuiOutput {
    pub fn buffer_update (&mut self,
        area: [u16;4],
        callback: &impl Fn(&mut Cell, u16, u16)
    ) {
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

#[derive(Default)]
pub struct BigBuffer {
    pub width:   usize,
    pub height:  usize,
    pub content: Vec<Cell>
}

impl BigBuffer {
    pub fn new (width: usize, height: usize) -> Self {
        Self { width, height, content: vec![Cell::default(); width*height] }
    }
    pub fn get (&self, x: usize, y: usize) -> Option<&Cell> {
        let i = self.index_of(x, y);
        self.content.get(i)
    }
    pub fn get_mut (&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        let i = self.index_of(x, y);
        self.content.get_mut(i)
    }
    pub fn index_of (&self, x: usize, y: usize) -> usize {
        y * self.width + x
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

impl Render<Tui> for () {
    fn min_size (&self, _: [u16;2]) -> Perhaps<[u16;2]> {
        Ok(None)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        Ok(())
    }
}

impl Render<Tui> for &str {
    fn min_size (&self, _: [u16;2]) -> Perhaps<[u16;2]> {
        // TODO: line breaks
        Ok(Some([self.chars().count() as u16, 1]))
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        let [x, y, ..] = to.area();
        //let [w, h] = self.min_size(to.area().wh())?.unwrap();
        Ok(to.blit(&self, x, y, None))
    }
}

impl Render<Tui> for String {
    fn min_size (&self, _: [u16;2]) -> Perhaps<[u16;2]> {
        // TODO: line breaks
        Ok(Some([self.chars().count() as u16, 1]))
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        let [x, y, ..] = to.area();
        //let [w, h] = self.min_size(to.area().wh())?.unwrap();
        Ok(to.blit(&self, x, y, None))
    }
}

impl<T: Render<Tui>> Render<Tui> for DebugOverlay<Tui, T> {
    fn min_size (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        self.1.min_size(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        let [x, y, w, h] = to.area();
        self.1.render(to)?;
        Ok(to.blit(&format!("{w}x{h}+{x}+{y}"), x, y, Some(Style::default().green())))
    }
}

