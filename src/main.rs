extern crate clap;
extern crate jack;
extern crate crossterm;

use clap::{Parser};
use std::error::Error;

pub mod cli;
pub mod device;
pub mod prelude;
pub mod render;
pub mod config;
pub mod layout;

use crate::device::{Chain, Sequencer, Sampler, Plugin, Mixer, Transport};
use crate::layout::{Rows, Columns};

fn main () -> Result<(), Box<dyn Error>> {
    let cli = cli::Cli::parse();
    let xdg = microxdg::XdgApp::new("dawdle")?;
    crate::config::create_dirs(&xdg)?;
    crate::device::run(Rows(vec![
        Box::new(Columns(vec![
            Box::new(Chain::new("Chain#00", vec![
                Box::new(Sequencer::new("Rhythm#000")?),
                Box::new(Sampler::new("Sampler#00")?),
            ])?),
            Box::new(Chain::new("Chain#01", vec![
                Box::new(Sequencer::new("Melody#000")?),
                Box::new(Plugin::new("Plugin#000")?),
            ])?),
        ])),
        Box::new(Mixer::new("Mixer#000")?),
        Box::new(Transport::new()?),
    ]))
    //crate::device::run(Rows(vec![
        ////Box::new(Columns(vec![
            ////Box::new(Chain::new("Chain#00", vec![
                ////Box::new(Sequencer::new("Rhythm#000")?),
                ////Box::new(Sampler::new("Sampler#00")?),
            ////])?),
            ////Box::new(Chain::new("Chain#01", vec![
                ////Box::new(Sequencer::new("Melody#000")?),
                ////Box::new(Plugin::new("Plugin#000")?),
            ////])?),
            ////Box::new(Chain::new("Chain#02", vec![])?),
            ////Box::new(Chain::new("Chain#03", vec![])?),
        ////])),
        ////Box::new(Mixer::new("Mixer#00")?),
        //Box::new(Transport::new()?),
    //]))
}
