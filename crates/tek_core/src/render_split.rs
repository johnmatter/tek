use crate::*;

#[derive(Copy, Clone)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right
}

impl Direction {
    pub fn is_down (&self) -> bool {
        match self { Self::Down => true, _ => false }
    }
    pub fn is_right (&self) -> bool {
        match self { Self::Right => true, _ => false }
    }
}

pub struct Split<'a, T, U> {
    items:     Collection<'a, T, U>,
    direction: Direction,
    focus:     Option<usize>
}

impl<'a, T, U> Split<'a, T, U> {
    pub fn new (direction: Direction) -> Self {
        Self {
            items: Collection::new(),
            direction,
            focus: None
        }
    }
    pub fn down () -> Self {
        Self::new(Direction::Down)
    }
    pub fn right () -> Self {
        Self::new(Direction::Right)
    }
    pub fn focus (mut self, focus: Option<usize>) -> Self {
        self.focus = focus;
        self
    }
}

impl<'a, T, U> Collect<'a, T, U> for Split<'a, T, U> {
    fn add_box (mut self, item: Box<dyn Render<'a, T, U> + 'a>) -> Self {
        self.items = self.items.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Render<'a, T, U>) -> Self {
        self.items = self.items.add_ref(item);
        self
    }
}

impl<'a> Render<'a, TuiOutput<'a>, Rect> for Split<'a, TuiOutput<'a>, Rect> {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        Ok(None)//Rect::default())//Some(self.render_areas(to)?.0))
    }
}

impl<'a, 'b: 'a> Split<'a, TuiOutput<'a>, Rect> {
    pub fn render_areas (&'a self, to: &mut TuiOutput<'a>) -> Usually<(Rect, Vec<Rect>)> {
        Ok((Rect::default(), vec![]))
        //let Rect { mut x, mut y, mut width, mut height } = to.area;
        //let TuiOutput { buffer, area } = to;
        //let mut areas = vec![];
        //for (index, item) in self.items.0.iter().enumerate() {
            //if width == 0 || height == 0 {
                //break
            //}
            //if let Some(result) = item.render(&mut TuiOutput {
                //buffer: to.buffer,
                //area: Rect { x, y, width, height }
            //})? {
                //match self.direction {
                    //Direction::Down => {
                        //y += result.height;
                        //height = height.saturating_sub(result.height);
                    //},
                    //Direction::Right => {
                        //x += result.width;
                        //width = width.saturating_sub(result.width);
                    //},
                    //_ => unimplemented!()
                //};
                //areas.push(result);
                //if self.focus == Some(index) {
                    //Corners(Style::default().green().not_dim()).draw(to.buffer, result)?;
                //}
            //}
        //}
        //Ok((to.area, areas))
    }
}
