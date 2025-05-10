use crate::*;

has_size!(<TuiOut>|self: MidiEditor|&self.size);

content!(TuiOut: |self: MidiEditor| {
    self.autoscroll();
    //self.autozoom();
    self.size.of(&self.mode)
});
