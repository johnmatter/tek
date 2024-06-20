use crate::prelude::*;

pub trait Focus {
    fn focused (&self) -> Option<&Box<dyn Device>>;
    fn focused_mut (&mut self) -> Option<&mut Box<dyn Device>>;
    fn handle_focus (&mut self, event: &FocusEvent) -> Usually<bool>;
}

pub enum FocusEvent {
    Forward,
    Backward,
    Inward,
    Outward,
}

pub fn handle_focus <T: Focus> (
    state:  &mut T,
    event:  &AppEvent,
    keymap: &[KeyBinding<T>]
) -> Usually<bool> {
    let handled = if let Some(focused) = state.focused_mut() {
        focused.handle(event)
    } else {
        Ok(false)
    };
    return Ok(handled? || handle_keymap(
        state, event, keymap
    )?)
}

pub struct Rows {
    focused: bool,
    focus:   usize,
    items:   Vec<Box<dyn Device>>,
}

pub struct Columns {
    focused: bool,
    focus:   usize,
    items:   Vec<Box<dyn Device>>,
}

impl Rows {
    pub fn new (focused: bool, items: Vec<Box<dyn Device>>) -> Self {
        Self { focused, focus: 0, items }
    }
}

impl Columns {
    pub fn new (focused: bool, items: Vec<Box<dyn Device>>) -> Self {
        Self { focused, focus: 0, items }
    }
}

impl Focus for Rows {
    fn focused (&self) -> Option<&Box<dyn Device>> {
        match self.focused {
            true  => self.items.get(self.focus),
            false => None
        }
    }
    fn focused_mut (&mut self) -> Option<&mut Box<dyn Device>> {
        match self.focused {
            true  => self.items.get_mut(self.focus),
            false => None
        }
    }
    fn handle_focus (&mut self, event: &FocusEvent) -> Usually<bool> {
        match event {
            FocusEvent::Backward => {
                if self.focus == 0 {
                    self.focus = self.items.len();
                }
                self.focus = self.focus - 1;
            },
            FocusEvent::Forward => {
                self.focus = self.focus + 1;
                if self.focus >= self.items.len() {
                    self.focus = 0;
                }
            },
            FocusEvent::Inward => {
                self.focused = true;
                self.items[self.focus].handle(&AppEvent::Focus)?;
            },
            FocusEvent::Outward => {
                self.focused = false;
                self.items[self.focus].handle(&AppEvent::Blur)?;
            },
        };
        Ok(true)
    }
}

impl Focus for Columns {
    fn focused (&self) -> Option<&Box<dyn Device>> {
        match self.focused {
            true  => self.items.get(self.focus),
            false => None
        }
    }
    fn focused_mut (&mut self) -> Option<&mut Box<dyn Device>> {
        match self.focused {
            true  => self.items.get_mut(self.focus),
            false => None
        }
    }
    fn handle_focus (&mut self, event: &FocusEvent) -> Usually<bool> {
        match event {
            FocusEvent::Backward => {
                if self.focus == 0 {
                    self.focus = self.items.len();
                }
                self.focus = self.focus - 1;
            },
            FocusEvent::Forward => {
                self.focus = self.focus + 1;
                if self.focus >= self.items.len() {
                    self.focus = 0;
                }
            },
            FocusEvent::Inward => {
                self.focused = true;
                self.items[self.focus].handle(&AppEvent::Focus)?;
            },
            FocusEvent::Outward => {
                self.focused = false;
                self.items[self.focus].handle(&AppEvent::Blur)?;
            },
        };
        Ok(true)
    }
}

impl Device for Rows {
    fn handle (&mut self, event: &AppEvent) -> Usually<bool> {
        handle_focus(self, event, keymap!(Self {
            [Up,    NONE, "focus_up",   "focus row above",
                |s: &mut Self|s.handle_focus(&FocusEvent::Backward)],
            [Down,  NONE, "focus_down", "focus row below",
                |s: &mut Self|s.handle_focus(&FocusEvent::Forward)],
            [Enter, NONE, "focus_down", "focus row below",
                |s: &mut Self|s.handle_focus(&FocusEvent::Inward)],
            [Esc,   NONE, "focus_down", "focus row below",
                |s: &mut Self|s.handle_focus(&FocusEvent::Outward)]
        }))
    }
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let mut w = 0u16;
        let mut h = 0u16;
        for (i, device) in self.items.iter().enumerate() {
            let result = device.render(buf, Rect {
                x:      area.x,
                y:      area.y + h,
                width:  area.width,
                height: area.height - h
            })?;
            if i == self.focus {
                if self.focused {
                    draw_box_styled(buf, result, Some(Style::default().green().not_dim()))
                } else {
                    draw_box_styled_dotted(buf, result, Some(Style::default().green().dim()))
                };
            };
            w = w.max(result.width);
            h = h + result.height;
        }
        Ok(Rect { x: area.x, y: area.y, width: w, height: h })
    }
}

impl Device for Columns {
    fn handle (&mut self, event: &AppEvent) -> Usually<bool> {
        handle_focus(self, event, keymap!(Self {
            [Left,  NONE, "focus_up",   "focus row above",
                |s: &mut Self|s.handle_focus(&FocusEvent::Backward)],
            [Right, NONE, "focus_down", "focus row below",
                |s: &mut Self|s.handle_focus(&FocusEvent::Forward)],
            [Enter, NONE, "focus_down", "focus row below",
                |s: &mut Self|s.handle_focus(&FocusEvent::Inward)],
            [Esc,   NONE, "focus_down", "focus row below",
                |s: &mut Self|s.handle_focus(&FocusEvent::Outward)]
        }))
    }

    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        let mut w = 0u16;
        let mut h = 0u16;
        for (i, device) in self.items.iter().enumerate() {
            let result = device.render(buf, Rect {
                x: area.x + w,
                y: area.y,
                width: area.width - w,
                height: area.height
            })?;
            if i == self.focus {
                if self.focused {
                    draw_box_styled(buf, result, Some(Style::default().green().not_dim()))
                } else {
                    draw_box_styled_dotted(buf, result, Some(Style::default().green().dim()))
                };
            };
            w = w + result.width;
            h = h.max(result.height);
        }
        Ok(Rect { x: area.x, y: area.y, width: w, height: h })
    }
}
