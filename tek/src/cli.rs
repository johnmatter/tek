use crate::*;
use clap::{self, Parser, Subcommand};
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct TekCli {
    /// Which app to initialize
    #[command(subcommand)] mode: TekMode,
    /// Name of JACK client
    #[arg(short='n', long)] name: Option<String>,
    /// Whether to attempt to become transport master
    #[arg(short='S', long, default_value_t = false)] sync_lead: bool,
    /// Whether to sync to external transport master
    #[arg(short='s', long, default_value_t = true)] sync_follow: bool,
    /// Initial tempo in beats per minute
    #[arg(short='b', long, default_value = None)] bpm: Option<f64>,
    /// Whether to include a transport toolbar (default: true)
    #[arg(short='t', long, default_value_t = true)] show_clock: bool,
    /// MIDI outs to connect to (multiple instances accepted)
    #[arg(short='I', long)] midi_from: Vec<String>,
    /// MIDI outs to connect to (multiple instances accepted)
    #[arg(short='i', long)] midi_from_re: Vec<String>,
    /// MIDI ins to connect to (multiple instances accepted)
    #[arg(short='O', long)] midi_to: Vec<String>,
    /// MIDI ins to connect to (multiple instances accepted)
    #[arg(short='o', long)] midi_to_re: Vec<String>,
    /// Audio outs to connect to left input
    #[arg(short='l', long)] left_from: Vec<String>,
    /// Audio outs to connect to right input
    #[arg(short='r', long)] right_from: Vec<String>,
    /// Audio ins to connect from left output
    #[arg(short='L', long)] left_to: Vec<String>,
    /// Audio ins to connect from right output
    #[arg(short='R', long)] right_to: Vec<String>,
}
#[derive(Debug, Clone, Subcommand)] pub enum TekMode {
    /// A standalone transport clock.
    Clock,
    /// A MIDI sequencer.
    Sequencer,
    /// A MIDI-controlled audio sampler.
    Sampler,
    /// Sequencer and sampler together.12
    Groovebox,
    /// Multi-track MIDI sequencer.
    Arranger {
        /// Number of scenes
        #[arg(short = 'y', long, default_value_t = 1)] scenes: usize,
        /// Number of tracks
        #[arg(short = 'x', long, default_value_t = 1)] tracks: usize,
        /// Width of tracks
        #[arg(short = 'w', long, default_value_t = 9)] track_width: usize,
    },
    /// TODO: A MIDI-controlled audio mixer
    Mixer,
    /// TODO: A customizable channel strip
    Track,
    /// TODO: An audio plugin host
    Plugin,
}
impl TekCli {
    pub fn run (&self) -> Usually<()> {
        let name        = self.name.as_ref().map_or("tek", |x|x.as_str());
        //let color       = ItemPalette::random();
        let jack        = JackConnection::new(name)?;
        let engine      = Tui::new()?;
        let empty       = &[] as &[&str];
        let midi_froms  = PortConnection::collect(&self.midi_from,  &self.midi_from_re, empty);
        let midi_tos    = PortConnection::collect(&self.midi_to,    &self.midi_to_re,   empty);
        let left_froms  = PortConnection::collect(&self.left_from,  empty, empty);
        let left_tos    = PortConnection::collect(&self.left_to,    empty, empty);
        let right_froms = PortConnection::collect(&self.right_from, empty, empty);
        let right_tos   = PortConnection::collect(&self.right_to,   empty, empty);
        let audio_froms = &[left_froms.as_slice(), right_froms.as_slice()];
        let audio_tos   = &[left_tos.as_slice(),   right_tos.as_slice()  ];
        engine.run(&jack.activate_with(|jack|match self.mode {
            TekMode::Clock => Tek::new_clock(
                jack, self.bpm, self.sync_lead, self.sync_follow,
                &midi_froms, &midi_tos),
            TekMode::Sequencer => Tek::new_sequencer(
                jack, self.bpm, self.sync_lead, self.sync_follow,
                &midi_froms, &midi_tos),
            TekMode::Groovebox => Tek::new_groovebox(
                jack, self.bpm, self.sync_lead, self.sync_follow,
                &midi_froms, &midi_tos,
                &audio_froms, &audio_tos),
            TekMode::Arranger { scenes, tracks, track_width, .. } => Tek::new_arranger(
                jack, self.bpm, self.sync_lead, self.sync_follow,
                &midi_froms, &midi_tos,
                &audio_froms, &audio_tos,
                scenes, tracks, track_width),
            _ => todo!()
        })?)
    }
}
impl Tek {
    pub fn new_clock (
        jack: &Arc<RwLock<JackConnection>>,
        bpm: Option<f64>, sync_lead: bool, sync_follow: bool,
        midi_froms: &[PortConnection], midi_tos: &[PortConnection],
    ) -> Usually<Self> {
        let tek = Self {
            view:       SourceIter(include_str!("./view_transport.edn")),
            jack:       jack.clone(),
            color:      ItemPalette::random(),
            clock:      Clock::new(jack, bpm),
            midi_ins:   vec![JackPort::<MidiIn>::new(jack, "GlobalI", midi_froms)?],
            midi_outs:  vec![JackPort::<MidiOut>::new(jack, "GlobalO", midi_tos)?],
            keys:       SourceIter(KEYS_APP),
            keys_clip:  SourceIter(KEYS_CLIP),
            keys_track: SourceIter(KEYS_TRACK),
            keys_scene: SourceIter(KEYS_SCENE),
            keys_mix:   SourceIter(KEYS_MIX),
            fmtd_beat:  Arc::new(RwLock::new(String::with_capacity(16))),
            fmtd_time:  Arc::new(RwLock::new(String::with_capacity(16))),
            fmtd_bpm:   Arc::new(RwLock::new(String::with_capacity(16))),
            fmtd_sr:    Arc::new(RwLock::new(String::with_capacity(16))),
            fmtd_buf:   Arc::new(RwLock::new(String::with_capacity(16))),
            fmtd_lat:   Arc::new(RwLock::new(String::with_capacity(16))),
            fmtd_stop:  "⏹".into(),
            ..Default::default()
        };
        tek.sync_lead(sync_lead);
        tek.sync_follow(sync_follow);
        Ok(tek)
    }
    pub fn new_sequencer (
        jack: &Arc<RwLock<JackConnection>>,
        bpm: Option<f64>, sync_lead: bool, sync_follow: bool,
        midi_froms: &[PortConnection], midi_tos: &[PortConnection],
    ) -> Usually<Self> {
        let clip = MidiClip::new("Clip", true, 384usize, None, Some(ItemColor::random().into()));
        let clip = Arc::new(RwLock::new(clip));
        Ok(Self {
            view: SourceIter(include_str!("./view_sequencer.edn")),
            pool: Some((&clip).into()),
            editor: Some((&clip).into()),
            editing: false.into(),
            midi_buf: vec![vec![];65536],
            player: Some(MidiPlayer::new(&jack, "sequencer", Some(&clip), &midi_froms, &midi_tos)?),
            ..Self::new_clock(jack, bpm, sync_lead, sync_follow, midi_froms, midi_tos)?
        })
    }
    pub fn new_groovebox (
        jack: &Arc<RwLock<JackConnection>>,
        bpm: Option<f64>, sync_lead: bool, sync_follow: bool,
        midi_froms: &[PortConnection], midi_tos: &[PortConnection],
        audio_froms: &[&[PortConnection];2], audio_tos: &[&[PortConnection];2],
    ) -> Usually<Self> {
        let app = Self {
            view: SourceIter(include_str!("./view_groovebox.edn")),
            sampler: Some(Sampler::new(jack, &"sampler", midi_froms, audio_froms, audio_tos)?),
            ..Self::new_sequencer(jack, bpm, sync_lead, sync_follow, midi_froms, midi_tos)?
        };
        if let Some(sampler) = app.sampler.as_ref().unwrap().midi_in.as_ref() {
            jack.connect_ports(&app.player.as_ref().unwrap().midi_outs[0].port, &sampler.port)?;
        }
        Ok(app)
    }
    pub fn new_arranger (
        jack: &Arc<RwLock<JackConnection>>,
        bpm: Option<f64>, sync_lead: bool, sync_follow: bool,
        midi_froms: &[PortConnection], midi_tos: &[PortConnection],
        audio_froms: &[&[PortConnection];2], audio_tos: &[&[PortConnection];2],
        scenes: usize, tracks: usize, track_width: usize,
    ) -> Usually<Self> {
        let mut arranger = Self {
            view: SourceIter(include_str!("./view_arranger.edn")),
            ..Self::new_groovebox(
                jack, bpm, sync_lead, sync_follow,
                midi_froms, midi_tos, audio_froms, audio_tos,
            )?
        };
        arranger.scenes_add(scenes);
        arranger.tracks_add(tracks, track_width, midi_froms, midi_tos);
        arranger.selected = Selection::Clip(1, 1);
        Ok(arranger)
    }
}
#[cfg(test)] fn test_tek_cli () {
    use clap::CommandFactory;
    TekCli::command().debug_assert();
}
