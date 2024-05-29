pub use std::error::Error;
pub use std::io::{stdout, Stdout, Write};
pub use std::thread::spawn;
pub use std::time::Duration;
pub use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering}, 
    mpsc::{channel, Sender, Receiver}
};
pub use crossterm::{
    QueueableCommand, 
    event::{Event, KeyCode, KeyModifiers},
    cursor::{self, MoveTo, Show, Hide},
    terminal::{self, Clear, ClearType},
    style::*,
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
    NotificationHandler,
    Port,
    PortId,
    ProcessScope,
};
pub type Jack<N> = AsyncClient<
    N,
    ClosureProcessHandler<Box<dyn FnMut(&Client, &ProcessScope)-> Control + Send>>
>;
pub trait Exitable {
    fn exit (&mut self);
    fn exited (&self) -> bool;
}
