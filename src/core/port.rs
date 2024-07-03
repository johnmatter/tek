use crate::core::*;

/// Trait for things that may expose JACK ports.
pub trait Ports {
    fn audio_ins  <'a> (&'a self) -> Usually<Vec<&'a Port<AudioIn>>> {
        Ok(vec![])
    }
    fn audio_outs <'a> (&'a self) -> Usually<Vec<&'a Port<AudioOut>>> {
        Ok(vec![])
    }
    fn midi_ins  <'a> (&'a self) -> Usually<Vec<&'a Port<MidiIn>>> {
        Ok(vec![])
    }
    fn midi_outs <'a> (&'a self) -> Usually<Vec<&'a Port<MidiOut>>> {
        Ok(vec![])
    }
}

#[macro_export] macro_rules! ports {
    ($T:ty $({ $(audio: {
        $(ins:  |$ai_arg:ident|$ai_impl:expr,)?
        $(outs: |$ao_arg:ident|$ao_impl:expr,)?
    })? $(midi: {
        $(ins:  |$mi_arg:ident|$mi_impl:expr,)?
        $(outs: |$mo_arg:ident|$mo_impl:expr,)?
    })?})?) => {
        impl Ports for $T {$(
            $(
                $(fn audio_ins <'a> (&'a self) -> Usually<Vec<&'a Port<AudioIn>>> {
                    let cb = |$ai_arg:&'a Self|$ai_impl;
                    cb(self)
                })?
            )?
            $(
                $(fn audio_outs <'a> (&'a self) -> Usually<Vec<&'a Port<AudioOut>>> {
                    let cb = (|$ao_arg:&'a Self|$ao_impl);
                    cb(self)
                })?
            )?
        )? $(
            $(
                $(fn midi_ins <'a> (&'a self) -> Usually<Vec<&'a Port<MidiIn>>> {
                    let cb = (|$mi_arg:&'a Self|$mi_impl);
                    cb(self)
                })?
            )?
            $(
                $(fn midi_outs <'a> (&'a self) -> Usually<Vec<&'a Port<MidiOut>>> {
                    let cb = (|$mo_arg:&'a Self|$mo_impl);
                    cb(self)
                })?
            )?
        )?}
    };

}

pub struct DevicePort<T: PortSpec> {
    pub name:    String,
    pub port:    Port<T>,
    pub connect: Vec<String>,
}

impl<T: PortSpec + Default> DevicePort<T> {
    pub fn new (client: &Client, name: &str, connect: &[&str]) -> Usually<Self> {
        let mut connects = vec![];
        for port in connect.iter() {
            connects.push(port.to_string());
        }
        Ok(Self {
            name: name.to_string(),
            port: client.register_port(name, T::default())?,
            connect: connects,
        })
    }
}
