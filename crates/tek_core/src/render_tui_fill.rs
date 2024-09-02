use crate::*;

pub struct FillBg(pub Color);

impl<'a> Render<TuiOutput<'a>, Rect> for FillBg {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        fill_bg(to.buffer, to.area, self.0);
        Ok(Some(to.area))
    }
}

pub fn make_dim (buf: &mut Buffer) {
    for cell in buf.content.iter_mut() {
        cell.bg = ratatui::style::Color::Rgb(30,30,30);
        cell.fg = ratatui::style::Color::Rgb(100,100,100);
        cell.modifier = ratatui::style::Modifier::DIM;
    }
}

pub fn buffer_update (
    buf: &mut Buffer, area: Rect, callback: &impl Fn(&mut Cell, u16, u16)
) {
    for row in 0..area.height {
        let y = area.y + row;
        for col in 0..area.width {
            let x = area.x + col;
            if x < buf.area.width && y < buf.area.height {
                callback(buf.get_mut(x, y), col, row);
            }
        }
    }
}

pub fn fill_fg (buf: &mut Buffer, area: Rect, color: Color) {
    buffer_update(buf, area, &|cell,_,_|{cell.set_fg(color);})
}

pub fn fill_bg (buf: &mut Buffer, area: Rect, color: Color) {
    buffer_update(buf, area, &|cell,_,_|{cell.set_bg(color);})
}

pub fn fill_ul (buf: &mut Buffer, area: Rect, color: Color) {
    buffer_update(buf, area, &|cell,_,_|{
        cell.modifier = ratatui::prelude::Modifier::UNDERLINED;
        cell.underline_color = color;
    })
}

pub fn fill_char (buf: &mut Buffer, area: Rect, c: char) {
    buffer_update(buf, area, &|cell,_,_|{cell.set_char(c);})
}
