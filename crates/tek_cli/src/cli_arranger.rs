include!("lib.rs");
use tek_core::clap::{self, Parser};
pub fn main () -> Usually<()> { ArrangerCli::parse().run() }

/// Parses CLI arguments to the `tek_arranger` invocation.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct ArrangerCli {
    /// Name of JACK client
    #[arg(short, long)]                            name:      Option<String>,
    /// Whether to include a transport toolbar (default: true)
    #[arg(short, long, default_value_t = true)]    transport: bool,
    /// Number of tracks
    #[arg(short = 'x', long, default_value_t = 8)] tracks:    usize,
    /// Number of scenes
    #[arg(short, long, default_value_t = 8)]       scenes:    usize,
}

impl ArrangerCli {
    /// Run the arranger TUI from CLI arguments.
    fn run (&self) -> Usually<()> {
        Tui::run(JackClient::new("tek_arranger")?.activate_with(|jack|{
            let transport       = TransportToolbar::new(jack, None);
            let phrases         = Arc::new(RwLock::new(PhrasePool::new()));
            let mut arrangement = Arrangement::new(&jack, &transport.clock, "", &phrases);
            let transport       = Arc::new(RwLock::new(transport));
            if let Some(name) = self.name.as_ref() {
                *arrangement.name.write().unwrap() = name.clone();
            }
            let track_color_1 = ItemColor::random();
            let track_color_2 = ItemColor::random();
            for i in 0..self.tracks {
                let _track = arrangement.track_add(
                    None,
                    Some(track_color_1.mix(track_color_2, i as f32 / self.tracks as f32))
                )?;
            }
            let scene_color_1 = ItemColor::random();
            let scene_color_2 = ItemColor::random();
            for i in 0..self.scenes {
                let _scene = arrangement.scene_add(
                    None,
                    Some(scene_color_1.mix(scene_color_2, i as f32 / self.scenes as f32))
                )?;
            }
            Ok(ArrangerView::new(
                jack,
                self.transport.then_some(transport),
                arrangement,
                phrases,
            ))
        })?)?;
        Ok(())
    }
}

impl Audio for ArrangerView {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        if let Some(ref transport) = self.transport {
            transport.write().unwrap().process(client, scope);
        }
        let Arrangement { scenes, ref mut tracks, selected, .. } = &mut self.arrangement;
        for track in tracks.iter_mut() {
            track.player.process(client, scope);
        }
        if let ArrangementFocus::Clip(t, s) = selected {
            if let Some(Some(Some(phrase))) = scenes.get(*s).map(|scene|scene.clips.get(*t)) {
                if let Some(track) = tracks.get(*t) {
                    if let Some((ref started_at, Some(ref playing))) = track.player.phrase {
                        let phrase = phrase.read().unwrap();
                        if *playing.read().unwrap() == *phrase {
                            let pulse = self.clock.current.pulse.get();
                            let start = started_at.pulse.get();
                            let now   = (pulse - start) % phrase.length as f64;
                            self.editor.now.set(now);
                            return Control::Continue
                        }
                    }
                }
            }
        }
        self.editor.now.set(0.);
        Control::Continue
    }
}
