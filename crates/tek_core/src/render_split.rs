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

pub struct Split<'a, E: Engine> {
    items:     Collection<'a, E>,
    direction: Direction,
    focus:     Option<usize>
}

impl<'a, E: Engine> Split<'a, E> {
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

impl<'a, E: Engine> Collect<'a, E> for Split<'a, E> {
    fn add_box (mut self, item: Box<dyn Render<E> + 'a>) -> Self {
        self.items = self.items.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Render<E>) -> Self {
        self.items = self.items.add_ref(item);
        self
    }
}

impl<'a> Render<Tui> for Split<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        Ok(None)//Rect::default())//Some(self.render_areas(to)?.0))
    }
}

impl<'a> Split<'a, Tui> {
    pub fn render_areas (&self, to: &mut Tui) -> Usually<(Rect, Vec<Rect>)> {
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
