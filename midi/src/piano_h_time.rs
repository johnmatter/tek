use crate::*;
use super::*;

pub struct PianoHorizontalTimeline<'a>(pub(crate) &'a PianoHorizontal);
render!(TuiOut: |self: PianoHorizontalTimeline<'a>, render|{
    let [x, y, w, h] = render.area();
    let style = Some(Style::default().dim());
    let length = self.0.phrase.as_ref().map(|p|p.read().unwrap().length).unwrap_or(1);
    for (area_x, screen_x) in (0..w).map(|d|(d, d+x)) {
        let t = area_x as usize * self.0.time_zoom().get();
        if t < length {
            render.blit(&"|", screen_x, y, style);
        }
    }
});
