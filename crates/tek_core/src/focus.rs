use crate::*;

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum FocusCommand {
    Next,
    Prev,
    Up,
    Down,
    Left,
    Right,
    Enter,
    Exit
}

impl<F: FocusOrder + FocusGrid + FocusEnter> Command<F> for FocusCommand {
    fn execute (self, state: &mut F) -> Perhaps<FocusCommand> {
        use FocusCommand::*;
        match self {
            Next  => { state.focus_next();  },
            Prev  => { state.focus_prev();  },
            Up    => { state.focus_up();    },
            Down  => { state.focus_down();  },
            Left  => { state.focus_left();  },
            Right => { state.focus_right(); },
            Enter => { state.focus_enter(); },
            Exit  => { state.focus_exit();  },
            _    => {}
        }
        Ok(None)
    }
}

pub trait HasFocus {
    type Item: Copy + PartialEq + Debug;
    fn focused (&self) -> Self::Item;
    fn focus (&mut self, target: Self::Item);
}

pub trait FocusOrder {
    fn focus_next (&mut self);
    fn focus_prev (&mut self);
}

pub trait FocusEnter {
    type Item: Copy + PartialEq + Debug;
    fn focus_enter (&mut self) {}
    fn focus_exit (&mut self) {}
    fn focus_entered (&self) -> Option<Self::Item>;
}

pub trait FocusGrid {
    type Item: Copy + PartialEq + Debug;
    fn focus_layout (&self) -> &[&[Self::Item]];
    fn focus_cursor (&self) -> (usize, usize);
    fn focus_cursor_mut (&mut self) -> &mut (usize, usize);
    fn focus_update (&mut self) {}
    fn focus_up (&mut self) {
        let layout = self.focus_layout();
        let (x, y) = self.focus_cursor();
        let next_y = if y == 0 { layout.len().saturating_sub(1) } else { y - 1 };
        let next_x = if layout[y].len() == layout[next_y].len() { x } else {
            ((x as f32 / layout[y].len() as f32) * layout[next_y].len() as f32) as usize
        };
        *self.focus_cursor_mut() = (next_x, next_y);
        self.focus_update();
    }
    fn focus_down (&mut self) {
        let layout = self.focus_layout();
        let (x, y) = self.focus_cursor();
        let next_y = if y >= layout.len().saturating_sub(1) { 0 } else { y + 1 };
        let next_x = if layout[y].len() == layout[next_y].len() { x } else {
            ((x as f32 / layout[y].len() as f32) * layout[next_y].len() as f32) as usize
        };
        *self.focus_cursor_mut() = (next_x, next_y);
        self.focus_update();
    }
    fn focus_left (&mut self) {
        let layout = self.focus_layout();
        let (x, y) = self.focus_cursor();
        let next_x = if x == 0 { layout[y].len().saturating_sub(1) } else { x - 1 };
        *self.focus_cursor_mut() = (next_x, y);
        self.focus_update();
    }
    fn focus_right (&mut self) {
        let layout = self.focus_layout();
        let (x, y) = self.focus_cursor();
        let next_x = if x >= layout[y].len().saturating_sub(1) { 0 } else { x + 1 };
        *self.focus_cursor_mut() = (next_x, y);
        self.focus_update();
    }
}

impl<T, U> HasFocus for U
where
    T: Copy + PartialEq + Debug,
    U: FocusGrid<Item = T> + FocusOrder,
{
    type Item = T;
    fn focused (&self) -> Self::Item {
        let (x, y) = self.focus_cursor();
        self.focus_layout()[y][x]
    }
    fn focus (&mut self, target: Self::Item) {
        while self.focused() != target {
            self.focus_next()
        }
    }
}

impl<T, U> FocusOrder for U
where
    T: Copy + PartialEq + Debug,
    U: HasFocus<Item = T> + FocusGrid<Item = T> + FocusEnter
{
    fn focus_next (&mut self) {
        let current = self.focused();
        let (x, y) = self.focus_cursor();
        if x < self.focus_layout()[y].len().saturating_sub(1) {
            self.focus_right();
        } else {
            self.focus_down();
            self.focus_cursor_mut().0 = 0;
        }
        if self.focused() == current { // FIXME: prevent infinite loop
            self.focus_next()
        }
        self.focus_exit();
        self.focus_update();
    }
    fn focus_prev (&mut self) {
        let current = self.focused();
        let (x, _) = self.focus_cursor();
        if x > 0 {
            self.focus_left();
        } else {
            self.focus_up();
            let (_, y) = self.focus_cursor();
            let next_x = self.focus_layout()[y].len().saturating_sub(1);
            self.focus_cursor_mut().0 = next_x;
        }
        if self.focused() == current { // FIXME: prevent infinite loop
            self.focus_prev()
        }
        self.focus_exit();
        self.focus_update();
    }
}
