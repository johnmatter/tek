use crate::*;

impl<'a> Render<TuiOutput<'a>, Rect> for Mixer {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        let mut x = 0;
        for channel in self.tracks.iter() {
            x = x + channel.render(buf, Rect {
                x:      area.x + x,
                y:      area.y,
                width:  area.width,
                height: area.height
            })?.width;
            if x >= area.width {
                break
            }
        }
        Ok(area)
    }
}
