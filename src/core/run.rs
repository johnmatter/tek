use crate::core::*;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen,
    enable_raw_mode, disable_raw_mode
};

pub trait Run: Render + Handle + Send + Sized + 'static {
    fn run (self, callback: Option<impl FnOnce(Arc<Mutex<Self>>)->Usually<()>>) -> Usually<()> {
        let device = Arc::new(Mutex::new(self));
        let exited = Arc::new(AtomicBool::new(false));
        let _input_thread = input_thread(&exited, &device);
        terminal_setup()?;
        panic_hook_setup();
        let main_thread = main_thread(&exited, &device)?;
        if let Some(callback) = callback {
            callback(device);
        }
        main_thread.join();
        terminal_teardown()?;
        Ok(())
    }
}

impl<T: Render + Handle + Send + Sized + 'static> Run for T {}

/// Spawn thread that listens for user input
pub fn input_thread (
    exited: &Arc<AtomicBool>,
    device: &Arc<Mutex<impl Handle + Send + 'static>>
) -> JoinHandle<()> {
    let poll = std::time::Duration::from_millis(100);
    let exited = exited.clone();
    let device = device.clone();
    spawn(move || loop {
        // Exit if flag is set
        if exited.fetch_and(true, Ordering::Relaxed) {
            break
        }
        // Listen for events and send them to the main thread
        if ::crossterm::event::poll(poll).is_ok() {
            let event = ::crossterm::event::read().unwrap();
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
}

/// Set up terminal
pub fn terminal_setup () -> Usually<()> {
    stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;
    Ok(())
}
/// Set up panic hook
pub fn panic_hook_setup () {
    let better_panic_handler = better_panic::Settings::auto()
        .verbosity(better_panic::Verbosity::Full)
        .create_panic_handler();
    std::panic::set_hook(Box::new(move |info: &std::panic::PanicInfo|{
        stdout().execute(LeaveAlternateScreen).unwrap();
        crossterm::terminal::disable_raw_mode().unwrap();
        better_panic_handler(info);
    }));
}
/// Main thread render loop
pub fn main_thread (
    exited: &Arc<AtomicBool>,
    device: &Arc<Mutex<impl Render + Send + 'static>>
) -> Usually<JoinHandle<()>> {
    let exited = exited.clone();
    let device = device.clone();
    let mut terminal = ratatui::Terminal::new(CrosstermBackend::new(stdout()))?;
    let sleep = std::time::Duration::from_millis(16);
    Ok(spawn(move || loop {

        terminal.draw(|frame|{
            let area   = frame.size();
            let buffer = frame.buffer_mut();
            device.lock().unwrap().render(buffer, area).expect("Failed to render content.");
        }).expect("Failed to render frame");

        if exited.fetch_and(true, Ordering::Relaxed) {
            break
        }

        std::thread::sleep(sleep);

    }))
}
/// Cleanup
pub fn terminal_teardown () -> Usually<()> {
    stdout().execute(LeaveAlternateScreen)?;
    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}
