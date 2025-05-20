use crate::*;
use super::*;
use self::JackState::*;

impl<'j, T: Has<Jack<'j>>> HasJack<'j> for T {
    fn jack (&'j self) -> &'j Jack<'j> { self.get() }
}
impl<'j> HasJack<'j> for Jack<'j> {
    fn jack (&'j self) -> &'j Jack<'j> { self }
}
impl<'j> HasJack<'j> for &Jack<'j> {
    fn jack (&'j self) -> &'j Jack<'j> { self }
}

/// Things that can provide a [jack::Client] reference.
pub trait HasJack<'j> {
    /// Return the internal [jack::Client] handle
    /// that lets you call the JACK API.
    fn jack (&'j self) -> &'j Jack<'j>;
    /// Run the JACK thread.
    fn run <T: Audio + Send + Sync + 'j> (
        &self, cb: impl FnOnce(&Jack)->Usually<T>
    ) -> Usually<Arc<RwLock<T>>> {
        let jack = self.jack();
        let app = Arc::new(RwLock::new(cb(jack)?));
        let mut state = Activating;
        std::mem::swap(&mut*jack.state.write().unwrap(), &mut state);
        if let Inactive(client) = state {
            let client = client.activate_async(
                // This is the misc notifications handler. It's a struct that wraps a [Box]
                // which performs type erasure on a callback that takes [JackEvent], which is
                // one of the available misc notifications.
                Notifications(Box::new({
                    let app = app.clone();
                    move|event|app.write().unwrap().handle(event)
                }) as BoxedJackEventHandler<'j>),
                // This is the main processing handler. It's a struct that wraps a [Box]
                // which performs type erasure on a callback that takes [Client] and [ProcessScope]
                // and passes them down to the `app`'s `process` callback, which in turn
                // implements audio and MIDI input and output on a realtime basis.
                ClosureProcessHandler::new(Box::new({
                    let app = app.clone();
                    move|c: &_, s: &_|if let Ok(mut app) = app.write() {
                        app.process(c, s)
                    } else {
                        Control::Quit
                    }
                }) as BoxedAudioHandler),
            )?;
            *jack.state.write().unwrap() = Active(client);
        } else {
            unreachable!();
        }
        Ok(app)
    }
    /// Run something with the client.
    fn with_client <T> (&self, op: impl FnOnce(&Client)->T) -> T {
        match &*self.jack().state.read().unwrap() {
            Inert                => panic!("jack client not activated"),
            Inactive(ref client) => op(client),
            Activating           => panic!("jack client has not finished activation"),
            Active(ref client)   => op(client.as_client()),
        }
    }
    fn port_by_name (&self, name: &str) -> Option<Port<Unowned>> {
        self.with_client(|client|client.port_by_name(name))
    }
    fn port_by_id (&self, id: u32) -> Option<Port<Unowned>> {
        self.with_client(|c|c.port_by_id(id))
    }
    fn register_port <PS: PortSpec + Default> (&self, name: impl AsRef<str>) -> Usually<Port<PS>> {
        self.with_client(|client|Ok(client.register_port(name.as_ref(), PS::default())?))
    }
    fn sync_lead (&self, enable: bool, cb: impl Fn(TimebaseInfo)->Position) -> Usually<()> {
        if enable {
            self.with_client(|client|match client.register_timebase_callback(false, cb) {
               Ok(_) => Ok(()),
                Err(e) => Err(e)
            })?
        }
        Ok(())
    }
    fn sync_follow (&self, _enable: bool) -> Usually<()> {
        // TODO: sync follow
        Ok(())
    }
}

/// Wraps [JackState] and through it [jack::Client].
#[derive(Clone, Debug, Default)]
pub struct Jack<'j> {
    pub state: Arc<RwLock<JackState<'j>>>
}

impl<'j> Jack<'j> {
    pub fn new (name: &str) -> Usually<Self> {
        Ok(Self {
            state: JackState::new(Client::new(name, ClientOptions::NO_START_SERVER)?.0)
        })
    }
}

/// This is a connection which may be [Inactive], [Activating], or [Active].
/// In the [Active] and [Inactive] states, [JackState::client] returns a
/// [jack::Client], which you can use to talk to the JACK API.
#[derive(Debug, Default)]
pub enum JackState<'j> {
    /// Unused
    #[default] Inert,
    /// Before activation.
    Inactive(Client),
    /// During activation.
    Activating,
    /// After activation. Must not be dropped for JACK thread to persist.
    Active(DynamicAsyncClient<'j>),
}

impl<'j> JackState<'j> {
    fn new (client: Client) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(Self::Inactive(client)))
    }
}
