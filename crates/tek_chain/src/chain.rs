use crate::*;

/// A sequencer track.
#[derive(Debug)]
pub struct Chain {
    pub name:    String,
    /// Device chain
    pub devices: Vec<JackDevice>,
    /// Device selector
    pub device:  usize,
}

handle!(Chain |self, event| handle_keymap(self, event, KEYMAP_CHAIN));

render!(Chain |self, buf, area| ChainView {
    chain:     Some(&self),
    direction: tek_core::Direction::Right,
    focused:   true,
    entered:   true,
}.render(buf, area));

impl Chain {
    pub fn new (name: &str) -> Usually<Self> {
        Ok(Self {
            name:    name.to_string(),
            devices: vec![],
            device:  0,
        })
    }
    fn get_device_mut (&self, i: usize) -> Option<RwLockWriteGuard<Box<dyn Device>>> {
        self.devices.get(i).map(|d|d.state.write().unwrap())
    }
    pub fn device_mut (&self) -> Option<RwLockWriteGuard<Box<dyn Device>>> {
        self.get_device_mut(self.device)
    }
    /// Add a device to the end of the chain.
    pub fn append_device (&mut self, device: JackDevice) -> Usually<&mut JackDevice> {
        self.devices.push(device);
        let index = self.devices.len() - 1;
        Ok(&mut self.devices[index])
    }
    //pub fn connect_first_device (&self) -> Usually<()> {
        //if let (Some(port), Some(device)) = (&self.midi_out, self.devices.get(0)) {
            //device.client.as_client().connect_ports(&port, &device.midi_ins()?[0])?;
        //}
        //Ok(())
    //}
    //pub fn connect_last_device (&self, app: &Chain) -> Usually<()> {
        //Ok(match self.devices.get(self.devices.len().saturating_sub(1)) {
            //Some(device) => {
                //app.audio_out(0).map(|left|device.connect_audio_out(0, &left)).transpose()?;
                //app.audio_out(1).map(|right|device.connect_audio_out(1, &right)).transpose()?;
                //()
            //},
            //None => ()
        //})
    //}
}

/// Key bindings for chain section.
pub const KEYMAP_CHAIN: &'static [KeyBinding<Chain>] = keymap!(Chain {
    [Up,    NONE, "chain_cursor_up",   "move cursor up", |_: &mut Chain| {
        Ok(true)
    }],
    [Down,  NONE, "chain_cursor_down", "move cursor down", |_: &mut Chain| {
        Ok(true)
    }],
    [Left,  NONE, "chain_cursor_left", "move cursor left", |app: &mut Chain| {
        //if let Some(track) = app.arranger.track_mut() {
            //track.device = track.device.saturating_sub(1);
            //return Ok(true)
        //}
        Ok(false)
    }],
    [Right, NONE, "chain_cursor_right", "move cursor right", |app: &mut Chain| {
        //if let Some(track) = app.arranger.track_mut() {
            //track.device = (track.device + 1).min(track.devices.len().saturating_sub(1));
            //return Ok(true)
        //}
        Ok(false)
    }],
    [Char('`'), NONE, "chain_mode_switch", "switch the display mode", |app: &mut Chain| {
        //app.chain_mode = !app.chain_mode;
        Ok(true)
    }],
});
