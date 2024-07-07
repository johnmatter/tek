use crate::core::*;
mod container; pub use self::container::*;
mod scroll;    pub use self::scroll::*;

pub mod table;

pub trait Modal<T>: Device {
    fn handle_with_state (&self, state: &mut T, event: &AppEvent) -> Usually<bool>;
}

pub trait MaxHeight: Device {
    fn max_height (&self) -> u16 {
        u16::MAX
    }
}

impl<T: Device> MaxHeight for T {}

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

//struct AppLayout {
    //focus:        usize,
    //track_focus:  usize,
    //chain_focus:  usize,
    //device_focus: usize,
    //enter:        bool,
    //track_enter:  bool,
    //chain_enter:  bool,
    //device_enter: bool,
//}

//impl AppLayout {
    //fn grid (&self) -> &mut crate::model::sampler::Sampler {
        //unimplemented!();
    //}
    //fn has_track (&self) -> bool {
        //unimplemented!();
    //}
    //fn sequencer (&self) -> &mut crate::model::sampler::Sampler {
        //unimplemented!();
    //}
    //fn chain (&self) -> &mut crate::model::sampler::Sampler {
        //unimplemented!();
    //}
    //fn chains (&self) -> Vec<&mut crate::model::sampler::Sampler> {
        //unimplemented!();
    //}
    //fn devices (&self) -> Vec<&mut crate::model::sampler::Sampler> {
        //unimplemented!();
    //}
//}

//handle!(AppLayout |self, event| {
    //let mut grid      = self.grid();
    //let mut sequencer = self.sequencer();
    //let mut devices   = self.devices();
    //let mut chains    = self.chains();
//});

//struct FocusConst<'a, const N: usize>(
    //usize,
    //bool,
    //[&'a mut dyn Handle; N]
//);

//impl<'a, const N: usize> Handle for FocusConst<'a, N> {
    //fn handle (&mut self, event: &AppEvent) -> Usually<bool> {
        //Ok(true)
    //}
//}

//struct FocusDyn<'a, T: Handle>(
    //usize,
    //bool,
    //&'a mut [&mut T]
//);

//impl<'a, T: Handle> Handle for FocusDyn<'a, T> {
    //fn handle (&mut self, event: &AppEvent) -> Usually<bool> {
        //Ok(true)
    //}
//}

//render!(AppLayout |self, buf, area| {
    //Flex::col(&[
        //self.transport,
        //Flex::col(&[
            //self.grid,
            //if self.track {
                //Flex::col(&[
                    //self.sequencer,
                    //self.chain
                //])
            //} else {
                //Flex::row(&self.chains)
            //}
        //])
    //]).render(buf, area)
//})

//struct Flex<'a>(
    //FlexDir,
    //&'a [&'a dyn Render]
//);

//impl<'a> Flex<'a> {
    //pub fn row (items: &'a [impl Render]) -> Self {
        //Self(FlexDir::Row, items)
    //}
    //pub fn col (items: &'a [impl Render]) -> Self {
        //Self(FlexDir::Col, items)
    //}
    //pub fn row_rev (items: &'a [impl Render]) -> Self {
        //Self(FlexDir::RowRev, items)
    //}
    //pub fn col_rev (items: &'a [impl Render]) -> Self {
        //Self(FlexDir::ColRev, items)
    //}
//}

//enum FlexDir {
    //Row,
    //Col,
    //RowRev,
    //ColRev
//}

//impl<'a> Render for Flex<'a> {
    //fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        //let Rect { x, y, width, height } = area;
        //let (mut x2, mut y2) = (0, 0);
        //for item in self.1.iter() {
            //let Rect { width, height, .. } = item.render(buf, Rect {
                //x: x + x2, y: y + y2, width, height
            //})?;
            //let Rect { width, height, .. } = item.render(buf, match self.0 {
                //FlexDir::Row => Rect {
                    //x: x + x2,
                    //y: y + y2,
                    //width:  width  - x2,
                    //height: height - y2,
                //},
                //FlexDir::Col => Rect {
                    //x: x + x2,
                    //y: y + y2,
                    //width:  width  - x2,
                    //height: height - y2,
                //},
                //FlexDir::RowRev => Rect {
                    //x: x + width - 1 - x2,
                    //y: y + y2,
                    //width:  width  - x2,
                    //height: height - y2,
                //},
                //FlexDir::ColRev => Rect {
                    //x: x + x2,
                    //y: y + height - 1 - y2,
                    //width:  width  - x2,
                    //height: height - y2,
                //}
            //})?;
            //match self.0 {
                //FlexDir::Row => {
                    //x2 = x2 + width;
                //},
                //FlexDir::Col => {
                    //y2 = y2 + height;
                //},
                //FlexDir::RowRev => {
                    //x2 = x2 + width
                //},
                //FlexDir::ColRev => {
                    //y2 = y2 + height;
                //}
            //}
        //}
        //Ok(area)
    //}
//}
