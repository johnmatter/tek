use crate::*;
use super::*;

pub struct ArrangerVColSep {
    fg:       Color,
    cols:     Vec<(usize, usize)>,
    scenes_w: u16
}
from!(|state:&Arranger|ArrangerVColSep = Self {
    fg:       TuiTheme::separator_fg(false),
    cols:     ArrangerTrack::widths(&state.tracks),
    scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(&state.scenes) as u16,
});
render!(TuiOut: |self: ArrangerVColSep, to| {
    let style = Some(Style::default().fg(self.fg));
    for x in self.cols.iter().map(|col|col.1) {
        let x = self.scenes_w + to.area().x() + x as u16;
        for y in to.area().y()..to.area().y2() {
            to.blit(&"▎", x, y, style);
        }
    }
});

pub struct ArrangerVRowSep {
    fg:   Color,
    rows: Vec<(usize, usize)>,
}
from!(|args:(&Arranger, usize)|ArrangerVRowSep = Self {
    fg:   Color::Rgb(255,255,255,),
    rows: ArrangerScene::ppqs(&args.0.scenes, args.1),
});
render!(TuiOut: |self: ArrangerVRowSep, to|for y in self.rows.iter().map(|row|row.1) {
    let y = to.area().y() + (y / PPQ) as u16 + 1;
    if y >= to.buffer.area.height { break }
    for x in to.area().x()..to.area().x2().saturating_sub(2) {
        //if x < to.buffer.area.x && y < to.buffer.area.y {
            if let Some(cell) = to.buffer.cell_mut(ratatui::prelude::Position::from((x, y))) {
                cell.modifier = Modifier::UNDERLINED;
                cell.underline_color = self.fg;
            }
        //}
    }
});
