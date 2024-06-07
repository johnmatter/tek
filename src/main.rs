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
pub mod config;

use crate::prelude::*;
use crate::render::ActionBar;

fn main () -> Result<(), Box<dyn Error>> {
    let cli = cli::Cli::parse();
    let xdg = microxdg::XdgApp::new("dawdle")?;
    crate::config::create_dirs(&xdg)?;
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
            sequencer::Sequencer::new(Some("sequencer"))?,
        ),
    }
}

fn run_all () -> Result<(), Box<dyn Error>> {
    let mut engine = crate::engine::Engine::new(None)?;
    engine.run(App {
        exited:    false,
        mode:      Mode::Sequencer,
        transport: transport::Transport::new(engine.jack_client.as_client())?,
        sequencers: vec![
            sequencer::Sequencer::new(Some("Melody#000"))?,
            sequencer::Sequencer::new(Some("Rhythm#000"))?,
        ],
        mixer:     mixer::Mixer::new()?,
        looper:    looper::Looper::new()?,
        sampler:   sampler::Sampler::new()?,
        actions:   vec![],
    })
}

struct App {
    exited:     bool,
    mode:       Mode,
    transport:  crate::transport::Transport,
    mixer:      crate::mixer::Mixer,
    looper:     crate::looper::Looper,
    sampler:    crate::sampler::Sampler,
    sequencers: Vec<crate::sequencer::Sequencer>,
    actions:    Vec<(&'static str, &'static str)>,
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
        let areas = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Max(18),
                Constraint::Max(18),
            ].clone())
            .split(area);
        self.transport.render(area, buffer);
        self.sequencers[0].render(areas[1], buffer);
        self.sequencers[1].render(areas[2], buffer);

        //buffer.set_string(
            //area.x, area.y + 5,
            //format!(" [ ] Melody#000 │1.1    │1.2    │1.3    │1.4    │  →  None "),
            //Style::default()
        //);
        //buffer.set_string(
            //area.x, area.y + 6,
            //format!("     Variation: │A  │B  │C  │D  │E  │F  │G  │H  │"),
            //Style::default()
        //);
        //buffer.set_string(
            //area.x, area.y + 7,
            //format!("     [x] Chain  𝄆 A A B A 𝄇"),
            //Style::default()
        //);

        //buffer.set_string(
            //area.x, area.y,
            //format!("│"),
            //Style::default().black()
        //);
        //buffer.set_string(
            //area.x + area.width - 1, area.y,
            //format!("│"),
            //Style::default().black()
        //);
        //buffer.set_string(
            //area.x, area.y + 1,
            //format!("╰{}╯", "─".repeat((area.width - 2) as usize)),
            //Style::default().black()
        //);

        ////Paragraph::new("|Project: The Witty Gerbils - Sha Na Na\n|Rewind  |Play  |BPM▐▔▔▔▔▔▔▔▔▔▔▔▔▔▔▌\n▐ ⯈ Play/Pause ▌\n▐▁▁▁▁▁▁▁▁▁▁▁▁▁▁▌")
        //Paragraph::new("|Project: The Witty Gerbils - Sha Na Na\n|Rewind  |Play  |Beat 1.1.0  |BPM 113.000  |Time: 123.456  |Rate: 44100Hz  |Frame: 2000000000")
            //.render(transport_area, buffer);

        //self.transport.render(main[0].inner(&Margin {
            //vertical:   0,
            //horizontal: 1,
        //}), buffer);
        //buffer.set_string(
            //area.x, main[1].y-1,
            //format!("╭{}╮", "─".repeat((area.width - 2) as usize)),
            //Style::default().black()
        //);
        //Paragraph::new("│|Melody #000\n│\n│|Port:\n│|Channel:\n│\n│\n│\n│\n│\n│\n│\n│\n│\n│|Variation:")
            //.render(side[1], buffer);
        //self.sequencer.render(main[1].inner(&Margin {
            //vertical:   0,
            //horizontal: 1,
        //}), buffer);
        //buffer.set_string(
            //area.x, main[2].y+1,
            //format!("╰{}╯", "─".repeat((area.width - 2) as usize)),
            //Style::default().black()
        //);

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
                    Mode::Sequencer => self.sequencers[0]
                        .handle(&event)?,
                }
            }
        }
        Ok(())
    }
}
