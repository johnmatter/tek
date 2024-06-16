use crate::prelude::*;

mod transport;
mod chain;
mod sequencer;
mod sampler;
mod mixer;
mod looper;
mod plugin;

pub use self::transport::Transport;
pub use self::chain::Chain;
pub use self::sequencer::Sequencer;
pub use self::sampler::Sampler;
pub use self::mixer::Mixer;
pub use self::looper::Looper;
pub use self::plugin::Plugin;

use crossterm::event;

pub fn run (device: impl Device + Send + Sync + 'static) -> Result<(), Box<dyn Error>> {
    let device = Arc::new(Mutex::new(device));
    let exited = Arc::new(AtomicBool::new(false));
    let input_thread = {
        let poll = std::time::Duration::from_millis(100);
        let exited = exited.clone();
        let device = device.clone();
        spawn(move || loop {
            // Exit if flag is set
            if exited.fetch_and(true, Ordering::Relaxed) {
                break
            }
            // Listen for events and send them to the main thread
            if event::poll(poll).is_ok() {
                let event = event::read().unwrap();
                match event {
                    Event::Key(KeyEvent {
                        code:      KeyCode::Char('c'),
                        modifiers: KeyModifiers::CONTROL,
                        ..
                    }) => {
                        exited.store(true, Ordering::Relaxed);
                    },
                    _ => if device.lock().unwrap().handle(&AppEvent::Input(event)).is_err() {
                        break
                    }
                }
            }
        })
    };
    stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;
    let mut terminal = ratatui::Terminal::new(CrosstermBackend::new(stdout()))?;
    //better_panic::install();
    let better_panic_handler = better_panic::Settings::auto()
        .verbosity(better_panic::Verbosity::Full)
        .create_panic_handler();
    std::panic::set_hook(Box::new(move |info: &std::panic::PanicInfo|{
        stdout()
            .execute(crossterm::terminal::LeaveAlternateScreen)
            .unwrap();
        crossterm::terminal::disable_raw_mode()
            .unwrap();
        better_panic_handler(info);
        //writeln!(std::io::stderr(), "{}", info)
            //.unwrap();
        //writeln!(std::io::stderr(), "{:?}", ::backtrace::Backtrace::new())
            //.unwrap();
    }));
    let sleep = std::time::Duration::from_millis(16);
    loop {
        terminal.draw(|frame|{
            let area = frame.size();
            let buffer = frame.buffer_mut();
            device.lock().unwrap().render(buffer, area).expect("Failed to render content.");
        }).expect("Failed to render frame");
        if exited.fetch_and(true, Ordering::Relaxed) {
            break
        }
        std::thread::sleep(sleep);
    };
    //render_thread.join().expect("Failed to join render thread");
    stdout()
        .queue(crossterm::terminal::LeaveAlternateScreen)?
        .flush()?;
    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}

pub trait Device: Send + Sync {
    fn handle (&mut self, _event: &AppEvent) -> Usually<()> {
        Ok(())
    }
    fn render (&self, _buffer: &mut Buffer, _area: Rect) -> Usually<Rect> {
        Ok(Rect { x: 0, y: 0, width: 0, height: 0 })
    }
    fn process (&mut self, _client: Client, _scope: ProcessScope) {}
}

pub struct DynamicDevice<T> {
    pub state:   Arc<Mutex<T>>,
    pub render:  Mutex<Box<dyn FnMut(&T, &mut Buffer, Rect)->Usually<Rect> + Send>>,
    pub handle:  Arc<Mutex<Box<dyn FnMut(&mut T, &AppEvent)->Usually<()> + Send>>>,
    pub process: Arc<Mutex<Box<dyn FnMut(&mut T, &Client, &ProcessScope)->Control + Send>>>,
}

impl<T: Send + Sync> Device for DynamicDevice<T> {
    fn handle (&mut self, event: &AppEvent) -> Usually<()> {
        self.handle.lock().unwrap()(&mut *self.state.lock().unwrap(), event)
    }
    fn render (&self, buf: &mut Buffer, area: Rect) -> Usually<Rect> {
        self.render.lock().unwrap()(&*self.state.lock().unwrap(), buf, area)
    }
}

