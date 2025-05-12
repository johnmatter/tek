use crate::*;

impl App {
    pub fn toggle_dialog (&mut self, dialog: Option<Dialog>) {
        self.dialog = if self.dialog == dialog {
            None
        } else {
            dialog
        }
    }
    pub(crate) fn message_dismiss (&mut self) {
        self.dialog = None;
    }
}

/// Various possible dialog overlays
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Dialog {
    Help,
    Menu,
    Device(usize),
    Message(Message),
    Save,
    Load,
    Options,
}

/// Various possible messages
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Message {
    FailedToAddDevice,
}

content!(TuiOut: |self: Message| match self {
    Self::FailedToAddDevice => "Failed to add device."
});
