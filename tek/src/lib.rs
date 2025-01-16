#![allow(unused)]
#![allow(clippy::unit_arg)]
#![feature(adt_const_params)]
#![feature(associated_type_defaults)]
#![feature(if_let_guard)]
#![feature(impl_trait_in_assoc_type)]
#![feature(type_alias_impl_trait)]
pub(crate) use std::sync::{Arc, RwLock, atomic::{AtomicBool, Ordering::{self, *}}};
/// Standard result type.
pub type Usually<T> = std::result::Result<T, Box<dyn std::error::Error>>;
/// Standard optional result type.
pub type Perhaps<T> = std::result::Result<Option<T>, Box<dyn std::error::Error>>;
pub use ::tek_time::{self, *};
pub use ::tek_jack::{self, *, jack::*};
pub use ::tek_midi::{self, *, midly::{MidiMessage, num::*, live::*}};
pub use ::tek_sampler::{self, *};
pub use ::tek_plugin::{self, *};
pub use ::tek_tui::{
    *, tek_edn::*, tek_input::*, tek_output::*,
    ratatui, ratatui::{prelude::{Color, Style, Stylize, Buffer, Modifier}, buffer::Cell},
    crossterm, crossterm::event::{
        Event, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, KeyCode::{self, *},
    },
};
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
        #[arg(short = 'y', long, default_value_t = 1)] scenes:      usize,
        /// Number of tracks
        #[arg(short = 'x', long, default_value_t = 1)] tracks:      usize,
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
        Ok(match self.mode {
            TekMode::Clock =>
                engine.run(&jack.activate_with(|jack|Tek::new_clock(
                    jack, self.bpm))?)?,
            TekMode::Sequencer =>
                engine.run(&jack.activate_with(|jack|Tek::new_sequencer(
                    jack, self.bpm, &midi_froms, &midi_tos))?)?,
            TekMode::Groovebox =>
                engine.run(&jack.activate_with(|jack|Tek::new_groovebox(
                    jack, self.bpm, &midi_froms, &midi_tos, &audio_froms, &audio_tos))?)?,
            TekMode::Arranger { scenes, tracks, track_width, .. } =>
                engine.run(&jack.activate_with(|jack|Tek::new_arranger(
                    jack, self.bpm, &midi_froms, &midi_tos, &audio_froms, &audio_tos,
                    scenes, tracks, track_width,
                ))?)?,
            //TekMode::Sampler => engine.run(&jack.activate_with(|jack|Ok(
                //SamplerTui {
                    //cursor: (0, 0),
                    //editing: None,
                    //mode:    None,
                    //note_lo: 36.into(),
                    //note_pt: 36.into(),
                    //size:    Measure::new(),
                    //state:   Sampler::new(jack, &"sampler", &midi_froms,
                        //&[&left_froms, &right_froms],
                        //&[&left_tos, &right_tos])?,
                    //color,
                //}
            //))?)?,
            _ => todo!()
        })
    }
}
#[derive(Default, Debug)] pub struct Tek {
    pub jack:       Arc<RwLock<JackConnection>>,
    pub edn:        String,
    pub clock:      Clock,
    pub color:      ItemPalette,
    pub editing:    AtomicBool,
    pub pool:       Option<MidiPool>,
    pub editor:     Option<MidiEditor>,
    pub player:     Option<MidiPlayer>,
    pub sampler:    Option<Sampler>,
    pub midi_buf:   Vec<Vec<Vec<u8>>>,
    pub midi_ins:   Vec<JackPort<MidiIn>>,
    pub midi_outs:  Vec<JackPort<MidiOut>>,
    pub audio_ins:  Vec<JackPort<AudioIn>>,
    pub audio_outs: Vec<JackPort<AudioOut>>,
    pub note_buf:   Vec<u8>,
    pub tracks:     Vec<Track>,
    pub scenes:     Vec<Scene>,
    pub selected:   Selection,
    pub splits:     Vec<u16>,
    pub size:       Measure<TuiOut>,
    pub perf:       PerfModel,
    pub compact:    bool,
    pub history:    Vec<TekCommand>,
}
has_size!(<TuiOut>|self: Tek|&self.size);
has_clock!(|self: Tek|self.clock);
has_clips!(|self: Tek|self.pool.as_ref().expect("no clip pool").clips);
//has_editor!(|self: Tek|self.editor.as_ref().expect("no editor"));
has_jack!(|self: Tek|&self.jack);
has_sampler!(|self: Tek|{
    sampler = self.sampler;
    index   = self.editor.as_ref().map(|e|e.note_point()).unwrap_or(0);
});
has_editor!(|self: Tek|{
    editor = self.editor;
    editor_w = {
        let size      = self.size.w();
        let editor    = self.editor.as_ref().expect("missing editor");
        let time_len  = editor.time_len().get();
        let time_zoom = editor.time_zoom().get().max(1);
        (5 + (time_len / time_zoom)).min(size.saturating_sub(20)).max(16)
    };
    editor_h = 15;
    is_editing = self.editing.load(Relaxed);
});
edn_provide!(# usize: |self: Tek| {
    ":scene"      => 0,
    ":scene-next" => 0,
    ":scene-prev" => 0,
    ":track"      => 0,
    ":track-next" => 0,
    ":track-prev" => 0,
});
edn_view!(TuiOut: |self: Tek| self.size.of(EdnView::from_source(self, self.edn.as_ref())); {
    bool  {};
    isize {};
    Color {};
    Selection {};
    Arc<RwLock<MidiClip>> {};
    Option<Arc<RwLock<MidiClip>>> {};
    // Provide sizes:
    u16 {
        ":sidebar-w" => self.sidebar_w(),
        ":sample-h"  => if self.compact() { 0 } else { 5 },
        ":samples-w" => if self.compact() { 4 } else { 11 },
        ":samples-y" => if self.compact() { 1 } else { 0 },
        ":pool-w"    => if self.compact() { 5 } else {
            let w = self.size.w();
            if w > 60 { 20 } else if w > 40 { 15 } else { 10 } } };
    // Provide components:
    Box<dyn Render<TuiOut> + 'a> {
        ":editor"  => (&self.editor).boxed(),
        ":pool"    => self.pool.as_ref().map(|pool|PoolView(self.compact(), pool)).boxed(),
        ":sample"  => self.view_sample(self.is_editing()).boxed(),
        ":sampler" => self.view_sampler(self.is_editing(), &self.editor).boxed(),
        ":status"  => self.editor.as_ref().map(|e|Bsp::e(e.clip_status(), e.edit_status())).boxed(),
        ":toolbar" => self.view_clock().boxed(),//ClockView::new(true, &self.clock).boxed(),
        ":tracks"  => self.row(self.w(), 3, self.track_header(), self.track_cells()).boxed(),
        ":inputs"  => self.row(self.w(), 3, self.input_header(), self.input_cells()).boxed(),
        ":outputs" => self.row(self.w(), 3, self.output_header(), self.output_cells()).boxed(),
        ":scenes"  => Outer(Style::default().fg(TuiTheme::g(0))).enclose_bg(self.row(
            self.w(),
            self.size.h().saturating_sub(12) as u16,
            self.scene_header(),
            self.scene_cells(self.is_editing())
        )).boxed() }});
