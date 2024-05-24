extern crate clap;
extern crate jack;
extern crate crossterm;

use clap::{Parser, Subcommand};
use std::error::Error;

//pub mod sequence;
pub mod prelude;
pub mod engine;
pub mod transport;
pub mod mixer;
pub mod looper;
pub mod sampler;

fn main () -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match cli.command {
        Command::Transport =>
            crate::transport::Transport::run_tui(),
        Command::Mixer =>
            crate::mixer::Mixer::run_tui(),
        Command::Looper =>
            crate::looper::Looper::run_tui(),
        Command::Sampler =>
            crate::sampler::Sampler::run_tui(),
    }
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Command
}

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// Control the master transport
    Transport,
    /// Control the mixer
    Mixer,
    /// Control the looper
    Looper,
    /// Control the sampler
    Sampler,
}
