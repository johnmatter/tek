use crate::{core::*, view::*};

pub struct Chain {
    pub name:    String,
    pub focused: bool,
    pub focus:   usize,
    pub items:   Vec<Box<dyn Device>>,
    pub view:    ChainViewMode,
    pub adding:  bool,
}
render!(Chain = crate::view::chain::render);
handle!(Chain = crate::control::chain::handle);
process!(Chain);
impl Chain {
    pub fn new (name: &str, items: Option<Vec<Box<dyn Device>>>) -> Usually<Self> {
        Ok(Self {
            name: name.into(),
            focused: false,
            focus: 0,
            items: items.unwrap_or_else(||vec![]),
            view: ChainViewMode::Column,
            adding: false
        })
    }
}

impl PortList for Chain {
    fn midi_ins (&self) -> Usually<Vec<String>> {
        if let Some(device) = self.items.get(0) {
            device.midi_ins()
        } else {
            Ok(vec![])
        }
    }
    fn audio_outs (&self) -> Usually<Vec<String>> {
        if let Some(device) = self.items.get(self.items.len().saturating_sub(1)) {
            device.audio_outs()
        } else {
            Ok(vec![])
        }
    }
}

pub fn process (_: &mut Chain, _: &Client, _: &ProcessScope) -> Control {
    Control::Continue
}
