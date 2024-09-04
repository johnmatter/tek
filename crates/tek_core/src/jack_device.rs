use crate::{*, jack::*};

/// A [Device] bound to a JACK client and a set of ports.
pub struct JackDevice<'a, T, U> {
    /// The active JACK client of this device.
    pub client: DynamicAsyncClient,
    /// The device state, encapsulated for sharing between threads.
    pub state:  Arc<RwLock<Box<dyn Device<'a, T, U>>>>,
    /// Unowned copies of the device's JACK ports, for connecting to the device.
    /// The "real" readable/writable `Port`s are owned by the `state`.
    pub ports:  UnownedJackPorts,
}
impl<'a, T, U> std::fmt::Debug for JackDevice<'a, T, U> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JackDevice").field("ports", &self.ports).finish()
    }
}
impl<'a, T, U> Render<'a, T, U> for JackDevice<'a, T, U> {
    fn render (&self, to: &'a mut T) -> Perhaps<U> {
        self.state.read().unwrap().render(to)
    }
}
impl<'a, T, U> Handle for JackDevice<'a, T, U> {
    fn handle (&mut self, event: &AppEvent) -> Usually<bool> {
        self.state.write().unwrap().handle(event)
    }
}
impl<'a, T, U> Ports for JackDevice<'a, T, U> {
    fn audio_ins (&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(self.ports.audio_ins.values().collect())
    }
    fn audio_outs (&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(self.ports.audio_outs.values().collect())
    }
    fn midi_ins (&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(self.ports.midi_ins.values().collect())
    }
    fn midi_outs (&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(self.ports.midi_outs.values().collect())
    }
}
impl<'a, T, U> JackDevice<'a, T, U> {
    /// Returns a locked mutex of the state's contents.
    pub fn state (&self) -> LockResult<RwLockReadGuard<Box<dyn Device<'a, T, U>>>> {
        self.state.read()
    }
    /// Returns a locked mutex of the state's contents.
    pub fn state_mut (&self) -> LockResult<RwLockWriteGuard<Box<dyn Device<'a, T, U>>>> {
        self.state.write()
    }
    pub fn connect_midi_in (&self, index: usize, port: &Port<Unowned>) -> Usually<()> {
        Ok(self.client.as_client().connect_ports(port, self.midi_ins()?[index])?)
    }
    pub fn connect_midi_out (&self, index: usize, port: &Port<Unowned>) -> Usually<()> {
        Ok(self.client.as_client().connect_ports(self.midi_outs()?[index], port)?)
    }
    pub fn connect_audio_in (&self, index: usize, port: &Port<Unowned>) -> Usually<()> {
        Ok(self.client.as_client().connect_ports(port, self.audio_ins()?[index])?)
    }
    pub fn connect_audio_out (&self, index: usize, port: &Port<Unowned>) -> Usually<()> {
        Ok(self.client.as_client().connect_ports(self.audio_outs()?[index], port)?)
    }
}

