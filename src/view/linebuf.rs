pub struct LineBuffer {
    width: usize,
    cells: Vec<Cell>,
    style: Option<Style>,
    bg:    Cell,
}

impl LineBuffer {
    pub fn new (bg: Cell, width: usize, height: usize) -> Self {
        Self {
            style: None,
            width: width,
            cells: vec![bg.clone();width*height],
            bg,
        }
    }
    pub fn height (&self) -> usize {
        self.cells.len() / self.width
    }
    pub fn style (&mut self, style: Style) -> &mut Self {
        self.style = Some(style);
        self
    }
    pub fn no_style (&mut self) -> &mut Self {
        self.style = None;
        self
    }
    pub fn put (&mut self, data: &str, x: usize, y: usize) -> &mut Self {
        if x < self.width {
            for (i, c) in data.chars().enumerate() {
                if x + i >= self.width {
                    break;
                }
                let index = y * self.width + x + i;
                while index >= self.cells.len() {
                    self.cells.extend_from_slice(&vec![self.bg.clone();self.width]);
                }
                self.cells[index].set_char(c);
                if let Some(s) = self.style {
                    self.cells[index].set_style(s);
                }
            }
        }
        self
    }
    pub fn show (&self, buf: &mut Buffer, area: Rect, offset: isize) -> Usually<Rect> {
        let Rect { x, mut y, width, height } = area;
        for row in offset..self.height() as isize {
            let length = self.cells.len();
            let start  = ((row.max(0) as usize)*self.width).min(length);
            let end    = (((row + 1).max(0) as usize)*self.width).min(length);
            for (column, cell) in self.cells[start..end].iter().enumerate() {
                if column >= width as usize {
                    break
                }
                *buf.get_mut(x + column as u16, y + row as u16) = cell.clone();
            }
            y = y + 1;
            if y > height {
                break
            }
        }
        Ok(area)
    }
}

