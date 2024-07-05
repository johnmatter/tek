use crate::core::*;

submod!( device event factory ports process );

pub type DynamicAsyncClient =
    AsyncClient<DynamicNotifications, DynamicProcessHandler>;

pub type DynamicNotifications =
    Notifications<Box<dyn Fn(AppEvent) + Send + Sync>>;

pub type DynamicProcessHandler =
    ClosureProcessHandler<BoxedProcessHandler>;

pub type BoxedProcessHandler =
    Box<dyn FnMut(&Client, &ProcessScope)-> Control + Send>;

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
