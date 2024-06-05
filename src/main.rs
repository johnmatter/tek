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
use crate::render::ActionBar;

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
            transport::Transport::new(engine.jack_client.as_client())?,
        ),
        cli::Command::Mixer => engine.run(
            mixer::Mixer::new()?,
        ),
        cli::Command::Looper => engine.run(
            looper::Looper::new()?,
        ),
        cli::Command::Sampler => engine.run(
            sampler::Sampler::new()?,
        ),
        cli::Command::Sequencer => engine.run(
            sequencer::Sequencer::new()?,
        ),
    }
}

fn run_all () -> Result<(), Box<dyn Error>> {
    let mut engine = crate::engine::Engine::new(None)?;
    engine.run(App {
        exited:    false,
        mode:      Mode::Sequencer,
        transport: transport::Transport::new(engine.jack_client.as_client())?,
        sequencer: sequencer::Sequencer::new()?,
        mixer:     mixer::Mixer::new()?,
        looper:    looper::Looper::new()?,
        sampler:   sampler::Sampler::new()?,
        actions:   vec![],
    })
}

struct App {
    exited:    bool,
    mode:      Mode,
    transport: crate::transport::Transport,
    mixer:     crate::mixer::Mixer,
    looper:    crate::looper::Looper,
    sampler:   crate::sampler::Sampler,
    sequencer: crate::sequencer::Sequencer,
    actions:   Vec<(&'static str, &'static str)>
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

impl WidgetRef for App {
    fn render_ref (&self, area: Rect, buffer: &mut Buffer) {
        use ratatui::{widgets::*, style::Stylize};
        let column_constraints = vec![
            Constraint::Percentage(28),
            Constraint::Percentage(72),
        ];
        let row_constraints = vec![
            Constraint::Length(4),
            Constraint::Length(14),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
        ];
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(column_constraints)
            .split(area);
        let side = Layout::default()
            .direction(Direction::Vertical)
            .constraints(row_constraints.clone())
            .split(cols[0]);
        let main = Layout::default()
            .direction(Direction::Vertical)
            .constraints(row_constraints)
            .split(cols[1]);

        Line::from(" Transport").render(side[0], buffer);
        self.transport.render(main[0].inner(&Margin {
            vertical:   0,
            horizontal: 1,
        }), buffer);
        buffer.set_string(
            area.x, main[1].y-1, "─".repeat(area.width as usize), Style::default().black().dim()
        );
        Line::from(" Piano roll").render(side[1], buffer);
        self.sequencer.render(main[1].inner(&Margin {
            vertical:   0,
            horizontal: 1,
        }), buffer);
        buffer.set_string(
            area.x, main[2].y+1, "─".repeat(area.width as usize), Style::default().black().dim()
        );

        //Block::default()
            //.title("Sampler")
            //.borders(Borders::ALL)
            //.render(rows[2], buffer);

        //Block::default()
            //.title("Mixer")
            //.borders(Borders::ALL)
            //.render(rows[3], buffer);

        //Block::default()
            //.title("Looper")
            //.borders(Borders::ALL)
            //.render(rows[4], buffer);


        //let mut offset = (0, 0);
        //let (w, h) = render::render_toolbar_vertical(stdout, (offset.0, offset.1 + 1), &actions)?;
        //offset.0 = offset.0 + 20;

        //transport::render(&mut state.transport, stdout, (offset.0 + 1, 1))?;
        //render::render_box(stdout, Some("Transport"), offset.0, 0,  70, 4,
            //state.mode == Mode::Transport)?;

        //sequencer::render(&mut state.sequencer, stdout, (offset.0 + 1, 3))?;
        //render::render_box(stdout, Some("Sequencer"), offset.0, 5,  70, 6,
            //state.mode == Mode::Sequencer)?;

        //sampler::render(&mut state.sampler, stdout, (offset.0 + 1, 10))?;
        //render::render_box(stdout, Some("Sampler"),   offset.0, 12, 70, 4,
            //state.mode == Mode::Sampler)?;

        //mixer::render(&mut state.mixer, stdout, (offset.0 + 1, 18))?;
        //render::render_box(stdout, Some("Mixer"),     offset.0, 17, 70, 9,
            //state.mode == Mode::Mixer)?;

        //looper::render(&mut state.looper, stdout, (offset.0 + 1, 28))?;
        //render::render_box(stdout, Some("Looper"),    offset.0, 27, 70, 6,
            //state.mode == Mode::Looper)?;

        //Ok(())
    }
}

impl HandleInput for App {
    fn handle (&mut self, event: &Event) -> Result<(), Box<dyn Error>> {
        //println!("{event:?}");
        if let Event::Input(crossterm::event::Event::Key(key)) = event {
            match key.code {
                KeyCode::Char('c') => {
                    if key.modifiers == KeyModifiers::CONTROL {
                        self.exit();
                    }
                },
                KeyCode::Char(' ') => {
                    if key.modifiers == KeyModifiers::SHIFT {
                        self.transport.play_from_start_or_stop_and_rewind();
                    } else {
                        self.transport.play_or_pause().unwrap();
                    }
                },
                KeyCode::Tab => {
                    match self.mode {
                        Mode::Transport => self.mode = Mode::Sequencer,
                        Mode::Sequencer => self.mode = Mode::Sampler,
                        Mode::Sampler   => self.mode = Mode::Mixer,
                        Mode::Mixer     => self.mode = Mode::Looper,
                        Mode::Looper    => self.mode = Mode::Transport,
                        _ => {}
                    };
                    self.actions.clear();
                    self.actions.extend_from_slice(&transport::ACTIONS);
                    match self.mode {
                        Mode::Transport => {},
                        Mode::Mixer     => self.actions.extend_from_slice(&mixer::ACTIONS),
                        Mode::Looper    => self.actions.extend_from_slice(&looper::ACTIONS),
                        Mode::Sampler   => self.actions.extend_from_slice(&sampler::ACTIONS),
                        Mode::Sequencer => self.actions.extend_from_slice(&sequencer::ACTIONS),
                    }
                },
                KeyCode::BackTab => {
                    match self.mode {
                        Mode::Transport => self.mode = Mode::Looper,
                        Mode::Sequencer => self.mode = Mode::Transport,
                        Mode::Sampler   => self.mode = Mode::Sequencer,
                        Mode::Mixer     => self.mode = Mode::Sampler,
                        Mode::Looper    => self.mode = Mode::Mixer,
                        _ => {}
                    };
                    self.actions.clear();
                    self.actions.extend_from_slice(&transport::ACTIONS);
                    match self.mode {
                        Mode::Transport => {},
                        Mode::Mixer     => self.actions.extend_from_slice(&mixer::ACTIONS),
                        Mode::Looper    => self.actions.extend_from_slice(&looper::ACTIONS),
                        Mode::Sampler   => self.actions.extend_from_slice(&sampler::ACTIONS),
                        Mode::Sequencer => self.actions.extend_from_slice(&sequencer::ACTIONS),
                    }
                },
                _ => match self.mode {
                    Mode::Transport => self.transport
                        .handle(&event)?,
                    Mode::Mixer => self.mixer
                        .handle(&event)?,
                    Mode::Looper => self.looper
                        .handle(&event)?,
                    Mode::Sampler => self.sampler
                        .handle(&event)?,
                    Mode::Sequencer => self.sequencer
                        .handle(&event)?,
                }
            }
        }
        Ok(())
    }
}
