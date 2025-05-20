use crate::*;

//impl_port!(AudioInput: AudioOut -> AudioIn  |j, n|j.register_port::<AudioOut>(n));

#[derive(Debug)] pub struct AudioInput<'j> {
    /// Handle to JACK client, for receiving reconnect events.
    jack: Jack<'j>,
    /// Port name
    name: Arc<str>,
    /// Port handle.
    port: Port<AudioOut>,
    /// List of ports to connect to.
    connections: Vec<PortConnect>
}
impl<'j> AsRef<Port<AudioOut>> for AudioInput<'j> {
    fn as_ref (&self) -> &Port<AudioOut> { &self.port }
}
impl<'j> AudioInput<'j> {
    pub fn new (jack: &Jack, name: impl AsRef<str>, connect: &[PortConnect])
        -> Usually<Self>
    {
        let port = Self {
            port: jack.register_port::<AudioIn>(name.as_ref())?,
            jack,
            name: name.into(),
            connections: connect.to_vec()
        };
        port.connect_to_matching()?;
        Ok(port)
    }
    pub fn name (&self) -> &Arc<str> { &self.name }
    pub fn port (&self) -> &Port<AudioOut> { &self.port }
    pub fn port_mut (&mut self) -> &mut Port<AudioOut> { &mut self.port }
    pub fn into_port (self) -> Port<AudioOut> { self.port }
    pub fn close (self) -> Usually<()> {
        let Self { jack, port, .. } = self;
        Ok(jack.with_client(|client|client.unregister_port(port))?)
    }
}
impl<'j> HasJack<'j> for AudioInput<'j> {
    fn jack (&self) -> &'j Jack<'j> { &self.jack }
}
impl<'j> JackPort<'j> for AudioInput<'j> {
    type Port = AudioIn;
    type Pair = AudioOut;
    fn port (&self) -> &Port<AudioOut> { &self.port }
}
//impl<'j, T: AsRef<str>> ConnectTo<'j, T> for AudioInput<'j> {
    //fn connect_to (&self, to: &T) -> Usually<PortConnectStatus> {
        //self.with_client(|c|if let Some(ref port) = c.port_by_name(to.as_ref()) {
            //self.connect_to(port)
        //} else {
            //Ok(Missing)
        //})
    //}
//}
connect_to!(<'j>|self: AudioInput<'j>, port: &str|{
    self.with_client(|c|if let Some(ref port) = c.port_by_name(port.as_ref()) {
        self.connect_to(port)
    } else {
        Ok(Missing)
    })
});
connect_to!(<'j>|self: AudioInput<'j>, port: Port<AudioOut>|{
    self.with_client(|c|Ok(if let Ok(_) = c.connect_ports(&self.port, port) {
        Connected
    } else if let Ok(_) = c.connect_ports(port, &self.port) {
        Connected
    } else {
        Mismatch
    }))
});
connect_to!(<'j>|self: AudioInput<'j>, port: Port<Unowned>|{
    self.with_client(|c|Ok(if let Ok(_) = c.connect_ports(&self.port, port) {
        Connected
    } else if let Ok(_) = c.connect_ports(port, &self.port) {
        Connected
    } else {
        Mismatch
    }))
});
impl<'j> ConnectAuto<'j> for AudioInput<'j> {
    fn connections (&self) -> &[PortConnect] {
        &self.connections
    }
}
