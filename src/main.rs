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
    let xdg = microxdg::XdgApp::new("tek")?;
    crate::config::create_dirs(&xdg)?;
    //run(Sampler::new("Sampler#000")?)
    run(Launcher::new_with_controller(
        "Launcher#0",
        ".*nanoKEY.*",
        &[
            "Komplete.*:playback_FL",
            "Komplete.*:playback_FR",
        ]
    )?)
}
