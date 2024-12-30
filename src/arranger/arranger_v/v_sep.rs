use crate::*;
use super::*;

pub struct ArrangerVColSep {
    fg:       Color,
    cols:     Vec<(usize, usize)>,
    scenes_w: u16
}
from!(|state:&ArrangerTui|ArrangerVColSep = Self {
    fg:       TuiTheme::separator_fg(false),
    cols:     ArrangerTrack::widths(&state.tracks),
    scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(&state.scenes) as u16,
});
render!(<Tui>(self: ArrangerVColSep)
    |layout|Ok(Some([0, 0])),
    |render|{
        let style = Some(Style::default().fg(self.fg));
        Ok(for x in self.cols.iter().map(|col|col.1) {
            let x = self.scenes_w + render.area().x() + x as u16;
            for y in render.area().y()..render.area().y2() {
                render.blit(&"▎", x, y, style);
            }
        })
    });

pub struct ArrangerVRowSep {
    fg:   Color,
    rows: Vec<(usize, usize)>,
}
from!(|args:(&ArrangerTui, usize)|ArrangerVRowSep = Self {
    fg:   TuiTheme::separator_fg(false),
    rows: ArrangerScene::ppqs(&args.0.scenes, args.1),
});
render!(<Tui>(self: ArrangerVRowSep)
    |layout|Ok(Some([0, 0])),
    |render|Ok(for y in self.rows.iter().map(|row|row.1) {
        let y = render.area().y() + (y / PPQ) as u16 + 1;
        if y >= render.buffer.area.height { break }
        for x in render.area().x()..render.area().x2().saturating_sub(2) {
            if x < render.buffer.area.x && y < render.buffer.area.y {
                let cell = render.buffer.get_mut(x, y);
                cell.modifier = Modifier::UNDERLINED;
                cell.underline_color = self.fg;
            }
        }
    }));
