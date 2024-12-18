use crate::*;

/// Implement [Audio]: provide JACK callbacks.
#[macro_export] macro_rules! audio {
    (|$self:ident:$Struct:ident$(<$($L:lifetime),*$($T:ident$(:$U:path)?),*>)?,$c:ident,$s:ident|$cb:expr) => {
        impl $(<$($L),*$($T $(: $U)?),*>)? Audio for $Struct $(<$($L),*$($T),*>)? {
            #[inline] fn process (&mut $self, $c: &Client, $s: &ProcessScope) -> Control { $cb }
        }
    }
}

/// Trait for thing that has a JACK process callback.
pub trait Audio: Send + Sync {
    fn process (&mut self, _: &Client, _: &ProcessScope) -> Control {
        Control::Continue
    }
    fn callback (
        state: &Arc<RwLock<Self>>, client: &Client, scope: &ProcessScope
    ) -> Control where Self: Sized {
        if let Ok(mut state) = state.write() {
            state.process(client, scope)
        } else {
            Control::Quit
        }
    }
}


/// Trait for things that wrap a JACK client.
pub trait AudioEngine {

    fn transport (&self) -> Transport {
        self.client().transport()
    }

    fn port_by_name (&self, name: &str) -> Option<Port<Unowned>> {
        self.client().port_by_name(name)
    }

    fn register_port <PS: PortSpec> (&self, name: &str, spec: PS) -> Usually<Port<PS>> {
        Ok(self.client().register_port(name, spec)?)
    }

    fn client (&self) -> &Client;

    fn activate (
        self,
        process: impl FnMut(&Arc<RwLock<Self>>, &Client, &ProcessScope) -> Control + Send + 'static
    ) -> Usually<Arc<RwLock<Self>>> where Self: Send + Sync + 'static;

    fn thread_init (&self, _: &Client) {}

    unsafe fn shutdown (&mut self, _status: ClientStatus, _reason: &str) {}

    fn freewheel (&mut self, _: &Client, _enabled: bool) {}

    fn client_registration (&mut self, _: &Client, _name: &str, _reg: bool) {}

    fn port_registration (&mut self, _: &Client, _id: PortId, _reg: bool) {}

    fn ports_connected (&mut self, _: &Client, _a: PortId, _b: PortId, _are: bool) {}

    fn sample_rate (&mut self, _: &Client, _frames: Frames) -> Control {
        Control::Continue
    }

    fn port_rename (&mut self, _: &Client, _id: PortId, _old: &str, _new: &str) -> Control {
        Control::Continue
    }

    fn graph_reorder (&mut self, _: &Client) -> Control {
        Control::Continue
    }

    fn xrun (&mut self, _: &Client) -> Control {
        Control::Continue
    }
}
