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
pub mod port;

use crate::device::*;
use crate::layout::*;

fn main () -> Result<(), Box<dyn Error>> {
    let _cli = cli::Cli::parse();
    let xdg = microxdg::XdgApp::new("dawdle")?;
    crate::config::create_dirs(&xdg)?;
    let transport = Transport::new("Transport")?;
    let timebase  = transport.state.lock().unwrap().timebase();
    crate::device::run(Chain::new("Chain#0000", vec![
        Box::new(Sequencer::new("Phrase#000", &timebase)?),
        Box::new(Plugin::new("Plugin#000")?),
    ])?)
}
