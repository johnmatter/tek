use std::error::Error;
use std::io::{stdout, Write};
use std::thread::spawn;
use std::time::Duration;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering}, 
    mpsc::{channel, Sender, Receiver}
};

pub struct Tui {
    /// Exit flag. Setting this to true terminates the main loop.
    exited:     Arc<AtomicBool>,
    /// Receives input events from input thread.
    input:      Receiver<crossterm::event::Event>,
    /// Currently handled input event
    pub event:  Option<crossterm::event::Event>,
    /// Output. Terminal commands are written to this.
    pub output: Box<dyn Write>,
    /// Currently available screen area.
    pub area:   [u16; 4]
}

impl Tui {
    pub fn new () -> Result<Self, Box<dyn Error>> {
        let output = stdout();
        crossterm::terminal::enable_raw_mode()?;
        let (tx, input) = channel::<crossterm::event::Event>();
        let exited = Arc::new(AtomicBool::new(false));
        // Spawn the input thread
        let exit_input_thread = exited.clone();
        spawn(move || {
            loop {
                // Exit if flag is set
                if exit_input_thread.fetch_and(true, Ordering::Relaxed) {
                    break
                }
                // Listen for events and send them to the main thread
                if crossterm::event::poll(Duration::from_millis(100)).is_ok() {
                    if tx.send(crossterm::event::read().unwrap()).is_err() {
                        break
                    }
                }
            }
        });
        Ok(Self {
            exited,
            input,
            event: None,
            output: Box::new(output),
            area: [0, 0, 0, 0]
        })
    }
}
