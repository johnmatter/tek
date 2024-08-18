use tek_core::clap::{self, Parser};
use crate::*;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct ArrangerCli {
    /// Name of JACK client
    #[arg(short, long)] name: Option<String>,
    /// Pulses per quarter note (arruencer resolution; default: 96)
    #[arg(short, long)] ppq: Option<usize>,
    /// Whether to include a transport toolbar (default: true)
    #[arg(short, long)] transport: Option<bool>,
    /// Number of tracks
    #[arg(short = 'x', long, default_value_t = 1)] tracks: usize,
    /// Number of scenes
    #[arg(short, long, default_value_t = 1)] scenes: usize,
}

impl Arranger {
    pub fn from_args () -> Usually<Self> {
        let args = ArrangerCli::parse();
        let mut arr = Self::new("");
        if let Some(name) = args.name {
            arr.name = name.clone();
        }
        if args.transport == Some(true) {
            arr.transport = Some(Arc::new(RwLock::new(TransportToolbar::new(None))));
        }
        for _ in 0..args.tracks {
            arr.track_add(None)?;
        }
        for _ in 0..args.scenes {
            arr.scene_add(None)?;
        }
        Ok(arr)
    }
}
