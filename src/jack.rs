use crate::core::*;

submod!( device event factory ports );

pub use ::_jack::{
    AsyncClient,
    AudioIn,
    AudioOut,
    Client,
    ClientOptions,
    ClientStatus,
    ClosureProcessHandler,
    Control,
    CycleTimes,
    Frames,
    MidiIn,
    MidiIter,
    MidiOut,
    NotificationHandler,
    Port,
    PortFlags,
    PortId,
    PortSpec,
    ProcessHandler,
    ProcessScope,
    RawMidi,
    Transport,
    TransportState,
    TransportStatePosition,
    Unowned
};

pub enum JackClient {
    Inactive(Client),
    Active(DynamicAsyncClient),
}

impl JackClient {
    pub fn client (&self) -> &Client {
        match self {
            Self::Inactive(ref client) =>
                client,
            Self::Active(ref client) =>
                client.as_client(),
        }
    }
    pub fn transport (&self) -> Transport {
        match self {
            Self::Inactive(client) =>
                client.transport(),
            Self::Active(client) =>
                client.as_client().transport(),
        }
    }
    fn register_port <PS: PortSpec> (&self, name: &str, spec: PS) -> Usually<Port<PS>> {
        Ok(match self {
            Self::Inactive(client) =>
                client.register_port(name, spec)?,
            Self::Active(client) =>
                client.as_client().register_port(name, spec)?,
        })
    }
    pub fn activate <T: Send + Sync + 'static> (
        self,
        state: &Arc<RwLock<T>>,
        mut process: impl FnMut(&Arc<RwLock<T>>, &Client, &ProcessScope)->Control + Send + 'static
    ) -> Usually<Self> {
        Ok(match self {
            Self::Active(_) => self,
            Self::Inactive(client) => Self::Active(client.activate_async(
                Notifications(Box::new(move|_|{/*TODO*/})
                    as Box<dyn Fn(AppEvent) + Send + Sync>),
                ClosureProcessHandler::new(Box::new({
                    let state = state.clone();
                    move|c: &Client, s: &ProcessScope|process(&state, c, s)
                }) as BoxedProcessHandler)
            )?)
        })
    }
}

pub type DynamicAsyncClient =
    AsyncClient<DynamicNotifications, DynamicProcessHandler>;

type DynamicProcessHandler =
    ClosureProcessHandler<BoxedProcessHandler>;

pub type BoxedProcessHandler =
    Box<dyn FnMut(&Client, &ProcessScope)-> Control + Send>;

/// Trait for things that have a JACK process callback.
pub trait Process {
    fn process (&mut self, _: &Client, _: &ProcessScope) -> Control {
        Control::Continue
    }
}

/// Define the JACK process callback associated with a struct.
#[macro_export] macro_rules! process {
    ($T:ty) => {
        impl Process for $T {}
    };
    ($T:ty |$self:ident, $c:ident, $s:ident|$block:tt) => {
        impl Process for $T {
            fn process (&mut $self, $c: &Client, $s: &ProcessScope) -> Control {
                $block
            }
        }
    };
    ($T:ty = $process:path) => {
        impl Process for $T {
            fn process (&mut self, c: &Client, s: &ProcessScope) -> Control {
                $process(self, c, s)
            }
        }
    }
}

/// Just run thing with JACK. Returns the activated client.
pub fn jack_run <T: Sync> (name: &str, app: &Arc<RwLock<T>>) -> Usually<DynamicAsyncClient>
    where T: Handle + Process + Send + 'static
{
    let options = ClientOptions::NO_START_SERVER;
    let (client, _status) = Client::new(name, options)?;
    Ok(client.activate_async(
        Notifications(Box::new({
            let _app = app.clone();
            move|_event|{
                // FIXME: this deadlocks
                //app.lock().unwrap().handle(&event).unwrap();
            }
        }) as Box<dyn Fn(AppEvent) + Send + Sync>),
        ClosureProcessHandler::new(Box::new({
            let app = app.clone();
            move|c: &Client, s: &ProcessScope|{
                app.write().unwrap().process(c, s)
                //Control::Continue
            }
        }) as BoxedProcessHandler)
    )?)
}

pub trait ProcessSplit {
    fn process_in (&mut self, _: &Client, _: &ProcessScope) -> Usually<()>;
    fn process_out (&self, _: &Client, _: &ProcessScope) -> Usually<()>;
}

impl<T: ProcessSplit> Process for T {
    fn process (&mut self, c: &Client, s: &ProcessScope) -> Control {
        self.process_in(c, s).unwrap();
        self.process_out(c, s).unwrap();
        Control::Continue
    }
}

/// Just run thing with JACK. Returns the activated client.
pub fn jack_run_split <T: Sync> (name: &str, app: &Arc<RwLock<T>>) -> Usually<DynamicAsyncClient>
    where T: Handle + ProcessSplit + Send + 'static
{
    let options = ClientOptions::NO_START_SERVER;
    let (client, _status) = Client::new(name, options)?;
    Ok(client.activate_async(
        Notifications(Box::new({
            let _app = app.clone();
            move|_event|{
                // FIXME: this deadlocks
                //app.lock().unwrap().handle(&event).unwrap();
            }
        }) as Box<dyn Fn(AppEvent) + Send + Sync>),
        ClosureProcessHandler::new(Box::new({
            let app = app.clone();
            move|c: &Client, s: &ProcessScope|{
                app.write().unwrap().process_in(c, s).unwrap();
                app.read().unwrap().process_out(c, s).unwrap();
                Control::Continue
            }
        }) as BoxedProcessHandler)
    )?)
}
