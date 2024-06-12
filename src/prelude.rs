pub use std::error::Error;
pub use std::io::{
    stdout,
    Stdout,
    Write
};
pub use std::thread::{
    spawn,
    JoinHandle
};
pub use std::time::Duration;
pub use std::sync::{
    Arc,
    Mutex,
    atomic::{AtomicBool, Ordering}, 
    mpsc::{self, channel, Sender, Receiver}
};
pub use crossterm::{
    ExecutableCommand, QueueableCommand,
    event::{Event, KeyEvent, KeyCode, KeyModifiers},
    terminal::{
        self,
        Clear, ClearType,
        EnterAlternateScreen, LeaveAlternateScreen,
        enable_raw_mode, disable_raw_mode
    },
};
pub use ratatui::{
    prelude::*,
    widgets::WidgetRef,
    //style::Stylize,
};
pub use jack::{
    AsyncClient,
    AudioIn,
    AudioOut,
    Client,
    ClientOptions,
    ClientStatus,
    ClosureProcessHandler,
    Control,
    Frames,
    MidiIn,
    MidiOut,
    NotificationHandler,
    Port,
    PortId,
    ProcessHandler,
    ProcessScope,
    Transport,
    TransportState,
    TransportStatePosition
};
pub type BoxedProcessHandler = Box<dyn FnMut(&Client, &ProcessScope)-> Control + Send>;
pub type Jack<N> = AsyncClient<N, ClosureProcessHandler<BoxedProcessHandler>>;
pub use crate::render::{
    draw_box,
    draw_leaf,
    draw_focus_corners
};
pub use crate::device::{
    Device,
    DynamicDevice,
    EngineEvent
};
pub type Usually<T> = Result<T, Box<dyn Error>>;
