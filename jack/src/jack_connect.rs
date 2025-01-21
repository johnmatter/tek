use crate::*;
pub trait JackPortConnect<T: PortSpec> {
    fn jack (&self) -> &JackClient;
    fn port (&self) -> &Port<T>;
    fn conn (&self) -> &[PortConnection];
    fn connect_to_matching (&mut self) -> Usually<()> {
        use PortConnectionName::*;
        use PortConnectionScope::*;
        use PortConnectionStatus::*;
        let jack = self.jack();
        for connect in self.conn().iter() {
            let mut status = vec![];
            match &connect.name {
                Exact(name) => for port in jack.ports(None, None, PortFlags::empty()).iter() {
                    if port.as_str() == &**name {
                        if let Some(port) = jack.port_by_name(port.as_str()) {
                            let port_status = Self::try_both_ways(jack, &port, &self.port());
                            let name = port.name()?.into();
                            status.push((port, name, port_status));
                            if port_status == Connected {
                                break
                            }
                        }
                    }
                },
                RegExp(re) => for port in jack.ports(Some(&re), None, PortFlags::empty()).iter() {
                    if let Some(port) = jack.port_by_name(port.as_str()) {
                        let port_status = Self::try_both_ways(jack, &port, &self.port());
                        let name = port.name()?.into();
                        status.push((port, name, port_status));
                        if port_status == Connected && connect.scope == One {
                            break
                        }
                    }
                }
            }
            *connect.status.write().unwrap() = status
        }
        Ok(())
    }
    fn try_both_ways <A, B> (
        jack: &impl ConnectPort, port_a: &Port<A>, port_b: &Port<B>
    ) -> PortConnectionStatus where A: PortSpec, B: PortSpec {
        if let Ok(_) = jack.connect_ports(port_a, port_b) {
            PortConnectionStatus::Connected
        } else if let Ok(_) = jack.connect_ports(port_b, port_a) {
            PortConnectionStatus::Connected
        } else {
            PortConnectionStatus::Mismatch
        }
    }
}
#[derive(Clone, Debug)]
pub struct PortConnection {
    pub name:   PortConnectionName,
    pub scope:  PortConnectionScope,
    pub status: Arc<RwLock<Vec<(Port<Unowned>, Arc<str>, PortConnectionStatus)>>>,
}
pub trait ConnectPort {
    fn ports (&self, re_name: Option<&str>, re_type: Option<&str>, flags: PortFlags) -> Vec<String>;
    fn port_by_name (&self, name: impl AsRef<str>) -> Option<Port<Unowned>>;
    fn connect_ports <A: PortSpec, B: PortSpec> (&self, source: &Port<A>, target: &Port<B>)
        -> Usually<()>;
    fn connect_midi_from (&self, input: &Port<MidiIn>, ports: &[impl AsRef<str>]) -> Usually<()> {
        for port in ports.iter() {
            let port = port.as_ref();
            if let Some(port) = self.port_by_name(port).as_ref() {
                self.connect_ports(port, input)?;
            } else {
                panic!("Missing MIDI output: {port}. Use jack_lsp to list all port names.");
            }
        }
        Ok(())
    }
    fn connect_midi_to (&self, output: &Port<MidiOut>, ports: &[impl AsRef<str>]) -> Usually<()> {
        for port in ports.iter() {
            let port = port.as_ref();
            if let Some(port) = self.port_by_name(port).as_ref() {
                self.connect_ports(output, port)?;
            } else {
                panic!("Missing MIDI input: {port}. Use jack_lsp to list all port names.");
            }
        }
        Ok(())
    }
    fn connect_audio_from (&self, input: &Port<AudioIn>, ports: &[impl AsRef<str>]) -> Usually<()> {
        for port in ports.iter() {
            let port = port.as_ref();
            if let Some(port) = self.port_by_name(port).as_ref() {
                self.connect_ports(port, input)?;
            } else {
                panic!("Missing MIDI output: {port}. Use jack_lsp to list all port names.");
            }
        }
        Ok(())
    }
    fn connect_audio_to (&self, output: &Port<AudioOut>, ports: &[impl AsRef<str>]) -> Usually<()> {
        for port in ports.iter() {
            let port = port.as_ref();
            if let Some(port) = self.port_by_name(port).as_ref() {
                self.connect_ports(output, port)?;
            } else {
                panic!("Missing MIDI input: {port}. Use jack_lsp to list all port names.");
            }
        }
        Ok(())
    }
}
impl<T: ConnectPort> ConnectPort for Arc<RwLock<T>> {
    fn ports (&self, re_name: Option<&str>, re_type: Option<&str>, flags: PortFlags) -> Vec<String> {
        self.read().unwrap().ports(re_name, re_type, flags)
    }
    fn port_by_name (&self, name: impl AsRef<str>) -> Option<Port<Unowned>> {
        self.read().unwrap().port_by_name(name.as_ref())
    }
    fn connect_ports <A: PortSpec, B: PortSpec> (&self, source: &Port<A>, target: &Port<B>)
        -> Usually<()>
    {
        Ok(self.read().unwrap().connect_ports(source, target)?)
    }
}
impl PortConnection {
    pub fn collect (exact: &[impl AsRef<str>], re: &[impl AsRef<str>], re_all: &[impl AsRef<str>])
        -> Vec<Self>
    {
        let mut connections = vec![];
        for port in exact.iter()  { connections.push(Self::exact(port)) }
        for port in re.iter()     { connections.push(Self::regexp(port)) }
        for port in re_all.iter() { connections.push(Self::regexp_all(port)) }
        connections
    }
    /// Connect to this exact port
    pub fn exact (name: impl AsRef<str>) -> Self {
        let name = PortConnectionName::Exact(name.as_ref().into());
        Self { name, scope: PortConnectionScope::One, status: Arc::new(RwLock::new(vec![])) }
    }
    pub fn regexp (name: impl AsRef<str>) -> Self {
        let name = PortConnectionName::RegExp(name.as_ref().into());
        Self { name, scope: PortConnectionScope::One, status: Arc::new(RwLock::new(vec![])) }
    }
    pub fn regexp_all (name: impl AsRef<str>) -> Self {
        let name = PortConnectionName::RegExp(name.as_ref().into());
        Self { name, scope: PortConnectionScope::All, status: Arc::new(RwLock::new(vec![])) }
    }
    pub fn info (&self) -> Arc<str> {
        format!("{} {} {}", match self.scope {
            PortConnectionScope::One => " ",
            PortConnectionScope::All => "*",
        }, match &self.name {
            PortConnectionName::Exact(name)  => format!("= {name}"),
            PortConnectionName::RegExp(name) => format!("~ {name}"),
        }, self.status.read().unwrap().len()).into()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PortConnectionName {
    /** Exact match */
    Exact(Arc<str>),
    /** Match regular expression */
    RegExp(Arc<str>),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PortConnectionScope { One, All }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PortConnectionStatus { Missing, Disconnected, Connected, Mismatch, }
