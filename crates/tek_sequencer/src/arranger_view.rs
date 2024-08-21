use crate::*;

/// Display mode of arranger
pub enum ArrangerViewMode {
    VerticalExpanded,
    VerticalCompact1,
    VerticalCompact2,
    Horizontal,
}

impl ArrangerViewMode {
    pub fn to_next (&mut self) {
        *self = match self {
            Self::VerticalExpanded => Self::VerticalCompact1,
            Self::VerticalCompact1 => Self::VerticalCompact2,
            Self::VerticalCompact2 => Self::Horizontal,
            Self::Horizontal       => Self::VerticalExpanded,
        }
    }
}

render!(Arranger |self, buf, area| {
    let area = Rect {
        x: area.x + 1, width: area.width - 2, y: area.y + 1, height: area.height - 2
    };
    let area = match self.mode {
        ArrangerViewMode::Horizontal =>
            super::arranger_view_h::draw(self, buf, area),
        ArrangerViewMode::VerticalCompact1 =>
            super::arranger_view_v::draw_compact_1(self, buf, area),
        ArrangerViewMode::VerticalCompact2 =>
            super::arranger_view_v::draw_compact_2(self, buf, area),
        ArrangerViewMode::VerticalExpanded =>
            super::arranger_view_v::draw_expanded(self, buf, area),
    }?;
    let area = Rect {
        x: area.x - 1,
        width: area.width + 2,
        y: area.y - 1,
        height: area.height + 2,
    };
    Lozenge(Style::default().fg(Nord::BG2)).draw(buf, area)
});
