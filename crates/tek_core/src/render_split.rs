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

pub struct Split<'a> {
    items:     Collection<'a>,
    direction: Direction,
    focus:     Option<usize>
}

impl<'a> Split<'a> {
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
    pub fn render_areas (&self, buf: &mut Buffer, area: Rect) -> Usually<(Rect, Vec<Rect>)> {
        let Rect { mut x, mut y, mut width, mut height } = area;
        let mut areas = vec![];
        for (index, item) in self.items.0.iter().enumerate() {
            if width == 0 || height == 0 {
                break
            }
            let result = item.render(buf, Rect { x, y, width, height })?;
            match self.direction {
                Direction::Down => {
                    y += result.height;
                    height = height.saturating_sub(result.height);
                },
                Direction::Right => {
                    x += result.width;
                    width = width.saturating_sub(result.width);
                },
                _ => unimplemented!()
            };
            areas.push(result);
            if self.focus == Some(index) {
                Corners(Style::default().green().not_dim()).draw(buf, result)?;
            }
        }
        Ok((area, areas))
    }
}

impl<'a> Render for Split<'a> {
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        Ok(self.render_areas(buf, area)?.0)
    }
}

impl<'a> Collect<'a> for Split<'a> {
    fn add_box (mut self, item: Box<dyn Render + 'a>) -> Self {
        self.items = self.items.add_box(item);
        self
    }
    fn add_ref (mut self, item: &'a dyn Render) -> Self {
        self.items = self.items.add_ref(item);
        self
    }
}
