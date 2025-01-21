use crate::*;

macro_rules! impl_port {
    ($Name:ident $Spec:ident |$jack:ident, $name:ident|$port:expr) => {
        #[derive(Debug)] pub struct $Name {
            /// Handle to JACK client, for receiving reconnect events.
            pub jack: JackClient,
            /// Port name
            pub name: Arc<str>,
            /// Port handle.
            pub port: Port<$Spec>,
            /// List of ports to connect to.
            pub conn: Vec<PortConnection>
        }
        impl AsRef<Port<$Spec>> for $Name { fn as_ref (&self) -> &Port<$Spec> { &self.port } }
        impl $Name {
            pub fn new ($jack: &JackClient, name: impl AsRef<str>, connect: &[PortConnection])
                -> Usually<Self>
            {
                let $name = name.as_ref();
                let mut port = Self {
                    jack: $jack.clone(),
                    port: $port?,
                    name: $name.into(),
                    conn: connect.to_vec()
                };
                port.connect_to_matching()?;
                Ok(port)
            }
        }
        impl JackPortConnect<$Spec> for $Name {
            fn jack (&self) -> &JackClient  { &self.jack }
            fn port (&self) -> &Port<$Spec> { &self.port }
            fn conn (&self) -> &[PortConnection] { self.conn.as_slice() }
        }
    };
}
impl_port! { JackAudioIn  AudioIn  |jack, name|jack.audio_in(name)  }
impl_port! { JackAudioOut AudioOut |jack, name|jack.audio_out(name) }
impl_port! { JackMidiIn   MidiIn   |jack, name|jack.midi_in(name)   }
impl_port! { JackMidiOut  MidiOut  |jack, name|jack.midi_out(name)  }


/// This is a utility trait for things that may register or connect [Port]s.
/// It contains shorthand methods to this purpose. It's implemented for
/// `Arc<RwLock<JackClient>>` for terse port registration in the
/// `init` callback of [jack::Client::activate_with].
pub trait RegisterPort {
    fn midi_in   (&self, name: impl AsRef<str>) -> Usually<Port<MidiIn>>;
    fn midi_out  (&self, name: impl AsRef<str>) -> Usually<Port<MidiOut>>;
    fn audio_in  (&self, name: impl AsRef<str>) -> Usually<Port<AudioIn>>;
    fn audio_out (&self, name: impl AsRef<str>) -> Usually<Port<AudioOut>>;
}
impl<T: RegisterPort> RegisterPort for Arc<RwLock<T>> {
    fn midi_in (&self, name: impl AsRef<str>) -> Usually<Port<MidiIn>> {
        self.read().unwrap().midi_in(name)
    }
    fn midi_out (&self, name: impl AsRef<str>) -> Usually<Port<MidiOut>> {
        self.read().unwrap().midi_out(name)
    }
    fn audio_in (&self, name: impl AsRef<str>) -> Usually<Port<AudioIn>> {
        self.read().unwrap().audio_in(name)
    }
    fn audio_out (&self, name: impl AsRef<str>) -> Usually<Port<AudioOut>> {
        self.read().unwrap().audio_out(name)
    }
}

///// Collection of JACK ports as [AudioIn]/[AudioOut]/[MidiIn]/[MidiOut].
//#[derive(Default, Debug)]
//pub struct JackPorts {
    //pub audio_ins: BTreeMap<String, Port<AudioIn>>,
    //pub midi_ins: BTreeMap<String, Port<MidiIn>>,
    //pub audio_outs: BTreeMap<String, Port<AudioOut>>,
    //pub midi_outs: BTreeMap<String, Port<MidiOut>>,
//}

///// Collection of JACK ports as [Unowned].
//#[derive(Default, Debug)]
//pub struct UnownedJackPorts {
    //pub audio_ins: BTreeMap<String, Port<Unowned>>,
    //pub midi_ins: BTreeMap<String, Port<Unowned>>,
    //pub audio_outs: BTreeMap<String, Port<Unowned>>,
    //pub midi_outs: BTreeMap<String, Port<Unowned>>,
//}

//impl JackPorts {
    //pub fn clone_unowned(&self) -> UnownedJackPorts {
        //let mut unowned = UnownedJackPorts::default();
        //for (name, port) in self.midi_ins.iter() {
            //unowned.midi_ins.insert(name.clone(), port.clone_unowned());
        //}
        //for (name, port) in self.midi_outs.iter() {
            //unowned.midi_outs.insert(name.clone(), port.clone_unowned());
        //}
        //for (name, port) in self.audio_ins.iter() {
            //unowned.audio_ins.insert(name.clone(), port.clone_unowned());
        //}
        //for (name, port) in self.audio_outs.iter() {
            //unowned
                //.audio_outs
                //.insert(name.clone(), port.clone_unowned());
        //}
        //unowned
    //}
//}

///// Implement the `Ports` trait.
//#[macro_export]
//macro_rules! ports {
    //($T:ty $({ $(audio: {
        //$(ins:  |$ai_arg:ident|$ai_impl:expr,)?
        //$(outs: |$ao_arg:ident|$ao_impl:expr,)?
    //})? $(midi: {
        //$(ins:  |$mi_arg:ident|$mi_impl:expr,)?
        //$(outs: |$mo_arg:ident|$mo_impl:expr,)?
    //})?})?) => {
        //impl Ports for $T {$(
            //$(
                //$(fn audio_ins <'a> (&'a self) -> Usually<Vec<&'a Port<Unowned>>> {
                    //let cb = |$ai_arg:&'a Self|$ai_impl;
                    //cb(self)
                //})?
            //)?
            //$(
                //$(fn audio_outs <'a> (&'a self) -> Usually<Vec<&'a Port<Unowned>>> {
                    //let cb = (|$ao_arg:&'a Self|$ao_impl);
                    //cb(self)
                //})?
            //)?
        //)? $(
            //$(
                //$(fn midi_ins <'a> (&'a self) -> Usually<Vec<&'a Port<Unowned>>> {
                    //let cb = (|$mi_arg:&'a Self|$mi_impl);
                    //cb(self)
                //})?
            //)?
            //$(
                //$(fn midi_outs <'a> (&'a self) -> Usually<Vec<&'a Port<Unowned>>> {
                    //let cb = (|$mo_arg:&'a Self|$mo_impl);
                    //cb(self)
                //})?
            //)?
        //)?}
    //};
//}

/// Trait for things that may expose JACK ports.
pub trait Ports {
    fn audio_ins(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
    fn audio_outs(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
    fn midi_ins(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
    fn midi_outs(&self) -> Usually<Vec<&Port<Unowned>>> {
        Ok(vec![])
    }
}

fn register_ports<T: PortSpec + Copy>(
    client: &Client,
    names: Vec<String>,
    spec: T,
) -> Usually<BTreeMap<String, Port<T>>> {
    names
        .into_iter()
        .try_fold(BTreeMap::new(), |mut ports, name| {
            let port = client.register_port(&name, spec)?;
            ports.insert(name, port);
            Ok(ports)
        })
}

fn query_ports(client: &Client, names: Vec<String>) -> BTreeMap<String, Port<Unowned>> {
    names.into_iter().fold(BTreeMap::new(), |mut ports, name| {
        let port = client.port_by_name(&name).unwrap();
        ports.insert(name, port);
        ports
    })
}

