include!("../lib.rs");

pub fn main () -> Usually<()> {
    ArrangerCli::parse().run()
}

/// Parses CLI arguments to the `tek_arranger` invocation.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct ArrangerCli {
    /// Name of JACK client
    #[arg(short, long)]
    name:      Option<String>,
    /// Whether to include a transport toolbar (default: true)
    #[arg(short, long, default_value_t = true)]
    transport: bool,
    /// Number of tracks
    #[arg(short = 'x', long, default_value_t = 4)]
    tracks:    usize,
    /// Number of scenes
    #[arg(short, long, default_value_t = 8)]
    scenes:    usize,
}

impl ArrangerCli {
    /// Run the arranger TUI from CLI arguments.
    fn run (&self) -> Usually<()> {
        let mut client_name = String::from("tek_arranger");
        if let Some(name) = self.name.as_ref() {
            client_name = name.clone();
        }
        Tui::run(JackClient::new(client_name.as_str())?.activate_with(|jack|{
            let mut app = ArrangerTui::try_from(jack)?;
            app.color = ItemPalette::random();
            add_tracks(&mut app, self.tracks)?;
            add_scenes(&mut app, self.scenes)?;
            Ok(app)
        })?)?;
        Ok(())
    }
}

fn add_tracks (app: &mut ArrangerTui, n: usize) -> Usually<()> {
    let track_color_1 = ItemColor::random();
    let track_color_2 = ItemColor::random();
    for i in 0..n {
        let track = app.track_add(None, Some(
            track_color_1.mix(track_color_2, i as f32 / n as f32).into()
        ))?;
        track.width = 8;
    }
    Ok(())
}

fn add_scenes (app: &mut ArrangerTui, n: usize) -> Usually<()> {
    let scene_color_1 = ItemColor::random();
    let scene_color_2 = ItemColor::random();
    for i in 0..n {
        let _scene = app.scene_add(None, Some(
            scene_color_1.mix(scene_color_2, i as f32 / n as f32).into()
        ))?;
    }
    Ok(())
}

#[test] fn verify_arranger_cli () {
    use clap::CommandFactory;
    ArrangerCli::command().debug_assert();
}