impl Tek {
    pub fn new_arranger (
        jack:        &Arc<RwLock<JackConnection>>,
        bpm:         Option<f64>,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        audio_froms: &[&[PortConnection];2],
        audio_tos:   &[&[PortConnection];2],
        scenes:      usize,
        tracks:      usize,
        track_width: usize,
    ) -> Usually<Self> {
        let mut arranger = Self {
            edn: include_str!("./view_arranger.edn").to_string(),
            ..Self::new_groovebox(jack, bpm, midi_froms, midi_tos, audio_froms, audio_tos)?
        };
        arranger.scenes_add(scenes);
        arranger.tracks_add(tracks, track_width, &[], &[]);
        Ok(arranger)
    }
    pub fn new_groovebox (
        jack:        &Arc<RwLock<JackConnection>>,
        bpm:         Option<f64>,
        midi_froms:  &[PortConnection],
        midi_tos:    &[PortConnection],
        audio_froms: &[&[PortConnection];2],
        audio_tos:   &[&[PortConnection];2],
    ) -> Usually<Self> {
        let app = Self {
            edn: include_str!("./view_groovebox.edn").to_string(),
            sampler: Some(Sampler::new(
                jack,
                &"sampler",
                midi_froms,
                audio_froms,
                audio_tos
            )?),
            ..Self::new_sequencer(jack, bpm, midi_froms, midi_tos)?
        };
        if let Some(sampler) = app.sampler.as_ref().unwrap().midi_in.as_ref() {
            jack.connect_ports(&app.player.as_ref().unwrap().midi_outs[0].port, &sampler.port)?;
        }
        Ok(app)
    }
    pub fn new_sequencer (
        jack:       &Arc<RwLock<JackConnection>>,
        bpm:        Option<f64>,
        midi_froms: &[PortConnection],
        midi_tos:   &[PortConnection],
    ) -> Usually<Self> {
        let clip = MidiClip::new("Clip", true, 384usize, None, Some(ItemColor::random().into()));
        let clip = Arc::new(RwLock::new(clip));
        Ok(Self {
            edn:      include_str!("./view_sequencer.edn").to_string(),
            pool:     Some((&clip).into()),
            editor:   Some((&clip).into()),
            editing:  false.into(),
            midi_buf: vec![vec![];65536],
            player:   Some(MidiPlayer::new(
                &jack,
                "sequencer",
                Some(&clip),
                &midi_froms,
                &midi_tos
            )?),
            ..Self::new_clock(jack, bpm)?
        })
    }
    pub fn new_clock (
        jack: &Arc<RwLock<JackConnection>>,
        bpm:  Option<f64>,
    ) -> Usually<Self> {
        // TODO: enable sync master/follow
        //let sync_clock = |jack: &Arc<RwLock<JackConnection>>, app|{
            //if cli.sync_lead {
                //jack.read().unwrap().client().register_timebase_callback(false, |mut state|{
                    //app.clock().playhead.update_from_sample(state.position.frame() as f64);
                    //state.position.bbt = Some(app.clock().bbt());
                    //state.position
                //})
            //} else if cli.sync_follow {
                //jack.read().unwrap().client().register_timebase_callback(false, |state|{
                    //app.clock().playhead.update_from_sample(state.position.frame() as f64);
                    //state.position
                //})
            //} else {
                //Ok(())
            //}
        //};
        Ok(Self {
            edn:   include_str!("./view_transport.edn").to_string(),
            jack:  jack.clone(),
            color: ItemPalette::random(),
            clock: Clock::new(jack, bpm),
            ..Default::default()
        })
    }
    fn compact (&self) -> bool { self.compact }
    fn is_editing (&self) -> bool { self.editing.load(Relaxed) }
    fn editor (&self) -> impl Content<TuiOut> + '_ { &self.editor }
    fn view_clock (&self) -> impl Content<TuiOut> + use<'_> {
        Outer(Style::default().fg(TuiTheme::g(0))).enclose(row!(
            OutputStats::new(self.compact, &self.clock),
            " ",
            PlayPause { compact: false, playing: self.clock.is_rolling() },
            " ",
            BeatStats::new(self.compact, &self.clock),
        ))
    }
    fn pool (&self) -> impl Content<TuiOut> + use<'_> {
        self.pool.as_ref()
            .map(|pool|Align::e(Fixed::x(self.sidebar_w(), PoolView(self.compact(), pool))))
    }
    fn w (&self) -> u16 {
        self.tracks_sizes(self.is_editing(), self.editor_w())
            .last()
            .map(|x|x.3 as u16)
            .unwrap_or(0)
    }
    fn sidebar_w (&self) -> u16 {
        let w = self.size.w();
        let w = if w > 60 { 20 } else if w > 40 { 15 } else { 10 };
        let w = if self.is_editing() { 8 } else { w };
        w
    }
    fn row <'a> (
        &'a self, w: u16, h: u16, a: impl Content<TuiOut> + 'a, b: impl Content<TuiOut> + 'a
    ) -> impl Content<TuiOut> + 'a {
        Fixed::y(h, Bsp::e(
            Fixed::x(self.sidebar_w() as u16, a),
            Fill::x(Align::c(Fixed::xy(w, h, b)))
        ))
    }
    fn clip (&self) -> Option<Arc<RwLock<MidiClip>>> {
        self.scene()?.clips.get(self.selected().track()?)?.clone()
    }
    fn toggle_loop (&mut self) {
        if let Some(clip) = self.clip() {
            clip.write().unwrap().toggle_loop()
        }
    }
    //fn randomize_color (&mut self) {
        //match self.selected {
            //Selection::Mix        => { self.color = ItemPalette::random() },
            //Selection::Track(t)   => { self.tracks[t].color = ItemPalette::random() },
            //Selection::Scene(s)   => { self.scenes[s].color = ItemPalette::random() },
            //Selection::Clip(t, s) => if let Some(clip) = &self.scenes[s].clips[t] {
                //clip.write().unwrap().color = ItemPalette::random();
            //}
        //}
    //}
    fn track_add (
        &mut self,
        name:  Option<&str>,
        color: Option<ItemPalette>
    ) -> Usually<&mut Track> {
        let name = name.map_or_else(||self.track_next_name(), |x|x.to_string().into());
        let track = Track {
            width:  (name.len() + 2).max(9),
            color:  color.unwrap_or_else(ItemPalette::random),
            player: MidiPlayer::from(self.clock()),
            name,
            ..Default::default()
        };
        self.tracks_mut().push(track);
        let len = self.tracks().len();
        let index = len - 1;
        for scene in self.scenes_mut().iter_mut() {
            while scene.clips.len() < len {
                scene.clips.push(None);
            }
        }
        Ok(&mut self.tracks_mut()[index])
    }
    fn tracks_add (
        &mut self,
        count:     usize,
        width:     usize,
        midi_from: &[PortConnection],
        midi_to:   &[PortConnection],
    ) -> Usually<()> {
        let jack = self.jack().clone();
        let track_color_1 = ItemColor::random();
        let track_color_2 = ItemColor::random();
        for i in 0..count {
            let color     = track_color_1.mix(track_color_2, i as f32 / count as f32).into();
            let mut track = self.track_add(None, Some(color))?;
            track.width   = width;
            let port = JackPort::<MidiIn>::new(&jack, &format!("{}I", &track.name), midi_from)?;
            track.player.midi_ins.push(port);
            let port = JackPort::<MidiOut>::new(&jack, &format!("{}O", &track.name), midi_to)?;
            track.player.midi_outs.push(port);
        }
        Ok(())
    }
    fn track_del (&mut self, index: usize) {
        self.tracks_mut().remove(index);
        for scene in self.scenes_mut().iter_mut() {
            scene.clips.remove(index);
        }
    }
    fn scene_add (&mut self, name: Option<&str>, color: Option<ItemPalette>)
        -> Usually<&mut Scene>
    {
        let scene = Scene {
            name:  name.map_or_else(||self.scene_default_name(), |x|x.to_string().into()),
            clips: vec![None;self.tracks().len()],
            color: color.unwrap_or_else(ItemPalette::random),
        };
        self.scenes_mut().push(scene);
        let index = self.scenes().len() - 1;
        Ok(&mut self.scenes_mut()[index])
    }
    fn scenes_add (&mut self, n: usize) -> Usually<()> {
        let scene_color_1 = ItemColor::random();
        let scene_color_2 = ItemColor::random();
        for i in 0..n {
            let _scene = self.scene_add(None, Some(
                scene_color_1.mix(scene_color_2, i as f32 / n as f32).into()
            ))?;
        }
        Ok(())
    }
    fn scene_cells <'a> (&'a self, editing: bool) -> BoxThunk<'a, TuiOut> {
        let tracks = move||self.tracks_sizes(self.is_editing(), self.editor_w());
        let scenes = ||self.scenes_sizes(self.is_editing(), 2, 15);
        let selected_track = self.selected().track();
        let selected_scene = self.selected().scene();
        (move||Align::c(Map::new(tracks, move|(_, track, x1, x2), t| {
            let w = (x2 - x1) as u16;
            let color: ItemPalette = track.color.dark.into();
            let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
            let cells = Map::new(scenes, move|(_, scene, y1, y2), s| {
                let h = (1 + y2 - y1) as u16;
                let color = scene.color;
                let (name, fg, bg) = if let Some(c) = &scene.clips[t] {
                    let c = c.read().unwrap();
                    (c.name.to_string(), c.color.lightest.rgb, c.color.base.rgb)
                } else {
                    ("⏹ ".to_string(), TuiTheme::g(64), TuiTheme::g(32))
                };
                let last   = last_color.read().unwrap().clone();
                let active = editing && selected_scene == Some(s) && selected_track == Some(t);
                let editor = Thunk::new(||self.editor());
                let cell   = Thunk::new(move||phat_sel_3(
                    selected_track == Some(t) && selected_scene == Some(s),
                    Tui::fg(fg, Push::x(1, Tui::bold(true, name.to_string()))),
                    Tui::fg(fg, Push::x(1, Tui::bold(true, name.to_string()))),
                    if selected_track == Some(t) && selected_scene.map(|s|s+1) == Some(s) {
                        None
                    } else {
                        Some(bg.into())
                    },
                    bg.into(),
                    bg.into(),
                ));
                let cell = Either::new(active, editor, cell);
                *last_color.write().unwrap() = bg.into();
                map_south(y1 as u16, h, Push::y(1, Fixed::y(h, cell)))
            });
            map_east(x1 as u16, w,
                Outer(Style::default().fg(TuiTheme::g(0))).enclose(cells)).boxed()
        })).boxed()).into()
    }
    fn activate (&mut self) -> Usually<()> {
        let selected = self.selected().clone();
        match selected {
            Selection::Scene(s) => {
                let mut clips = vec![];
                for (t, _) in self.tracks().iter().enumerate() {
                    clips.push(self.scenes()[s].clips[t].clone());
                }
                for (t, track) in self.tracks_mut().iter_mut().enumerate() {
                    if track.player.play_clip.is_some() || clips[t].is_some() {
                        track.player.enqueue_next(clips[t].as_ref());
                    }
                }
                if self.clock().is_stopped() {
                    self.clock().play_from(Some(0))?;
                }
            },
            Selection::Clip(t, s) => {
                let clip = self.scenes()[s].clips[t].clone();
                self.tracks_mut()[t].player.enqueue_next(clip.as_ref());
            },
            _ => {}
        }
        Ok(())
    }
}
const KEYS_APP:   &str = include_str!("keys.edn");
const KEYS_CLIP:  &str = include_str!("keys_clip.edn");
const KEYS_TRACK: &str = include_str!("keys_track.edn");
const KEYS_SCENE: &str = include_str!("keys_scene.edn");
const KEYS_MIX:   &str = include_str!("keys_mix.edn");
handle!(TuiIn: |self: Tek, input|Ok({
    use EdnItem::*;
    let mut command: Option<TekCommand> = None;
    // Handle from root keymap
    if let Some(command) = EdnKeyMapToCommand::new(KEYS_APP)?.from::<_, TekCommand>(self, input) {
        if let Some(undo) = command.execute(self)? { self.history.push(undo); }
        return Ok(Some(true))
    }
    // Handle from selection-dependent keymaps
    if let Some(command) = EdnKeyMapToCommand::new(match self.selected() {
        Selection::Clip(t, s) => KEYS_CLIP,
        Selection::Track(t)   => KEYS_TRACK,
        Selection::Scene(s)   => KEYS_SCENE,
        Selection::Mix        => KEYS_MIX,
    })?.from::<_, TekCommand>(
        self, input
    ) {
        if let Some(undo) = command.execute(self)? { self.history.push(undo); }
        return Ok(Some(true))
    }
    None
}));
#[derive(Clone, Debug)] pub enum TekCommand {
    Clip(ClipCommand),
    Clock(ClockCommand),
    Color(ItemPalette),
    Compact(Option<bool>),
    Editor(MidiEditCommand),
    Enqueue(Option<Arc<RwLock<MidiClip>>>),
    History(isize),
    Pool(PoolCommand),
    Sampler(SamplerCommand),
    Scene(SceneCommand),
    Select(Selection),
    StopAll,
    Track(TrackCommand),
    Zoom(Option<usize>),
}
edn_command!(TekCommand: |app: Tek| {
    ("compact" [] Self::Compact(None))
    ("compact" [c: bool] Self::Compact(c))

    ("color" [c: Color] Self::Color(c.map(ItemPalette::from).unwrap_or_default()))

    ("undo" [d: usize] Self::History(-(d.unwrap_or(0)as isize)))
    ("redo" [d: usize] Self::History(d.unwrap_or(0) as isize))

    ("zoom" [z: usize] Self::Zoom(z))

    ("stop-all" [] Self::StopAll)
    ("enqueue" [c: Arc<RwLock<MidiClip>>] Self::Enqueue(c))
    ("select" [t: usize, s: usize] match (t.expect("no track"), s.expect("no scene")) {
        (0, 0) => Self::Select(Selection::Mix),
        (t, 0) => Self::Select(Selection::Track(t - 1)),
        (0, s) => Self::Select(Selection::Scene(s - 1)),
        (t, s) => Self::Select(Selection::Clip(t - 1, s - 1)),
    })

    ("clip" [a, ..b] Self::Clip(ClipCommand::from_edn(app, &a.to_ref(), b)
        .expect("invalid command")))
    ("clock" [a, ..b] Self::Clock(ClockCommand::from_edn(app.clock(), &a.to_ref(), b)
        .expect("invalid command")))
    ("editor" [a, ..b] Self::Editor(MidiEditCommand::from_edn(app.editor.as_ref().expect("no editor"), &a.to_ref(), b)
        .expect("invalid command")))
    ("pool" [a, ..b] Self::Pool(PoolCommand::from_edn(app.pool.as_ref().expect("no pool"), &a.to_ref(), b)
        .expect("invalid command")))
    ("sampler" [a, ..b] Self::Sampler(SamplerCommand::from_edn(app.sampler.as_ref().expect("no sampler"), &a.to_ref(), b)
        .expect("invalid command")))
    ("scene" [a, ..b] Self::Scene(SceneCommand::from_edn(app, &a.to_ref(), b)
        .expect("invalid command")))
    ("track" [a, ..b] Self::Track(TrackCommand::from_edn(app, &a.to_ref(), b)
        .expect("invalid command")))
});
command!(|self: TekCommand, app: Tek|match self {
    Self::Zoom(_)        => { println!("\n\rtodo: global zoom"); None },
    Self::History(delta) => { println!("\n\rtodo: undo/redo"); None },
    Self::Select(s)      => { app.selected = s; None },
    Self::Clock(cmd)     => cmd.delegate(app, Self::Clock)?,
    Self::Scene(cmd)     => cmd.delegate(app, Self::Scene)?,
    Self::Track(cmd)     => cmd.delegate(app, Self::Track)?,
    Self::Clip(cmd)      => cmd.delegate(app, Self::Clip)?,
    Self::Editor(cmd)    => app.editor.as_mut()
        .map(|editor|cmd.delegate(editor, Self::Editor)).transpose()?.flatten(),
    Self::Sampler(cmd)   => app.sampler.as_mut()
        .map(|sampler|cmd.delegate(sampler, Self::Sampler)).transpose()?.flatten(),
    Self::Enqueue(clip)  => app.player.as_mut()
        .map(|player|{player.enqueue_next(clip.as_ref());None}).flatten(),
    Self::Color(palette) => {
        let old = app.color;
        app.color = palette;
        Some(Self::Color(old))
    },
    Self::StopAll => {
        for track in 0..app.tracks.len(){app.tracks[track].player.enqueue_next(None);}
        None
    },
    Self::Pool(cmd) => if let Some(pool) = app.pool.as_mut() {
        let undo = cmd.clone().delegate(pool, Self::Pool)?;
        if let Some(editor) = app.editor.as_mut() {
            match cmd {
                // autoselect: automatically load selected clip in editor
                // autocolor:  update color in all places simultaneously
                PoolCommand::Select(_) | PoolCommand::Clip(PoolClipCommand::SetColor(_, _)) =>
                    editor.set_clip(pool.clip().as_ref()),
                _ => {}
            }
        };
        undo
    } else {
        None
    },
    Self::Compact(compact) => match compact {
        Some(compact) => {
            if app.compact != compact {
                app.compact = compact;
                Some(Self::Compact(Some(!compact)))
            } else {
                None
            }
        },
        None => {
            app.compact = !app.compact;
            Some(Self::Compact(Some(!app.compact)))
        }
    }
});
/// Represents the current user selection in the arranger
#[derive(PartialEq, Clone, Copy, Debug, Default)] pub enum Selection {
    /// The whole mix is selected
    #[default] Mix,
    /// A track is selected.
    Track(usize),
    /// A scene is selected.
    Scene(usize),
    /// A clip (track × scene) is selected.
    Clip(usize, usize),
}
/// Focus identification methods
impl Selection {
    pub fn is_mix   (&self) -> bool { matches!(self, Self::Mix) }
    pub fn is_track (&self) -> bool { matches!(self, Self::Track(_)) }
    pub fn is_scene (&self) -> bool { matches!(self, Self::Scene(_)) }
    pub fn is_clip  (&self) -> bool { matches!(self, Self::Clip(_, _)) }
    pub fn track (&self) -> Option<usize> {
        use Selection::*;
        match self { Clip(t, _) => Some(*t), Track(t) => Some(*t), _ => None }
    }
    pub fn scene (&self) -> Option<usize> {
        use Selection::*;
        match self { Clip(_, s) => Some(*s), Scene(s) => Some(*s), _ => None }
    }
    pub fn description (&self, tracks: &[Track], scenes: &[Scene]) -> Arc<str> {
        format!("Selected: {}", match self {
            Self::Mix => "Everything".to_string(),
            Self::Track(t) => tracks.get(*t).map(|track|format!("T{t}: {}", &track.name))
                .unwrap_or_else(||"T??".into()),
            Self::Scene(s) => scenes.get(*s).map(|scene|format!("S{s}: {}", &scene.name))
                .unwrap_or_else(||"S??".into()),
            Self::Clip(t, s) => match (tracks.get(*t), scenes.get(*s)) {
                (Some(_), Some(scene)) => match scene.clip(*t) {
                    Some(clip) => format!("T{t} S{s} C{}", &clip.read().unwrap().name),
                    None       => format!("T{t} S{s}: Empty")
                },
                _ => format!("T{t} S{s}: Empty"),
            }
        }).into()
    }
}
impl HasSelection for Tek {
    fn selected (&self) -> &Selection { &self.selected }
    fn selected_mut (&mut self) -> &mut Selection { &mut self.selected }
}
pub trait HasSelection {
    fn selected (&self) -> &Selection;
    fn selected_mut (&mut self) -> &mut Selection;
}
#[derive(Debug, Default)] pub struct Track {
    /// Name of track
    name:       Arc<str>,
    /// Preferred width of track column
    width:      usize,
    /// Identifying color of track
    color:      ItemPalette,
    /// MIDI player state
    player:     MidiPlayer,
    /// Inputs of 1st device
    audio_ins:  Vec<JackPort<AudioIn>>,
    /// Outputs of last device
    audio_outs: Vec<JackPort<AudioOut>>,
    /// Device chain
    devices:    Vec<Box<dyn Device>>,
}
has_clock!(|self: Track|self.player.clock);
has_player!(|self: Track|self.player);
impl Track {
    const MIN_WIDTH: usize = 9;
    fn width_inc (&mut self) { self.width += 1; }
    fn width_dec (&mut self) { if self.width > Track::MIN_WIDTH { self.width -= 1; } }
}
#[derive(Clone, Debug)] pub enum TrackCommand {
    Add,
    Del(usize),
    Stop(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
}
edn_command!(TrackCommand: |app: Tek| {
    ("add"   [] Self::Add)
    ("size"  [a: usize] Self::SetSize(a.unwrap()))
    ("zoom"  [a: usize] Self::SetZoom(a.unwrap()))
    ("color" [a: usize] Self::SetColor(a.unwrap(), ItemPalette::random()))
    ("del"   [a: usize] Self::Del(a.unwrap()))
    ("stop"  [a: usize] Self::Stop(a.unwrap()))
    ("swap"  [a: usize, b: usize] Self::Swap(a.unwrap(), b.unwrap()))
});
command!(|self: TrackCommand, app: Tek|match self {
    Self::Add         => { app.track_add(None, None)?; None },
    Self::Del(index)  => { app.track_del(index);       None },
    Self::Stop(track) => { app.tracks[track].player.enqueue_next(None); None },
    Self::SetColor(index, color) => {
        let old = app.tracks[index].color;
        app.tracks[index].color = color;
        Some(Self::SetColor(index, old))
    },
    _ => None
});
impl HasTracks for Tek {
    fn midi_ins (&self) -> &Vec<JackPort<MidiIn>> { &self.midi_ins }
    fn midi_outs (&self) -> &Vec<JackPort<MidiOut>> { &self.midi_outs }
    fn tracks (&self) -> &Vec<Track> { &self.tracks }
    fn tracks_mut (&mut self) -> &mut Vec<Track> { &mut self.tracks }
}
pub trait HasTracks: HasSelection + HasClock + HasJack + HasEditor + Send + Sync {
    fn midi_ins (&self) -> &Vec<JackPort<MidiIn>>;
    fn midi_outs (&self) -> &Vec<JackPort<MidiOut>>;
    fn tracks (&self) -> &Vec<Track>;
    fn tracks_mut (&mut self) -> &mut Vec<Track>;
    fn track_longest (&self) -> usize {
        self.tracks().iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    fn tracks_sizes <'a> (&'a self, editing: bool, bigger: usize)
        -> impl Iterator<Item=(usize, &'a Track, usize, usize)> + Send + Sync + 'a
    {
        let mut x = 0;
        let active = match self.selected() {
            Selection::Track(t)   if editing => Some(t),
            Selection::Clip(t, _) if editing => Some(t),
            _ => None
        };
        self.tracks().iter().enumerate().map(move |(index, track)|{
            let width = if Some(&index) == active { bigger } else { track.width.max(8) };
            let data = (index, track, x, x + width);
            x += width;
            data
        })
    }
    fn track_next_name (&self) -> Arc<str> {
        format!("Trk{:02}", self.tracks().len() + 1).into()
    }
    fn track (&self) -> Option<&Track> {
        self.selected().track().and_then(|s|self.tracks().get(s))
    }
    fn track_mut (&mut self) -> Option<&mut Track> {
        self.selected().track().and_then(|s|self.tracks_mut().get_mut(s))
    }
    fn track_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (||Tui::bg(TuiTheme::g(32), Bsp::s(
            button(" C-t ", " add track "),
            button(" C-a ", " add scene "),
        )).boxed()).into()
    }
    fn track_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        let iter = ||self.tracks_sizes(self.is_editing(), self.editor_w());
        (move||Align::x(Map::new(iter, move|(_, track, x1, x2), i| {
            let name   = Push::x(1, &track.name);
            let color  = track.color;
            let fg     = color.lightest.rgb;
            let bg     = color.base.rgb;
            let active = self.selected().track() == Some(i);
            let bfg    = if active { Color::Rgb(255,255,255) } else { Color::Rgb(0,0,0) };
            let border = Style::default().fg(bfg).bg(bg);
            Tui::bg(bg, map_east(x1 as u16, (x2 - x1) as u16,
                Outer(border).enclose(Tui::fg_bg(fg, bg, Tui::bold(true, Fill::x(Align::x(name)))))
            ))
        })).boxed()).into()
    }
    fn input_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        let fg = TuiTheme::g(224);
        let bg = TuiTheme::g(64);
        (move||Bsp::s(button(" I ", " midi ins "), self.midi_ins().get(0).map(|inp|Bsp::s(
            Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(inp.name.clone())))),
            inp.connect.get(0).map(|connect|Fill::x(Align::w(Tui::bold(false,
                Tui::fg_bg(fg, bg, connect.info()))))),
        ))).boxed()).into()
    }
    fn input_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (move||Align::x(Map::new(||self.tracks_sizes(self.is_editing(), self.editor_w()), move|(_, track, x1, x2), i| {
            let w = (x2 - x1) as u16;
            let color: ItemPalette = track.color.dark.into();
            map_east(x1 as u16, w, Fixed::x(w, Self::cell(color, Bsp::n(
                Self::rec_mon(color.base.rgb, false, false),
                phat_hi(color.base.rgb, color.dark.rgb)
            ))))
        })).boxed()).into()
    }
    fn rec_mon (bg: Color, rec: bool, mon: bool) -> impl Content<TuiOut> {
        row!(
          Tui::fg_bg(if rec { Color::Red   } else { bg }, bg, "▐"),
          Tui::fg_bg(if rec { Color::White } else { Color::Rgb(0,0,0) }, bg, "REC"),
          Tui::fg_bg(if rec { Color::White } else { bg }, bg, "▐"),
          Tui::fg_bg(if mon { Color::White } else { Color::Rgb(0,0,0) }, bg, "MON"),
          Tui::fg_bg(if mon { Color::White } else { bg }, bg, "▌"),
        )
    }
    fn output_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        let fg = TuiTheme::g(224);
        let bg = TuiTheme::g(64);
        (move||Bsp::s(button(" O ", " midi outs "), self.midi_outs().get(0).map(|out|Bsp::s(
            Fill::x(Tui::bold(true, Tui::fg_bg(fg, bg, Align::w(out.name.clone())))),
            out.connect.get(0).map(|connect|Fill::x(Align::w(Tui::bold(false,
                Tui::fg_bg(fg, bg, connect.info()))))),
        ))).boxed()).into()
    }
    fn output_cells <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (move||Align::x(Map::new(||self.tracks_sizes(self.is_editing(), self.editor_w()), move|(_, track, x1, x2), i| {
            let w = (x2 - x1) as u16;
            let color: ItemPalette = track.color.dark.into();
            map_east(x1 as u16, w, Fixed::x(w, Self::cell(color, Bsp::n(
                Self::mute_solo(color.base.rgb, false, false),
                phat_hi(color.dark.rgb, color.darker.rgb)
            ))))
        })).boxed()).into()
    }
    fn mute_solo (bg: Color, mute: bool, solo: bool) -> impl Content<TuiOut> {
        row!(
          Tui::fg_bg(if mute { Color::White } else { Color::Rgb(0,0,0) }, bg, "MUTE"),
          Tui::fg_bg(if mute { Color::White } else { bg }, bg, "▐"),
          Tui::fg_bg(if solo { Color::White } else { Color::Rgb(0,0,0) }, bg, "SOLO"),
        )
    }
    fn cell <T: Content<TuiOut>> (color: ItemPalette, field: T) -> impl Content<TuiOut> {
        Tui::fg_bg(color.lightest.rgb, color.base.rgb, Fixed::y(1, field))
    }
}
trait Device: Send + Sync + std::fmt::Debug {}
impl Device for Sampler {}
impl Device for Plugin {}
#[derive(Debug, Default)] pub struct Scene {
    /// Name of scene
    name:  Arc<str>,
    /// Clips in scene, one per track
    clips: Vec<Option<Arc<RwLock<MidiClip>>>>,
    /// Identifying color of scene
    color: ItemPalette,
}
impl Scene {
    /// Returns the pulse length of the longest clip in the scene
    pub fn pulses (&self) -> usize {
        self.clips.iter().fold(0, |a, p|{
            a.max(p.as_ref().map(|q|q.read().unwrap().length).unwrap_or(0))
        })
    }
    /// Returns true if all clips in the scene are
    /// currently playing on the given collection of tracks.
    pub fn is_playing (&self, tracks: &[Track]) -> bool {
        self.clips.iter().any(|clip|clip.is_some()) && self.clips.iter().enumerate()
            .all(|(track_index, clip)|match clip {
                Some(c) => tracks
                    .get(track_index)
                    .map(|track|{
                        if let Some((_, Some(clip))) = track.player().play_clip() {
                            *clip.read().unwrap() == *c.read().unwrap()
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false),
                None => true
            })
    }
    pub fn clip (&self, index: usize) -> Option<&Arc<RwLock<MidiClip>>> {
        match self.clips.get(index) { Some(Some(clip)) => Some(clip), _ => None }
    }
}
#[derive(Clone, Debug)] pub enum SceneCommand {
    Add,
    Del(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
    SetColor(usize, ItemPalette),
    Enqueue(usize),
}
edn_command!(SceneCommand: |app: Tek| {
    ("add"     [] Self::Add)
    ("del"     [a: usize] Self::Del(0))
    ("zoom"    [a: usize] Self::SetZoom(a.unwrap()))
    ("color"   [a: usize] Self::SetColor(a.unwrap(), ItemPalette::random()))
    ("enqueue" [a: usize] Self::Enqueue(a.unwrap()))
    ("swap"    [a: usize, b: usize] Self::Swap(a.unwrap(), b.unwrap()))
});
command!(|self: SceneCommand, app: Tek|match self {
    Self::Add => { app.scene_add(None, None)?; None }
    Self::Del(index) => { app.scene_del(index); None },
    Self::SetColor(index, color) => {
        let old = app.scenes[index].color;
        app.scenes[index].color = color;
        Some(Self::SetColor(index, old))
    },
    Self::Enqueue(scene) => {
        for track in 0..app.tracks.len() {
            app.tracks[track].player.enqueue_next(app.scenes[scene].clips[track].as_ref());
        }
        None
    },
    _ => None
});
impl HasScenes for Tek {
    fn scenes (&self) -> &Vec<Scene> { &self.scenes }
    fn scenes_mut (&mut self) -> &mut Vec<Scene> { &mut self.scenes }
}
pub trait HasScenes: HasSelection + HasEditor + Send + Sync {
    fn scenes (&self) -> &Vec<Scene>;
    fn scenes_mut (&mut self) -> &mut Vec<Scene>;
    fn scene_longest (&self) -> usize {
        self.scenes().iter().map(|s|s.name.len()).fold(0, usize::max)
    }
    fn scenes_sizes (&self, editing: bool, height: usize, larger: usize,)
        -> impl Iterator<Item = (usize, &Scene, usize, usize)> + Send + Sync
    {
        let mut y = 0;
        let (selected_track, selected_scene) = match self.selected() {
            Selection::Clip(t, s) => (Some(t), Some(s)),
            _ => (None, None)
        };
        self.scenes().iter().enumerate().map(move|(s, scene)|{
            let active = editing && selected_track.is_some() && selected_scene == Some(&s);
            let height = if active { larger } else { height };
            let data   = (s, scene, y, y + height);
            y += height;
            data
        })
    }
    fn scene_default_name (&self) -> Arc<str> {
        format!("Sc{:3>}", self.scenes().len() + 1).into()
    }
    fn scene (&self) -> Option<&Scene> {
        self.selected().scene().and_then(|s|self.scenes().get(s))
    }
    fn scene_mut (&mut self) -> Option<&mut Scene> {
        self.selected().scene().and_then(|s|self.scenes_mut().get_mut(s))
    }
    fn scene_del (&mut self, index: usize) {
        self.selected().scene().and_then(|s|Some(self.scenes_mut().remove(index)));
    }
    fn scene_header <'a> (&'a self) -> BoxThunk<'a, TuiOut> {
        (move||{
            let last_color = Arc::new(RwLock::new(ItemPalette::from(Color::Rgb(0, 0, 0))));
            let selected   = self.selected().scene();
            let iter       = ||self.scenes_sizes(self.is_editing(), 2, 15);
            Map::new(iter, move|(_, scene, y1, y2), i| {
                let h      = (1 + y2 - y1) as u16;
                let name   = format!("🭬{}", &scene.name);
                let color  = scene.color;
                let active = selected == Some(i);
                let mid    = if active { color.light } else { color.base };
                let top    = Some(last_color.read().unwrap().base.rgb);
                let cell   = phat_sel_3(
                    active,
                    Tui::bold(true, name.clone()),
                    Tui::bold(true, name),
                    top,
                    mid.rgb,
                    Color::Rgb(0, 0, 0)
                );
                *last_color.write().unwrap() = color;
                map_south(y1 as u16, h, Push::y(1, Fixed::y(h,
                    Outer(Style::default().fg(TuiTheme::g(0))).enclose(cell))))
            }).boxed()
        }).into()
    }
}
#[derive(Clone, Debug)] pub enum ClipCommand {
    Get(usize, usize),
    Put(usize, usize, Option<Arc<RwLock<MidiClip>>>),
    Enqueue(usize, usize),
    Edit(Option<Arc<RwLock<MidiClip>>>),
    SetLoop(usize, usize, bool),
    SetColor(usize, usize, ItemPalette),
}
edn_command!(ClipCommand: |app: Tek| {
    ("get"     [a: usize ,b: usize]
        Self::Get(a.unwrap(), b.unwrap()))
    ("put"     [a: usize, b: usize, c: Option<Arc<RwLock<MidiClip>>>]
        Self::Put(a.unwrap(), b.unwrap(), c.unwrap()))
    ("enqueue" [a: usize, b: usize]
        Self::Enqueue(a.unwrap(), b.unwrap()))
    ("edit"    [a: Option<Arc<RwLock<MidiClip>>>]
        Self::Edit(a.unwrap()))
    ("loop"    [a: usize, b: usize, c: bool]
        Self::SetLoop(a.unwrap(), b.unwrap(), c.unwrap()))
    ("color"   [a: usize, b: usize]
        Self::SetColor(a.unwrap(), b.unwrap(), ItemPalette::random()))
});
command!(|self: ClipCommand,  app: Tek|match self {
    Self::Get(track, scene) => { todo!() },
    Self::Put(track, scene, clip) => {
        let old = app.scenes[scene].clips[track].clone();
        app.scenes[scene].clips[track] = clip;
        Some(Self::Put(track, scene, old))
    },
    Self::Enqueue(track, scene) => {
        app.tracks[track].player.enqueue_next(app.scenes[scene].clips[track].as_ref());
        None
    },
    _ => None
});
audio!(|self: Tek, client, scope|{
    // Start profiling cycle
    let t0 = self.perf.get_t0();
    // Update transport clock
    self.clock().update_from_scope(scope).unwrap();
    // Collect MIDI input (TODO preallocate)
    let midi_in = self.midi_ins.iter()
        .map(|port|port.port.iter(scope)
            .map(|RawMidi { time, bytes }|(time, LiveEvent::parse(bytes)))
            .collect::<Vec<_>>())
        .collect::<Vec<_>>();
    // Update standalone MIDI sequencer
    if let Some(player) = self.player.as_mut() {
        if Control::Quit == PlayerAudio(
            player,
            &mut self.note_buf,
            &mut self.midi_buf,
        ).process(client, scope) {
            return Control::Quit
        }
    }
    // Update standalone sampler
    if let Some(sampler) = self.sampler.as_mut() {
        if Control::Quit == SamplerAudio(sampler).process(client, scope) {
            return Control::Quit
        }
        //for port in midi_in.iter() {
            //for message in port.iter() {
                //match message {
                    //Ok(M
                //}
            //}
        //}
    }
    // TODO move these to editor and sampler?:
    for port in midi_in.iter() {
        for event in port.iter() {
            match event {
                (time, Ok(LiveEvent::Midi {message, ..})) => match message {
                    MidiMessage::NoteOn {ref key, ..} if let Some(editor) = self.editor.as_ref() => {
                        editor.set_note_point(key.as_int() as usize);
                    },
                    MidiMessage::Controller {controller, value} if let (Some(editor), Some(sampler)) = (
                        self.editor.as_ref(),
                        self.sampler.as_ref(),
                    ) => {
                        // TODO: give sampler its own cursor
                        if let Some(sample) = &sampler.mapped[editor.note_point()] {
                            sample.write().unwrap().handle_cc(*controller, *value)
                        }
                    }
                    _ =>{}
                },
                _ =>{}
            }
        }
    }
    // Update track sequencers
    for track in self.tracks.iter_mut() {
        if PlayerAudio(
            track.player_mut(), &mut self.note_buf, &mut self.midi_buf
        ).process(client, scope) == Control::Quit {
            return Control::Quit
        }
    }
    // End profiling cycle
    self.perf.update(t0, scope);
    Control::Continue
});
fn button <'a> (key: &'a str, label: &'a str) -> impl Content<TuiOut> + 'a {
    Tui::bold(true, Bsp::e(
        Margin::x(1, Tui::fg_bg(TuiTheme::g(0),   TuiTheme::orange(), key)),
        Margin::x(1, Tui::fg_bg(TuiTheme::g(255), TuiTheme::g(96),    label)),
    ))
}
#[derive(Debug, Default)] struct Meter<'a>(pub &'a str, pub f32);
content!(TuiOut: |self: Meter<'a>| col!(
    Field(TuiTheme::g(128).into(), self.0, format!("{:>+9.3}", self.1)),
    Fixed::xy(if self.1 >= 0.0  { 13 }
        else if self.1 >= -1.0 { 12 }
        else if self.1 >= -2.0 { 11 }
        else if self.1 >= -3.0 { 10 }
        else if self.1 >= -4.0 { 9  }
        else if self.1 >= -6.0 { 8  }
        else if self.1 >= -9.0 { 7  }
        else if self.1 >= -12.0 { 6 }
        else if self.1 >= -15.0 { 5 }
        else if self.1 >= -20.0 { 4 }
        else if self.1 >= -25.0 { 3 }
        else if self.1 >= -30.0 { 2 }
        else if self.1 >= -40.0 { 1 }
        else { 0 }, 1, Tui::bg(if self.1 >= 0.0  { Color::Red }
            else if self.1 >= -3.0 { Color::Yellow }
            else { Color::Green }, ()))));
