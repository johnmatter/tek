mod handle;
mod jack;
mod render;
pub use self::handle::*;
pub use self::jack::*;
pub use self::render::*;
use crate::prelude::*;

pub const ACTIONS: [(&'static str, &'static str);2] = [
    ("Enter",   "Play sample"),
    ("Ins/Del", "Add/remove sample"),
];

pub struct Sampler {
    exited:          Arc<AtomicBool>,
    jack:            Jack<Notifications>,
    samples:         Arc<Mutex<Vec<Sample>>>,
    selected_sample: usize,
    selected_column: usize,
}

impl Sampler {
    pub fn new () -> Result<Self, Box<dyn Error>> {
        let exited = Arc::new(AtomicBool::new(false));
        let (client, status) = Client::new(
            "blinkenlive-sampler",
            ClientOptions::NO_START_SERVER
        )?;
        let samples = vec![
            Sample::new("Kick", &client, 1, 35)?,
            Sample::new("Snare", &client, 1, 38)?,
        ];
        let samples = Arc::new(Mutex::new(samples));
        let input = client.register_port("trigger", ::jack::MidiIn::default())?;
        let handler: BoxedProcessHandler = Box::new({
            let exited = exited.clone();
            let samples = samples.clone();
            Box::new(move |_: &Client, scope: &ProcessScope| -> Control {
                if exited.fetch_and(true, Ordering::Relaxed) {
                    return Control::Quit
                }
                let mut samples = samples.lock().unwrap();
                for event in input.iter(scope) {
                    let len = 3.min(event.bytes.len());
                    let mut data = [0; 3];
                    data[..len].copy_from_slice(&event.bytes[..len]);
                    if (data[0] >> 4) == 0b1001 { // note on
                        let channel  = data[0] & 0b00001111;
                        let note     = data[1];
                        let velocity = data[2];
                        for sample in samples.iter_mut() {
                            if /*sample.trigger.0 == channel &&*/ sample.trigger.1 == note {
                                sample.play(velocity);
                            }
                        }
                    }
                    for sample in samples.iter_mut() {
                        if let Some(playing) = sample.playing {
                            for (index, value) in sample.port.as_mut_slice(scope).iter_mut().enumerate() {
                                *value = *sample.data[0].get(playing + index).unwrap_or(&0f32);
                            }
                            if playing + scope.n_frames() as usize > sample.data[0].len() {
                                sample.playing = None
                            } else {
                                sample.playing = Some(playing + scope.n_frames() as usize)
                            }
                        }
                    }
                }
                Control::Continue
            })
        });
        Ok(Self {
            exited,
            selected_sample: 0,
            selected_column: 0,
            samples,
            jack: client.activate_async(
                self::jack::Notifications,
                ClosureProcessHandler::new(handler)
            )?,
        })
    }
}

pub struct Sample {
    port:     Port<AudioOut>,
    name:     String,
    rate:     u32,
    gain:     f64,
    channels: u8,
    data:     Vec<Vec<f32>>,
    trigger:  (u8, u8),
    playing:  Option<usize>,
}

impl Sample {

    pub fn new (name: &str, client: &Client, channel: u8, note: u8) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            port:     client.register_port(name, ::jack::AudioOut::default())?,
            name:     name.into(),
            rate:     44100,
            channels: 1,
            gain:     0.0,
            data:     vec![vec![1.0, 0.0, 0.0, 0.0]],
            trigger:  (channel, note),
            playing:  None
        })
    }

    fn play (&mut self, velocity: u8) {
        self.playing = Some(0)
    }

}

impl Exitable for Sampler {
    fn exit (&mut self) {
        self.exited.store(true, Ordering::Relaxed)
    }
    fn exited (&self) -> bool {
        self.exited.fetch_and(true, Ordering::Relaxed)
    }
}