impl<T> DynamicDevice<T> {
    fn new <'a, R, H, P> (render: R, handle: H, process: P, state: T) -> Self where
        R: FnMut(&T, &mut Buffer, Rect)->Usually<Rect> + Send + 'static,
        H: FnMut(&mut T, &AppEvent) -> Result<(), Box<dyn Error>> + Send + 'static,
        P: FnMut(&mut T, &Client, &ProcessScope)->Control + Send + 'static,
    {
        Self {
            state:   Arc::new(Mutex::new(state)),
            render:  Mutex::new(Box::new(render)),
            handle:  Arc::new(Mutex::new(Box::new(handle))),
            process: Arc::new(Mutex::new(Box::new(process))),
        }
    }
    fn state (&self) -> std::sync::MutexGuard<'_, T> {
        self.state.lock().unwrap()
    }
}

impl<T: NotificationHandler + 'static> DynamicDevice<T> {
    fn activate (&self, client: Client) -> Usually<()> {
        let notifications = {
            let state  = self.state.clone();
            let handle = self.handle.clone();
            move|event|{
                let mut state = state.lock().unwrap();
                let mut handle = handle.lock().unwrap();
                handle(&mut state, &event).unwrap()
            }
        };
        let notifications = Notifications(Box::new(notifications));
        let handler = ClosureProcessHandler::new(Box::new({
            let state   = self.state.clone();
            let process = self.process.clone();
            move|client: &Client, scope: &ProcessScope|{
                let mut state = state.lock().unwrap();
                let mut process = process.lock().unwrap();
                (process)(&mut state, client, scope)
            }
        }) as BoxedProcessHandler);
        client.activate_async(notifications, handler)?;
        Ok(())
    }
}

impl WidgetRef for &dyn Device {
    fn render_ref (&self, area: Rect, buf: &mut Buffer) {
        Device::render(*self, buf, area).expect("Failed to render device.");
    }
}

impl WidgetRef for dyn Device {
    fn render_ref (&self, area: Rect, buf: &mut Buffer) {
        Device::render(self, buf, area).expect("Failed to render device.");
    }
}

#[derive(Debug)]
pub enum AppEvent {
    /// Terminal input
    Input(::crossterm::event::Event),
    /// Update values but not the whole form.
    Update,
    /// Update the whole form.
    Redraw,
    /// Device gains focus
    Focus,
    /// Device loses focus
    Blur,
    /// JACK notification
    Jack(JackEvent)
}

pub fn activate_jack_client <N: NotificationHandler + Sync + 'static> (
    client:        Client,
    notifications: N,
    handler:       BoxedProcessHandler
) -> Result<Jack<N>, Box<dyn Error>> {
    Ok(client.activate_async(notifications, ClosureProcessHandler::new(handler))?)
}

fn panic_hook (info: &std::panic::PanicInfo) {
    stdout()
        .execute(crossterm::terminal::LeaveAlternateScreen)
        .unwrap();
    crossterm::terminal::disable_raw_mode()
        .unwrap();
    writeln!(std::io::stderr(), "{}", info)
        .unwrap();
    writeln!(std::io::stderr(), "{:?}", ::backtrace::Backtrace::new())
        .unwrap();
}

#[derive(Debug)]
pub enum JackEvent {
    ThreadInit,
    Shutdown,
    Freewheel,
    SampleRate,
    ClientRegistration,
    PortRegistration,
    PortRename,
    PortsConnected,
    GraphReorder,
    XRun,
}

pub struct Notifications<T: Fn(AppEvent) + Send>(T);

impl<T: Fn(AppEvent) + Send> NotificationHandler for Notifications<T> {
    fn thread_init (&self, _: &Client) {
        self.0(AppEvent::Jack(JackEvent::ThreadInit));
    }

    fn shutdown (&mut self, status: ClientStatus, reason: &str) {
        self.0(AppEvent::Jack(JackEvent::Shutdown));
    }

    fn freewheel (&mut self, _: &Client, is_enabled: bool) {
        self.0(AppEvent::Jack(JackEvent::Freewheel));
    }

    fn sample_rate (&mut self, _: &Client, _: Frames) -> Control {
        self.0(AppEvent::Jack(JackEvent::SampleRate));
        Control::Quit
    }

    fn client_registration (&mut self, _: &Client, name: &str, is_reg: bool) {
        self.0(AppEvent::Jack(JackEvent::ClientRegistration));
    }

    fn port_registration (&mut self, _: &Client, port_id: PortId, is_reg: bool) {
        self.0(AppEvent::Jack(JackEvent::PortRegistration));
    }

    fn port_rename (&mut self, _: &Client, id: PortId, old: &str, new: &str) -> Control {
        self.0(AppEvent::Jack(JackEvent::PortRename));
        Control::Continue
    }

    fn ports_connected (&mut self, _: &Client, id_a: PortId, id_b: PortId, are: bool) {
        self.0(AppEvent::Jack(JackEvent::PortsConnected));
    }