#[derive(Debug, Default)] struct Meters<'a>(pub &'a[f32]);
content!(TuiOut: |self: Meters<'a>| col!(
    format!("L/{:>+9.3}", self.0[0]),
    format!("R/{:>+9.3}", self.0[1])
));
pub struct ClockView<'a> { pub compact: bool, pub clock: &'a Clock }
content!(TuiOut: |self: ClockView<'a>| Outer(Style::default().fg(TuiTheme::g(0))).enclose(row!(
    OutputStats::new(self.compact, self.clock),
    " ",
    PlayPause { compact: false, playing: self.clock.is_rolling() },
    " ",
    BeatStats::new(self.compact, self.clock),
)));
impl<'a> ClockView<'a> {
    pub fn new (compact: bool, clock: &'a Clock) -> Self { Self { compact, clock } }
}
pub struct PlayPause { pub compact: bool, pub playing: bool }
content!(TuiOut: |self: PlayPause| Tui::bg(
    if self.playing{Color::Rgb(0,128,0)}else{Color::Rgb(128,64,0)},
    Either::new(self.compact,
        Thunk::new(||Fixed::x(9, Either::new(self.playing,
            Tui::fg(Color::Rgb(0, 255, 0),   " PLAYING "),
            Tui::fg(Color::Rgb(255, 128, 0), " STOPPED ")))),
        Thunk::new(||Fixed::x(5, Either::new(self.playing,
            Tui::fg(Color::Rgb(0, 255, 0),   Bsp::s(" 🭍🭑🬽 ", " 🭞🭜🭘 ",)),
            Tui::fg(Color::Rgb(255, 128, 0), Bsp::s(" ▗▄▖ ", " ▝▀▘ ",))))))));
pub struct BeatStats { compact: bool, bpm: Arc<str>, beat: Arc<str>, time: Arc<str>, }
content!(TuiOut: |self: BeatStats| Either::new(self.compact,
    row!(FieldV(TuiTheme::g(128).into(), "BPM",  &self.bpm),
         FieldV(TuiTheme::g(128).into(), "Beat", &self.beat),
         FieldV(TuiTheme::g(128).into(), "Time", &self.time),),
    col!(Bsp::e(Tui::fg(TuiTheme::g(255), &self.bpm), " BPM"),
         Bsp::e("Beat ", Tui::fg(TuiTheme::g(255), &self.beat)),
         Bsp::e("Time ", Tui::fg(TuiTheme::g(255), &self.time)))));
impl BeatStats {
    fn new (compact: bool, clock: &Clock) -> Self {
        let bpm = format!("{:.3}", clock.timebase.bpm.get()).into();
        let (beat, time) = if let Some(started) = clock.started.read().unwrap().as_ref() {
            let now = clock.global.usec.get() - started.usec.get();
            (
                clock.timebase.format_beats_1(clock.timebase.usecs_to_pulse(now)).into(),
                format!("{:.3}s", now/1000000.).into()
            )
        } else {
            ("-.-.--".to_string().into(), "-.---s".to_string().into())
        };
        Self { compact, bpm, beat, time }
    }
}
pub struct OutputStats { compact: bool, sample_rate: Arc<str>, buffer_size: Arc<str>, latency: Arc<str>, }
content!(TuiOut: |self: OutputStats| Either::new(self.compact,
    row!(FieldV(TuiTheme::g(128).into(), "SR",  &self.sample_rate),
         FieldV(TuiTheme::g(128).into(), "Buf", &self.buffer_size),
         FieldV(TuiTheme::g(128).into(), "Lat", &self.latency)),
    col!(Bsp::e(Tui::fg(TuiTheme::g(255), format!("{}", self.sample_rate)), " sample rate"),
         Bsp::e(Tui::fg(TuiTheme::g(255), format!("{}", self.buffer_size)), " sample buffer"),
         Bsp::e(Tui::fg(TuiTheme::g(255), format!("{:.3}ms", self.latency)), " latency"))));
impl OutputStats {
    fn new (compact: bool, clock: &Clock) -> Self {
        let rate  = clock.timebase.sr.get();
        let chunk = clock.chunk.load(Relaxed);
        let sr = if compact {format!("{:.1}kHz", rate / 1000.)} else {format!("{:.0}Hz", rate)};
        Self {
            compact,
            sample_rate: sr.into(),
            buffer_size: format!("{chunk}").into(),
            latency:     format!("{:.1}ms", chunk as f64 / rate * 1000.).into(),
        }
    }
}
#[cfg(test)] fn test_tek () {
    use clap::CommandFactory;
    TekCli::command().debug_assert();
}
