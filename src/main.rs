extern crate clap;
extern crate jack;
extern crate crossterm;

use clap::{Parser};
use std::error::Error;

pub mod cli;
pub mod device;
pub mod prelude;
pub mod draw;
pub mod config;
pub mod layout;
pub mod time;

use crate::prelude::*;

fn main () -> Result<(), Box<dyn Error>> {
    let _cli = cli::Cli::parse();
    let xdg = microxdg::XdgApp::new("dawdle")?;
    crate::config::create_dirs(&xdg)?;
    let transport = crate::device::Transport::new("Transport")?;
    let timebase  = transport.state.lock().unwrap().timebase();
    run(Launcher::new("Launcher#0", &timebase)?)
}