    fn graph_reorder (&mut self, _: &Client) -> Control {
        self.0(AppEvent::Jack(JackEvent::GraphReorder));
        Control::Continue
    }

    fn xrun (&mut self, _: &Client) -> Control {
        self.0(AppEvent::Jack(JackEvent::XRun));
        Control::Continue
    }
}

//pub struct Jack {
    //client:     Option<AsyncClient<
        //Notifications,
        //ClosureProcessHandler<Box<dyn FnMut(&Client, &ProcessScope)->Control + Send>>
    //>>,
    //pub transport:  Option<Transport>,
    //audio_ins:  BTreeMap<String, Port<AudioIn>>,
    //audio_outs: BTreeMap<String, Port<AudioOut>>,
    //midi_ins:   BTreeMap<String, Port<MidiIn>>,
    //midi_outs:  BTreeMap<String, Port<MidiOut>>,
//}

//impl Jack {
    //pub fn init_from_cli (options: &Cli)
        //-> Result<Arc<Mutex<Self>>, Box<dyn Error>>
    //{
        //let jack = Self::init(&options.jack_client_name)?;
        //{
            //let jack = jack.clone();
            //let mut jack = jack.lock().unwrap();
            //for port in options.jack_audio_ins.iter() {
                //jack.add_audio_in(port)?;
            //}
            //for port in options.jack_audio_outs.iter() {
                //jack.add_audio_out(port)?;
            //}
            //for port in options.jack_midi_ins.iter() {
                //jack.add_midi_in(port)?;
            //}
            //for port in options.jack_midi_outs.iter() {
                //jack.add_midi_out(port)?;
            //}
        //}
        //Ok(jack.clone())
    //}
    //fn init (name: &str)
        //-> Result<Arc<Mutex<Self>>, Box<dyn Error>>
    //{
        //let jack = Arc::new(Mutex::new(Self {
            //client:     None,
            //transport:  None,
            //audio_ins:  BTreeMap::new(),
            //audio_outs: BTreeMap::new(),
            //midi_ins:   BTreeMap::new(),
            //midi_outs:  BTreeMap::new(),
        //}));
        //let (client, status) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        //println!("Client status: {status:?}");
        //let jack1 = jack.clone();
        //let mut jack1 = jack1.lock().unwrap();
        //let jack2 = jack.clone();
        //jack1.transport = Some(client.transport());
        //jack1.client = Some(client.activate_async(
            //Notifications, ClosureProcessHandler::new(Box::new(
                //move |_client: &Client, _ps: &ProcessScope| -> Control {
                    //let jack = jack2.lock().expect("Failed to lock jack mutex");
                    //jack.read_inputs();
                    //jack.write_outputs();
                    //Control::Continue
                //}
            //) as Box<dyn FnMut(&Client, &ProcessScope)->Control + Send>)
        //)?);
        //Ok(jack)
    //}
    //fn start (&self) {
    //}
    //fn process (&self, _: &Client, ps: &ProcessScope) -> Control {
        //Control::Continue
    //}
    //fn add_audio_in (&mut self, name: &str) -> Result<&mut Self, Box<dyn Error>> {
        //let port = self.client
            //.as_ref()
            //.expect("Not initialized.")
            //.as_client()
            //.register_port(name, AudioIn::default())?;
        //self.audio_ins.insert(name.into(), port);
        //Ok(self)
    //}
    //fn add_audio_out (&mut self, name: &str) -> Result<&mut Self, Box<dyn Error>> {
        //let port = self.client
            //.as_ref()
            //.expect("Not initialized.")
            //.as_client()
            //.register_port(name, AudioOut::default())?;
        //self.audio_outs.insert(name.into(), port);
        //Ok(self)
    //}
    //fn add_midi_in (&mut self, name: &str) -> Result<&mut Self, Box<dyn Error>> {
        //let port = self.client
            //.as_ref()
            //.expect("Not initialized.")
            //.as_client()
            //.register_port(name, MidiIn::default())?;
        //self.midi_ins.insert(name.into(), port);
        //Ok(self)
    //}
    //fn add_midi_out (&mut self, name: &str) -> Result<&mut Self, Box<dyn Error>> {
        //let port = self.client
            //.as_ref()
            //.expect("Not initialized.")
            //.as_client()
            //.register_port(name, MidiOut::default())?;
        //self.midi_outs.insert(name.into(), port);
        //Ok(self)
    //}
    //fn read_inputs (&self) {
        //// read input buffers
        ////println!("read");
    //}
    //fn write_outputs (&self) {
        //// clear output buffers
        //// write output buffers
        ////println!("write");
    //}
//}
