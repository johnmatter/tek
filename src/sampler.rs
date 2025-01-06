mod sample;          pub use self::sample::*;
mod sample_import;   pub use self::sample_import::*;
mod sample_list;     pub use self::sample_list::*;
mod sample_viewer;   pub use self::sample_viewer::*;
mod sampler_audio;   pub use self::sampler_audio::*;
mod sampler_command; pub use self::sampler_command::*;
mod sampler_status;  pub use self::sampler_status::*;
mod sampler_tui;     pub use self::sampler_tui::*;
mod voice;           pub use self::voice::*;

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


/// The sampler plugin plays sounds.
#[derive(Debug)]
pub struct Sampler {
    pub jack:        Arc<RwLock<JackConnection>>,
    pub name:        String,
    pub mapped:      [Option<Arc<RwLock<Sample>>>;128],
    pub recording:   Option<(usize, Arc<RwLock<Sample>>)>,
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
    pub fn new (
        jack:       &Arc<RwLock<JackConnection>>,
        name:       impl AsRef<str>,
        midi_from:  &[impl AsRef<str>],
        audio_from: &[&[impl AsRef<str>];2],
        audio_to:   &[&[impl AsRef<str>];2],
    ) -> Usually<Self> {
        let name = name.as_ref();
        Ok(Self {
            midi_in: jack.midi_in(&format!("M/{name}"), midi_from)?,
            audio_ins: vec![
                jack.audio_in(&format!("L/{name}"), audio_from[0])?,
                jack.audio_in(&format!("R/{name}"), audio_from[1])?
            ],
            input_meter: vec![0.0;2],
            audio_outs: vec![
                jack.audio_out(&format!("{name}/L"), audio_to[0])?,
                jack.audio_out(&format!("{name}/R"), audio_to[1])?,
            ],
            jack:        jack.clone(),
            name:        name.into(),
            mapped:      [const { None };128],
            unmapped:    vec![],
            voices:      Arc::new(RwLock::new(vec![])),
            buffer:      vec![vec![0.0;16384];2],
            output_gain: 1.,
            recording:   None,
        })
    }
    pub fn cancel_recording (&mut self) {
        self.recording = None;
    }
    pub fn begin_recording (&mut self, index: usize) {
        self.recording = Some((
            index,
            Arc::new(RwLock::new(Sample::new("Sample", 0, 0, vec![vec![];self.audio_ins.len()])))
        ));
    }
    pub fn finish_recording (&mut self) -> Option<Arc<RwLock<Sample>>> {
        let recording = self.recording.take();
        if let Some((index, sample)) = recording {
            let old = self.mapped[index].clone();
            self.mapped[index] = Some(sample);
            old
        } else {
            None
        }
    }
}

from_edn!("sampler" => |jack: &Arc<RwLock<JackConnection>>, args| -> crate::Sampler {
    let mut name = String::new();
    let mut dir  = String::new();
    let mut samples = BTreeMap::new();
    edn!(edn in args {
        Edn::Map(map) => {
            if let Some(Edn::Str(n)) = map.get(&Edn::Key(":name")) {
                name = String::from(*n);
            }
            if let Some(Edn::Str(n)) = map.get(&Edn::Key(":dir")) {
                dir = String::from(*n);
            }
        },
        Edn::List(args) => match args.first() {
            Some(Edn::Symbol("sample")) => {
                let (midi, sample) = MidiSample::from_edn((jack, &dir), &args[1..])?;
                if let Some(midi) = midi {
                    samples.insert(midi, sample);
                } else {
                    panic!("sample without midi binding: {}", sample.read().unwrap().name);
                }
            },
            _ => panic!("unexpected in sampler {name}: {args:?}")
        },
        _ => panic!("unexpected in sampler {name}: {edn:?}")
    });
    Self::new(jack, &name)
});

type MidiSample = (Option<u7>, Arc<RwLock<crate::Sample>>);

from_edn!("sample" => |(_jack, dir): (&Arc<RwLock<JackConnection>>, &str), args| -> MidiSample {
    let mut name = String::new();
    let mut file = String::new();
    let mut midi = None;
    let mut start = 0usize;
    edn!(edn in args {
        Edn::Map(map) => {
            if let Some(Edn::Str(n)) = map.get(&Edn::Key(":name")) {
                name = String::from(*n);
            }
            if let Some(Edn::Str(f)) = map.get(&Edn::Key(":file")) {
                file = String::from(*f);
            }
            if let Some(Edn::Int(i)) = map.get(&Edn::Key(":start")) {
                start = *i as usize;
            }
            if let Some(Edn::Int(m)) = map.get(&Edn::Key(":midi")) {
                midi = Some(u7::from(*m as u8));
            }
        },
        _ => panic!("unexpected in sample {name}"),
    });
    let (end, data) = Sample::read_data(&format!("{dir}/{file}"))?;
    Ok((midi, Arc::new(RwLock::new(crate::Sample {
        name,
        start,
        end,
        channels: data,
        rate: None,
        gain: 1.0
    }))))
});
