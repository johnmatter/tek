mod focus;
pub use focus::*;
mod container;
pub use container::*;
mod scroll;
pub use scroll::*;

use crate::prelude::*;

pub fn draw_box (buffer: &mut Buffer, area: Rect) -> Rect {
    if area.width < 1 || area.height < 1 {
        return area
    }
    let border = Style::default().gray().dim();
    let top    = format!("╭{}╮", "─".repeat((area.width - 2).into()));
    let bottom = format!("╰{}╯", "─".repeat((area.width - 2).into()));
    buffer.set_string(area.x, area.y, top, border);
    for y in (area.y + 1)..(area.y + area.height - 1) {
        buffer.set_string(area.x, y, format!("│"), border);
        buffer.set_string(area.x + area.width - 1, y, format!("│"), border);
    }
    buffer.set_string(area.x, area.y + area.height - 1, bottom, border);
    area
}

pub fn draw_box_styled (buffer: &mut Buffer, area: Rect, style: Option<Style>) -> Rect {
    if area.width < 1 || area.height < 1 {
        return area
    }
    let style = style.unwrap_or(Style::default());
    let top    = format!("╭{}╮", "─".repeat((area.width - 2).into()));
    let bottom = format!("╰{}╯", "─".repeat((area.width - 2).into()));
    buffer.set_string(area.x, area.y, top, style);
    for y in (area.y + 1)..(area.y + area.height - 1) {
        buffer.set_string(area.x, y, format!("│"), style);
        buffer.set_string(area.x + area.width - 1, y, format!("│"), style);
    }
    buffer.set_string(area.x, area.y + area.height - 1, bottom, style);
    area
}

pub fn draw_box_styled_dotted (buffer: &mut Buffer, area: Rect, style: Option<Style>) -> Rect {
    if area.width < 1 || area.height < 1 {
        return area
    }
    let style = style.unwrap_or(Style::default());
    let top    = format!("╭{}╮", "┅".repeat((area.width - 2).into()));
    let bottom = format!("╰{}╯", "┅".repeat((area.width - 2).into()));
    buffer.set_string(area.x, area.y, top, style);
    for y in (area.y + 1)..(area.y + area.height - 1) {
        buffer.set_string(area.x, y, format!("┇"), style);
        buffer.set_string(area.x + area.width - 1, y, format!("┇"), style);
    }
    buffer.set_string(area.x, area.y + area.height - 1, bottom, style);
    area
}
