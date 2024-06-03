extern crate clap;
extern crate jack;
extern crate crossterm;

use clap::{Parser, Subcommand};
use std::error::Error;

pub mod cli;
pub mod prelude;
pub mod engine;
pub mod transport;
pub mod mixer;
pub mod looper;
pub mod sampler;
pub mod sequencer;
pub mod render;

use crate::prelude::*;

fn main () -> Result<(), Box<dyn Error>> {
    let cli = cli::Cli::parse();
    if let Some(command) = cli.command {
        run_one(&command)
    } else {
        run_all()
    }
}

fn run_one (command: &cli::Command) -> Result<(), Box<dyn Error>> {
    let mut engine = crate::engine::Engine::new(None)?;

    match command {

        cli::Command::Transport => engine.run(
            &mut transport::Transport::new(engine.jack_client.as_client())?,
            |state, stdout, mut offset| {
                let (w, h) = render::render_toolbar_vertical(stdout, offset, &transport::ACTIONS)?;
                offset.0 = offset.0 + w + 2;
                transport::render(state, stdout, offset)
            },
            |_, _|Ok(())
        ),

        cli::Command::Mixer => engine.run(
            &mut mixer::Mixer::new()?,
            |state, stdout, mut offset| {
                let (w, h) = render::render_toolbar_vertical(stdout, offset, &mixer::ACTIONS)?;
                offset.0 = offset.0 + w + 2;
                mixer::render(state, stdout, offset)
            },
            |_, _|Ok(())
        ),

        cli::Command::Looper => engine.run(
            &mut looper::Looper::new()?,
            |state, stdout, mut offset| {
                let (w, h) = render::render_toolbar_vertical(stdout, offset, &looper::ACTIONS)?;
                offset.0 = offset.0 + w + 2;
                looper::render(state, stdout, offset)
            },
            |_, _|Ok(())
        ),

        cli::Command::Sampler => engine.run(
            &mut sampler::Sampler::new()?,
            |state, stdout, mut offset| {
                let (w, h) = render::render_toolbar_vertical(stdout, offset, &sampler::ACTIONS)?;
                offset.0 = offset.0 + w + 2;
                sampler::render(state, stdout, offset)
            },
            |_, _|Ok(())
        ),

        cli::Command::Sequencer => engine.run(
            &mut sequencer::Sequencer::new(engine.jack_client.as_client())?,
            |state, stdout, mut offset| {
                let (w, h) = render::render_toolbar_vertical(stdout, offset, &sequencer::ACTIONS)?;
                offset.0 = offset.0 + w + 2;
                sequencer::render(state, stdout, offset)
            },
            |_, _|Ok(())
        ),

    }
}

fn run_all () -> Result<(), Box<dyn Error>> {

    let mut engine = crate::engine::Engine::new(None)?;

    struct App {
        exited:    bool,
        mode:      Mode,
        transport: crate::transport::Transport,
        mixer:     crate::mixer::Mixer,
        looper:    crate::looper::Looper,
        sampler:   crate::sampler::Sampler,
        sequencer: crate::sequencer::Sequencer,
    }

    #[derive(PartialEq)]
    enum Mode {
        Transport,
        Mixer,
        Looper,
        Sampler,
        Sequencer
    }

    impl Exitable for App {
        fn exit (&mut self) {
            self.exited = true
        }
        fn exited (&self) -> bool {
            self.exited
        }
    }

    let mut actions = vec![];

    let mut state = App {
        exited:    false,
        mode:      Mode::Sequencer,
        transport: transport::Transport::new(engine.jack_client.as_client())?,
        sequencer: sequencer::Sequencer::new(engine.jack_client.as_client())?,
        mixer:     mixer::Mixer::new()?,
        looper:    looper::Looper::new()?,
        sampler:   sampler::Sampler::new()?,
    };

    let render = |state: &mut App, stdout: &mut Stdout, mut offset: (u16, u16)| {
        actions.clear();
        actions.extend_from_slice(&transport::ACTIONS);
        match state.mode {
            Mode::Transport => {},
            Mode::Mixer     => actions.extend_from_slice(&mixer::ACTIONS),
            Mode::Looper    => actions.extend_from_slice(&looper::ACTIONS),
            Mode::Sampler   => actions.extend_from_slice(&sampler::ACTIONS),
            Mode::Sequencer => actions.extend_from_slice(&sequencer::ACTIONS),
        }

        let (w, h) = render::render_toolbar_vertical(stdout, (offset.0, offset.1 + 1), &actions)?;
        offset.0 = offset.0 + 20;

        transport::render(&mut state.transport, stdout, (offset.0 + 1, 1))?;
        render::render_box(stdout, Some("Transport"), offset.0, 0,  70, 4,
            state.mode == Mode::Transport)?;

        sequencer::render(&mut state.sequencer, stdout, (offset.0 + 1, 3))?;
        render::render_box(stdout, Some("Sequencer"), offset.0, 5,  70, 6,
            state.mode == Mode::Sequencer)?;

        sampler::render(&mut state.sampler, stdout, (offset.0 + 1, 10))?;
        render::render_box(stdout, Some("Sampler"),   offset.0, 12, 70, 4,
            state.mode == Mode::Sampler)?;

        mixer::render(&mut state.mixer, stdout, (offset.0 + 1, 18))?;
        render::render_box(stdout, Some("Mixer"),     offset.0, 17, 70, 9,
            state.mode == Mode::Mixer)?;

        looper::render(&mut state.looper, stdout, (offset.0 + 1, 28))?;
        render::render_box(stdout, Some("Looper"),    offset.0, 27, 70, 6,
            state.mode == Mode::Looper)?;

        Ok(())
    };

    let handle = |state: &mut App, event: &Event| {
        //println!("{event:?}");
        if let Event::Input(crossterm::event::Event::Key(key)) = event {
            match key.code {
                KeyCode::Char('c') => {
                    if key.modifiers == KeyModifiers::CONTROL {
                        state.exit();
                    }
                },
                KeyCode::Char(' ') => {
                    if key.modifiers == KeyModifiers::SHIFT {
                        state.transport.play_from_start_or_stop_and_rewind();
                    } else {
                        state.transport.play_or_pause();
                    }
                },
                KeyCode::Tab => match state.mode {
                    Mode::Transport => state.mode = Mode::Sequencer,
                    Mode::Sequencer => state.mode = Mode::Sampler,
                    Mode::Sampler   => state.mode = Mode::Mixer,
                    Mode::Mixer     => state.mode = Mode::Looper,
                    Mode::Looper    => state.mode = Mode::Transport,
                    _ => {}
                },
                KeyCode::BackTab => match state.mode {
                    Mode::Transport => state.mode = Mode::Looper,
                    Mode::Sequencer => state.mode = Mode::Transport,
                    Mode::Sampler   => state.mode = Mode::Sequencer,
                    Mode::Mixer     => state.mode = Mode::Sampler,
                    Mode::Looper    => state.mode = Mode::Mixer,
                    _ => {}
                },
                _ => match state.mode {
                    Mode::Transport => transport::handle(
                        &mut state.transport, &event
                    )?,
                    Mode::Mixer => mixer::handle(
                        &mut state.mixer, &event
                    )?,
                    Mode::Looper => looper::handle(
                        &mut state.looper, &event
                    )?,
                    Mode::Sampler => sampler::handle(
                        &mut state.sampler, &event
                    )?,
                    Mode::Sequencer => sequencer::handle(
                        &mut state.sequencer, &event
                    )?,
                }
            }
        }
        Ok(())
    };

    engine.run(&mut state, render, handle)

}
