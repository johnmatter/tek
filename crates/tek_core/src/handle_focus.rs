use crate::*;

/// A collection of [Focusable] items.
pub struct Focus {
    index: usize,
    items: Vec<Focusable>
}

impl Focus {
    pub fn new (items: Vec<Focusable>) -> Self {
        Self {
            index: 0,
            items
        }
    }
    pub fn item_mut (&mut self) -> &mut impl Handle {
        &mut self.items[self.index]
    }
    /// Select next item.
    pub fn next (&mut self) -> Usually<bool> {
        self.index = (self.index + 1) % self.items.len();
        Ok(true)
    }
    /// Select previous item.
    pub fn prev (&mut self) -> Usually<bool> {
        self.index = match self.index {
            0 => self.items.len().saturating_sub(1),
            _ => self.index - 1
        };
        Ok(true)
    }
}

handle!(Focus |self, e| Ok(
    handle_keymap(self, e, KEYMAP_FOCUS)? || self.item_mut().handle(e)?
));

pub const KEYMAP_FOCUS: &'static [KeyBinding<Focus>] = keymap!(Focus {
    [Tab, NONE,  "focus_next", "focus next item",     Focus::next],
    [Tab, SHIFT, "focus_prev", "focus previous item", Focus::prev],
});

/// A wrapper around items that can be focused.
pub enum Focusable {
    /// A monolithic focus item.
    Mono(Arc<dyn Handle + Send + Sync>),
    /// A focus item that contains other focus items.
    Poly(Box<Focusable>),
}

handle!(Focusable |self, e| { todo!("{e:?}"); Ok(false) });
