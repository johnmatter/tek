use crate::*;
use KeyCode::Char;
use std::fs::File;
use symphonia::{
    core::{
        formats::Packet,
        codecs::{Decoder, CODEC_TYPE_NULL},
        errors::Error,
        io::MediaSourceStream,
        probe::Hint,
        audio::SampleBuffer,
    },
    default::get_codecs,
};

pub mod sample;
pub(crate) use self::sample::*;
pub use self::sample::Sample;

pub mod voice;
pub(crate) use self::voice::*;
pub use self::voice::Voice;

pub mod sampler_control;
pub(crate) use self::sampler_control::*;

pub mod sampler_audio;
pub(crate) use self::sampler_audio::*;

pub mod sampler_keys;
pub(crate) use self::sampler_keys::*;

pub mod sample_import;
pub(crate) use self::sample_import::*;

/// The sampler plugin plays sounds.
#[derive(Debug)]
pub struct Sampler {
    pub jack:        Arc<RwLock<JackClient>>,
    pub name:        String,
    pub mapped:      [Option<Arc<RwLock<Sample>>>;128],
    pub recording:   Option<(usize, Sample)>,
    pub unmapped:    Vec<Arc<RwLock<Sample>>>,
    pub voices:      Arc<RwLock<Vec<Voice>>>,
    pub midi_in:     Port<MidiIn>,
    pub audio_ins:   Vec<Port<AudioIn>>,
    pub input_meter: Vec<f32>,
    pub audio_outs:  Vec<Port<AudioOut>>,
    pub buffer:      Vec<Vec<f32>>,
    pub output_gain: f32
}
impl Sampler {
    pub fn new (jack: &Arc<RwLock<JackClient>>, name: &str) -> Usually<Self> {
        Ok(Self {
            midi_in: jack.midi_in(&format!("M/{name}"))?,
            audio_ins:   vec![
                jack.audio_in(&format!("L/{name}"))?,
                jack.audio_in(&format!("R/{name}"))?
            ],
            input_meter: vec![0.0;2],
            audio_outs:  vec![
                jack.audio_out(&format!("{name}/L"))?,
                jack.audio_out(&format!("{name}/R"))?,
            ],
            jack:        jack.clone(),
            name:        name.into(),
            mapped:      [const { None };128],
            unmapped:    vec![],
            voices:      Arc::new(RwLock::new(vec![])),
            buffer:      vec![vec![0.0;16384];2],
            output_gain: 0.5,
            recording:   None,
        })
    }
    pub fn cancel_recording (&mut self) {
        self.recording = None;
    }
    pub fn begin_recording (&mut self, index: usize) {
        self.recording = Some(
            (index, Sample::new("(new)", 0, 0, vec![vec![];self.audio_ins.len()]))
        );
    }
    pub fn finish_recording (&mut self) -> Option<Arc<RwLock<Sample>>> {
        let recording = self.recording.take();
        if let Some((index, sample)) = recording {
            let old = self.mapped[index].clone();
            self.mapped[index] = Some(Arc::new(RwLock::new(sample)));
            old
        } else {
            None
        }
    }
    pub fn record_chunk (&mut self, chunks: &[&[f32]]) {
        if let Some((_, sample)) = &mut self.recording {
            if chunks.len() != sample.channels.len() {
                panic!()
            }
            for (chunk, channel) in chunks.iter().zip(sample.channels.iter_mut()) {
                channel.extend_from_slice(chunk)
            }
            sample.end += chunks[0].len();
        }
    }
}
pub struct SamplerTui {
    pub state:   Sampler,
    pub cursor:  (usize, usize),
    pub editing: Option<Arc<RwLock<Sample>>>,
    pub mode:    Option<SamplerMode>,
    /// Size of actual notes area
    pub size:    Measure<Tui>,
    /// Lowest note displayed
    pub note_lo: AtomicUsize,
    pub note_pt: AtomicUsize,
    color:       ItemPalette
}
impl SamplerTui {
    /// Immutable reference to sample at cursor.
    pub fn sample (&self) -> Option<&Arc<RwLock<Sample>>> {
        for (i, sample) in self.state.mapped.iter().enumerate() {
            if i == self.cursor.0 {
                return sample.as_ref()
            }
        }
        for (i, sample) in self.state.unmapped.iter().enumerate() {
            if i + self.state.mapped.len() == self.cursor.0 {
                return Some(sample)
            }
        }
        None
    }
}
from_jack!(|jack|SamplerTui{
    Self {
        cursor:  (0, 0),
        editing: None,
        mode:    None,
        size:    Measure::new(),
        note_lo: 36.into(),
        note_pt: 36.into(),
        color:   ItemPalette::from(Color::Rgb(64, 128, 32)),
        state:   Sampler::new(jack, "sampler")?,
    }
});
render!(<Tui>|self: SamplerTui|{
    let keys_width  = 5;
    let keys        = move||SamplerKeys(self);
    let fg          = self.color.base.rgb;
    let bg          = self.color.darkest.rgb;
    let border      = Fill::wh(Outer(Style::default().fg(fg).bg(bg)));
    let with_border = |x|lay!([border, Fill::wh(&x)]);
    let with_size   = |x|lay!([self.size, x]);
    Tui::bg(bg, Fill::wh(with_border(Bsp::s(
        Tui::fg(self.color.light.rgb, Tui::bold(true, "Sampler")),
        with_size(Tui::shrink_y(1, Bsp::e(
            Fixed::w(keys_width, keys()),
            Fill::wh(render(|to: &mut TuiOutput|Ok({
                let x           = to.area.x();
                let bg_base     = self.color.darkest.rgb;
                let bg_selected = self.color.darker.rgb;
                let style_empty = Style::default().fg(self.color.base.rgb);
                let style_full  = Style::default().fg(self.color.lighter.rgb);
                let note_hi     = self.note_hi();
                let note_pt     = self.note_point();
                for y in 0..self.size.h() {
                    let note  = note_hi - y as usize;
                    let bg    = if note == note_pt { bg_selected } else { bg_base };
                    let style = Some(style_empty.bg(bg));
                    to.blit(&" (no sample) ", x, to.area.y() + y as u16, style)
                }
            })))
        ))),
    ))))
});
impl NoteRange for SamplerTui {
    fn note_lo (&self) -> &AtomicUsize { &self.note_lo }
    fn note_axis (&self) -> &AtomicUsize { &self.size.y  }
}
impl NotePoint for SamplerTui {
    fn note_len (&self) -> usize {0/*TODO*/}
    fn set_note_len (&self, x: usize) {}
    fn note_point (&self) -> usize { self.note_pt.load(Relaxed) }
    fn set_note_point (&self, x: usize) { self.note_pt.store(x, Relaxed); }
}

pub enum SamplerMode {
    // Load sample from path
    Import(usize, FileBrowser),
}
