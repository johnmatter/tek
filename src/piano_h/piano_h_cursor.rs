use crate::*;
use super::note_y_iter;

pub struct PianoHorizontalCursor<'a>(pub(crate) &'a PianoHorizontal);
render!(<Tui>(self: PianoHorizontalCursor<'a>)
    |layout|Ok(Some([0, 0])),
    |render|Ok({
        let style = Some(Style::default().fg(self.0.color.lightest.rgb));
        let note_hi    = self.0.note_hi();
        let note_len   = self.0.note_len();
        let note_lo    = self.0.note_lo().get();
        let note_point = self.0.note_point();
        let time_point = self.0.time_point();
        let time_start = self.0.time_start().get();
        let time_zoom  = self.0.time_zoom().get();
        let [x0, y0, w, _] = render.area().xywh();
        for (area_y, screen_y, note) in note_y_iter(note_lo, note_hi, y0) {
            if note == note_point {
                for x in 0..w {
                    let screen_x = x0 + x;
                    let time_1 = time_start + x as usize * time_zoom;
                    let time_2 = time_1 + time_zoom;
                    if time_1 <= time_point && time_point < time_2 {
                        render.blit(&"█", screen_x, screen_y, style);
                        let tail = note_len as u16 / time_zoom as u16;
                        for x_tail in (screen_x + 1)..(screen_x + tail) {
                            render.blit(&"▂", x_tail, screen_y, style);
                        }
                        break
                    }
                }
                break
            }
        }
    }));
