mod focus;
pub use focus::*;
mod container;
pub use container::*;
mod scroll;
pub use scroll::*;
mod table;
pub use table::*;
mod lozenge;
pub use lozenge::*;

use crate::prelude::*;

pub fn draw_box (buffer: &mut Buffer, area: Rect) -> Rect {
    draw_box_styled(buffer, area, Some(Style::default().gray().dim()))
}

pub fn draw_box_styled (buffer: &mut Buffer, area: Rect, style: Option<Style>) -> Rect {
    if area.width < 1 || area.height < 1 {
        return area
    }
    format!("╭{}╮", "─".repeat((area.width - 2).into()))
        .blit(buffer, area.x, area.y, style);
    for y in (area.y + 1)..(area.y + area.height - 1) {
        "│".blit(buffer, area.x, y, style);
        "│".blit(buffer, area.x + area.width - 1, y, style);
    }
    format!("╰{}╯", "─".repeat((area.width - 2).into()))
        .blit(buffer, area.x, area.y + area.height - 1, style);
    area
}

pub fn draw_box_styled_dotted (buffer: &mut Buffer, area: Rect, style: Option<Style>) -> Rect {
    if area.width < 1 || area.height < 1 {
        return area
    }
    format!("╭{}╮", "┅".repeat((area.width - 2).into()))
        .blit(buffer, area.x, area.y, style);
    for y in (area.y + 1)..(area.y + area.height - 1) {
        "┇".blit(buffer, area.x, y, style);
        "┇".blit(buffer, area.x + area.width - 1, y, style);
    }
    format!("╰{}╯", "┅".repeat((area.width - 2).into()))
        .blit(buffer, area.x, area.y + area.height - 1, style);
    area
}
