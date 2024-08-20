use crate::*;
use tek_core::Direction;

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
    let arrangement = |buf: &mut Buffer, area: Rect| {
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
        Lozenge(Style::default().fg(Nord::bg_hi(false, false))).draw(buf, area)
    };
    let area = if let Some(direction) = self.show_sequencer {
        let arrangement = arrangement(buf, area)?;
        match direction {
            Direction::Down => {
                let sequencer = if let Some(sequencer) = self.sequencer() {
                    sequencer.render(buf, Rect {
                        y: area.y + arrangement.height,
                        height: area.height - arrangement.height,
                        ..area
                    })?
                } else {
                    Rect::default()
                };
                match self.focus_sequencer {
                    true => {
                        "[Arrows] Move, [A]dd, [D]elete, [R]ecord, [P]lay".blit(
                            buf, area.x + 1, area.height - 1, Some(Style::default().dim())
                        )?;
                    },
                    false => {
                        "[Arrows] Move, [P]lay, [R]ecord, [N]ame, [E]dit, [C-T]rack add, [C-A]dd scene".blit(
                            buf, area.x + 1, area.y + arrangement.height, Some(Style::default().dim())
                        )?;
                    },
                }
                Corners(Style::default().green().not_dim()).draw(buf, match self.focus_sequencer {
                    true => sequencer,
                    false => arrangement,
                })?;
            },
            _ => unimplemented!()
        }
        Ok(area)
    } else {
        arrangement(buf, area)
    }?;
    if let Some(ref modal) = self.modal {
        fill_bg(buf, area, Nord::bg_lo(false, false));
        fill_fg(buf, area, Nord::bg_hi(false, false));
        modal.render(buf, area)?;
    }
    Ok(area)
});
