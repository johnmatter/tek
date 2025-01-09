mod sample;          pub use self::sample::*;
mod sample_import;   pub use self::sample_import::*;
mod sample_list;     pub use self::sample_list::*;
mod sample_viewer;   pub use self::sample_viewer::*;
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
    pub midi_in:     JackPort<MidiIn>,
    pub audio_ins:   Vec<JackPort<AudioIn>>,
    pub input_meter: Vec<f32>,
    pub audio_outs:  Vec<JackPort<AudioOut>>,
    pub buffer:      Vec<Vec<f32>>,
    pub output_gain: f32
}
impl Sampler {
    pub fn new (
        jack:       &Arc<RwLock<JackConnection>>,
        name:       impl AsRef<str>,
        midi_from:  &[PortConnection],
        audio_from: &[&[PortConnection];2],
        audio_to:   &[&[PortConnection];2],
    ) -> Usually<Self> {
        let name = name.as_ref();
        Ok(Self {
            midi_in: JackPort::<MidiIn>::new(jack, format!("M/{name}"), midi_from)?,
            audio_ins: vec![
                JackPort::<AudioIn>::new(jack, &format!("L/{name}"), audio_from[0])?,
                JackPort::<AudioIn>::new(jack, &format!("R/{name}"), audio_from[1])?,
            ],
            input_meter: vec![0.0;2],
            audio_outs: vec![
                JackPort::<AudioOut>::new(jack, &format!("{name}/L"), audio_to[0])?,
                JackPort::<AudioOut>::new(jack, &format!("{name}/R"), audio_to[1])?,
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

audio!(|self: SamplerTui, client, scope|{
    SamplerAudio(&mut self.state).process(client, scope)
});

pub struct SamplerAudio<'a>(pub &'a mut Sampler);

audio!(|self: SamplerAudio<'a>, _client, scope|{
    self.0.process_midi_in(scope);
    self.0.clear_output_buffer();
    self.0.process_audio_out(scope);
    self.0.write_output_buffer(scope);
    self.0.process_audio_in(scope);
    Control::Continue
});

impl Sampler {

    pub fn process_audio_in (&mut self, scope: &ProcessScope) {
        let Sampler { audio_ins, input_meter, recording, .. } = self;
        if audio_ins.len() != input_meter.len() {
            *input_meter = vec![0.0;audio_ins.len()];
        }
        if let Some((_, sample)) = recording {
            let mut sample = sample.write().unwrap();
            if sample.channels.len() != audio_ins.len() {
                panic!("channel count mismatch");
            }
            let iterator = audio_ins.iter().zip(input_meter).zip(sample.channels.iter_mut());
            let mut length = 0;
            for ((input, meter), channel) in iterator {
                let slice = input.port.as_slice(scope);
                length = length.max(slice.len());
                let total: f32 = slice.iter().map(|x|x.abs()).sum();
                let count = slice.len() as f32;
                *meter = 10. * (total / count).log10();
                channel.extend_from_slice(slice);
            }
            sample.end += length;
        } else {
            for (input, meter) in audio_ins.iter().zip(input_meter) {
                let slice = input.port.as_slice(scope);
                let total: f32 = slice.iter().map(|x|x.abs()).sum();
                let count = slice.len() as f32;
                *meter = 10. * (total / count).log10();
            }
        }
    }

    /// Create [Voice]s from [Sample]s in response to MIDI input.
    pub fn process_midi_in (&mut self, scope: &ProcessScope) {
        let Sampler { midi_in, mapped, voices, .. } = self;
        for RawMidi { time, bytes } in midi_in.port.iter(scope) {
            if let LiveEvent::Midi { message, .. } = LiveEvent::parse(bytes).unwrap() {
                match message {
                    MidiMessage::NoteOn { ref key, ref vel } => {
                        if let Some(ref sample) = mapped[key.as_int() as usize] {
                            voices.write().unwrap().push(Sample::play(sample, time as usize, vel));
                        }
                    },
                    MidiMessage::Controller { controller, value } => {
                        // TODO
                    }
                    _ => {}
                }
            }
        }
    }

    /// Zero the output buffer.
    pub fn clear_output_buffer (&mut self) {
        for buffer in self.buffer.iter_mut() {
            buffer.fill(0.0);
        }
    }

    /// Mix all currently playing samples into the output.
    pub fn process_audio_out (&mut self, scope: &ProcessScope) {
        let Sampler { ref mut buffer, voices, output_gain, .. } = self;
        let channel_count = buffer.len();
        voices.write().unwrap().retain_mut(|voice|{
            for index in 0..scope.n_frames() as usize {
                if let Some(frame) = voice.next() {
                    for (channel, sample) in frame.iter().enumerate() {
                        // Averaging mixer:
                        //self.buffer[channel % channel_count][index] = (
                            //(self.buffer[channel % channel_count][index] + sample * self.output_gain) / 2.0
                        //);
                        buffer[channel % channel_count][index] += sample * *output_gain;
                    }
                } else {
                    return false
                }
            }
            true
        });
    }

    /// Write output buffer to output ports.
    pub fn write_output_buffer (&mut self, scope: &ProcessScope) {
        let Sampler { ref mut audio_outs, buffer, .. } = self;
        for (i, port) in audio_outs.iter_mut().enumerate() {
            let buffer = &buffer[i];
            for (i, value) in port.port.as_mut_slice(scope).iter_mut().enumerate() {
                *value = *buffer.get(i).unwrap_or(&0.0);
            }
        }
    }

}

///////////////////////////////////////////////////////////////////////////////////////////////////

type MidiSample = (Option<u7>, Arc<RwLock<crate::Sample>>);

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
