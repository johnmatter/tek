use crate::*;
use super::*;
use std::fs::File;
use symphonia::core::codecs::CODEC_TYPE_NULL;
use symphonia::core::errors::Error;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::probe::Hint;
use symphonia::core::audio::SampleBuffer;
use symphonia::default::get_codecs;

impl TryFrom<&Arc<RwLock<JackClient>>> for SamplerTui {
    type Error = Box<dyn std::error::Error>;
    fn try_from (jack: &Arc<RwLock<JackClient>>) -> Usually<Self> {
        let midi_in = jack.read().unwrap().client().register_port("in", MidiIn::default())?;
        let audio_outs = vec![
            jack.read().unwrap().client().register_port("outL", AudioOut::default())?,
            jack.read().unwrap().client().register_port("outR", AudioOut::default())?,
        ];
        Ok(Self {
            focus:   SamplerFocus::_TODO,
            cursor:  (0, 0),
            editing: None,
            modal:   Default::default(),
            state: Sampler {
                jack:        jack.clone(),
                name:        "Sampler".into(),
                mapped:      BTreeMap::new(),
                unmapped:    vec![],
                voices:      Arc::new(RwLock::new(vec![])),
                buffer:      vec![vec![0.0;16384];2],
                output_gain: 0.5,
                midi_in,
                audio_outs,
            },
        })
    }
}

pub struct SamplerTui {
    pub focus:   SamplerFocus,
    pub state:   Sampler,
    pub cursor:  (usize, usize),
    pub editing: Option<Arc<RwLock<Sample>>>,
    pub modal:   Arc<Mutex<Option<Box<dyn Exit + Send>>>>,
}

/// Sections that may be focused
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SamplerFocus {
    _TODO
}

audio!(|self: SamplerTui, _client, _scope|Control::Continue);
render!(|self: SamplerTui|{
    Tui::fill_xy(lay!([

        Tui::fill_xy(render(|to|{ // border
            let [x, y, w, h] = to.area();
            let green = Some(Style::default().fg(Color::Green));
            to.blit(&"🭚", x, y, green);
            to.blit(&"🭥", x + w.saturating_sub(1), y, green);
            to.blit(&"🬿", x, y + h.saturating_sub(1), green);
            to.blit(&"🭊", x + w.saturating_sub(1), y + h.saturating_sub(1), green);
            Ok(())
        })),

        col!([
            "",
            row!([
                " ", Tui::bold(true, "Sampler."), " Voices: ",
                &format!("{}", self.state.voices.read().unwrap().len()),
            ]),
            " ",
            Tui::either(self.state.unmapped.len() > 0,
                col!((index, sample) in self.state.unmapped.iter().enumerate() =>
                    { &format!("| Unmapped #{index}") }), " · No unmapped samples."),
            " ",
            Tui::either(self.state.mapped.len() > 0,
                col!((index, sample) in self.state.unmapped.iter().enumerate() =>
                    { &format!("| Mapped #{index}") }), " · No mapped samples."),
        ])

            //render(|to|{
                //let [x, y, w, h] = to.area();
                //let style = Style::default().gray();
                //let voice = self.state.voices.read().unwrap().len();
                //let title = format!(" {} ({voice} voice(s) playing now)", self.state.name);
                //to.blit(&title, x+1, y, Some(style.white().bold().not_dim()));

                //let mut width = title.len() + 2;
                //let mut y1 = 1;
                //let mut j = 0;
                //for (note, sample) in self.state.mapped.iter()
                    //.map(|(note, sample)|(Some(note), sample))
                    //.chain(self.state.unmapped.iter().map(|sample|(None, sample)))
                //{
                    //if y1 >= h {
                        //break
                    //}
                    //let active = j == self.cursor.0;
                    //width = width.max(
                        //draw_sample(to, x, y + y1, note, &*sample.read().unwrap(), active)?
                    //);
                    //y1 = y1 + 1;
                    //j = j + 1;
                //}
                //let h = ((2 + y1) as u16).min(h);
                ////Ok(Some([x, y, (width as u16).min(to.area().w()), h]))
                //Ok(())
            //}),
        //])

    ]))
});

impl SamplerTui {
    /// Immutable reference to sample at cursor.
    pub fn sample (&self) -> Option<&Arc<RwLock<Sample>>> {
        for (i, sample) in self.state.mapped.values().enumerate() {
            if i == self.cursor.0 {
                return Some(sample)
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

pub struct AddSampleModal {
    exited:  bool,
    dir:     PathBuf,
    subdirs: Vec<OsString>,
    files:   Vec<OsString>,
    cursor:  usize,
    offset:  usize,
    sample:  Arc<RwLock<Sample>>,
    voices:  Arc<RwLock<Vec<Voice>>>,
    _search: Option<String>,
}

impl Exit for AddSampleModal {
    fn exited (&self) -> bool {
        self.exited
    }
    fn exit (&mut self) {
        self.exited = true
    }
}

impl AddSampleModal {
    pub fn new (
        sample: &Arc<RwLock<Sample>>,
        voices: &Arc<RwLock<Vec<Voice>>>
    ) -> Usually<Self> {
        let dir = std::env::current_dir()?;
        let (subdirs, files) = scan(&dir)?;
        Ok(Self {
            exited: false,
            dir,
            subdirs,
            files,
            cursor: 0,
            offset: 0,
            sample: sample.clone(),
            voices: voices.clone(),
            _search: None
        })
    }
    fn rescan (&mut self) -> Usually<()> {
        scan(&self.dir).map(|(subdirs, files)|{
            self.subdirs = subdirs;
            self.files = files;
        })
    }
    fn prev (&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }
    fn next (&mut self) {
        self.cursor = self.cursor + 1;
    }
    fn try_preview (&mut self) -> Usually<()> {
        if let Some(path) = self.cursor_file() {
            if let Ok(sample) = Sample::from_file(&path) {
                *self.sample.write().unwrap() = sample;
                self.voices.write().unwrap().push(
                    Sample::play(&self.sample, 0, &u7::from(100u8))
                );
            }
            //load_sample(&path)?;
            //let src = std::fs::File::open(&path)?;
            //let mss = MediaSourceStream::new(Box::new(src), Default::default());
            //let mut hint = Hint::new();
            //if let Some(ext) = path.extension() {
                //hint.with_extension(&ext.to_string_lossy());
            //}
            //let meta_opts: MetadataOptions = Default::default();
            //let fmt_opts: FormatOptions = Default::default();
            //if let Ok(mut probed) =  symphonia::default::get_probe()
                //.format(&hint, mss, &fmt_opts, &meta_opts)
            //{
                //panic!("{:?}", probed.format.metadata());
            //};
        }
        Ok(())
    }
    fn cursor_dir (&self) -> Option<PathBuf> {
        if self.cursor < self.subdirs.len() {
            Some(self.dir.join(&self.subdirs[self.cursor]))
        } else {
            None
        }
    }
    fn cursor_file (&self) -> Option<PathBuf> {
        if self.cursor < self.subdirs.len() {
            return None
        }
        let index = self.cursor.saturating_sub(self.subdirs.len());
        if index < self.files.len() {
            Some(self.dir.join(&self.files[index]))
        } else {
            None
        }
    }
    fn pick (&mut self) -> Usually<bool> {
        if self.cursor == 0 {
            if let Some(parent) = self.dir.parent() {
                self.dir = parent.into();
                self.rescan()?;
                self.cursor = 0;
                return Ok(false)
            }
        }
        if let Some(dir) = self.cursor_dir() {
            self.dir = dir;
            self.rescan()?;
            self.cursor = 0;
            return Ok(false)
        }
        if let Some(path) = self.cursor_file() {
            let (end, channels) = read_sample_data(&path.to_string_lossy())?;
            let mut sample = self.sample.write().unwrap();
            sample.name = path.file_name().unwrap().to_string_lossy().into();
            sample.end = end;
            sample.channels = channels;
            return Ok(true)
        }
        return Ok(false)
    }
}

fn read_sample_data (_: &str) -> Usually<(usize, Vec<Vec<f32>>)> {
    todo!();
}

handle!(<Tui>|self:SamplerTui,from|{
    let cursor   = &mut self.cursor;
    let unmapped = &mut self.state.unmapped;
    let mapped   = &self.state.mapped;
    let voices   = &self.state.voices;
    match from.event() {
        key_pat!(KeyCode::Up) => cursor.0 = if cursor.0 == 0 {
            mapped.len() + unmapped.len() - 1
        } else {
            cursor.0 - 1
        },
        key_pat!(KeyCode::Down) => {
            cursor.0 = (cursor.0 + 1) % (mapped.len() + unmapped.len());
        },
        key_pat!(KeyCode::Char('p')) => if let Some(sample) = self.sample() {
            voices.write().unwrap().push(Sample::play(sample, 0, &100.into()));
        },
        key_pat!(KeyCode::Char('a')) => {
            let sample = Arc::new(RwLock::new(Sample::new("", 0, 0, vec![])));
            *self.modal.lock().unwrap() = Some(Exit::boxed(AddSampleModal::new(&sample, &voices)?));
            unmapped.push(sample);
        },
        key_pat!(KeyCode::Char('r')) => if let Some(sample) = self.sample() {
            *self.modal.lock().unwrap() = Some(Exit::boxed(AddSampleModal::new(&sample, &voices)?));
        },
        key_pat!(KeyCode::Enter) => if let Some(sample) = self.sample() {
            self.editing = Some(sample.clone());
        },
        _ => {
            return Ok(None)
        }
    }
    Ok(Some(true))
});

fn scan (dir: &PathBuf) -> Usually<(Vec<OsString>, Vec<OsString>)> {
    let (mut subdirs, mut files) = std::fs::read_dir(dir)?
        .fold((vec!["..".into()], vec![]), |(mut subdirs, mut files), entry|{
            let entry = entry.expect("failed to read drectory entry");
            let meta = entry.metadata().expect("failed to read entry metadata");
            if meta.is_file() {
                files.push(entry.file_name());
            } else if meta.is_dir() {
                subdirs.push(entry.file_name());
            }
            (subdirs, files)
        });
    subdirs.sort();
    files.sort();
    Ok((subdirs, files))
}

impl Sample {
    fn from_file (path: &PathBuf) -> Usually<Self> {
        let mut sample = Self::default();
        sample.name = path.file_name().unwrap().to_string_lossy().into();
        // Use file extension if present
        let mut hint = Hint::new();
        if let Some(ext) = path.extension() {
            hint.with_extension(&ext.to_string_lossy());
        }
        let probed = symphonia::default::get_probe().format(
            &hint,
            MediaSourceStream::new(
                Box::new(File::open(path)?),
                Default::default(),
            ),
            &Default::default(),
            &Default::default()
        )?;
        let mut format = probed.format;
        let mut decoder = get_codecs().make(
            &format.tracks().iter()
                .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
                .expect("no tracks found")
                .codec_params,
            &Default::default()
        )?;
        loop {
            match format.next_packet() {
                Ok(packet) => {
                    // Decode a packet
                    let decoded = match decoder.decode(&packet) {
                        Ok(decoded) => decoded,
                        Err(err) => { return Err(err.into()); }
                    };
                    // Determine sample rate
                    let spec = *decoded.spec();
                    if let Some(rate) = sample.rate {
                        if rate != spec.rate as usize {
                            panic!("sample rate changed");
                        }
                    } else {
                        sample.rate = Some(spec.rate as usize);
                    }
                    // Determine channel count
                    while sample.channels.len() < spec.channels.count() {
                        sample.channels.push(vec![]);
                    }
                    // Load sample
                    let mut samples = SampleBuffer::new(
                        decoded.frames() as u64,
                        spec
                    );
                    if samples.capacity() > 0 {
                        samples.copy_interleaved_ref(decoded);
                        for frame in samples.samples().chunks(spec.channels.count()) {
                            for (chan, frame) in frame.iter().enumerate() {
                                sample.channels[chan].push(*frame)
                            }
                        }
                    }
                },
                Err(Error::IoError(_)) => break decoder.last_decoded(),
                Err(err) => return Err(err.into()),
            };
        };
        sample.end = sample.channels.iter().fold(0, |l, c|l + c.len());
        Ok(sample)
    }
}

fn draw_sample (
    to: &mut TuiOutput, x: u16, y: u16, note: Option<&u7>, sample: &Sample, focus: bool
) -> Usually<usize> {
    let style = if focus { Style::default().green() } else { Style::default() };
    if focus {
        to.blit(&"🬴", x+1, y, Some(style.bold()));
    }
    let label1 = format!("{:3} {:12}",
        note.map(|n|n.to_string()).unwrap_or(String::default()),
        sample.name);
    let label2 = format!("{:>6} {:>6}  +0.0",
        sample.start,
        sample.end);
    to.blit(&label1, x+2, y, Some(style.bold()));
    to.blit(&label2, x+3+label1.len()as u16, y, Some(style));
    Ok(label1.len() + label2.len() + 4)
}

impl Render<Tui> for AddSampleModal {
    fn min_size (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        todo!()
        //Align::Center(()).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        todo!()
        //let area = to.area();
        //to.make_dim();
        //let area = center_box(
            //area,
            //64.max(area.w().saturating_sub(8)),
            //20.max(area.w().saturating_sub(8)),
        //);
        //to.fill_fg(area, Color::Reset);
        //to.fill_bg(area, Nord::bg_lo(true, true));
        //to.fill_char(area, ' ');
        //to.blit(&format!("{}", &self.dir.to_string_lossy()), area.x()+2, area.y()+1, Some(Style::default().bold()))?;
        //to.blit(&"Select sample:", area.x()+2, area.y()+2, Some(Style::default().bold()))?;
        //for (i, (is_dir, name)) in self.subdirs.iter()
            //.map(|path|(true, path))
            //.chain(self.files.iter().map(|path|(false, path)))
            //.enumerate()
            //.skip(self.offset)
        //{
            //if i >= area.h() as usize - 4 {
                //break
            //}
            //let t = if is_dir { "" } else { "" };
            //let line = format!("{t} {}", name.to_string_lossy());
            //let line = &line[..line.len().min(area.w() as usize - 4)];
            //to.blit(&line, area.x() + 2, area.y() + 3 + i as u16, Some(if i == self.cursor {
                //Style::default().green()
            //} else {
                //Style::default().white()
            //}))?;
        //}
        //Lozenge(Style::default()).draw(to)
    }
}

//impl Handle<Tui> for AddSampleModal {
    //fn handle (&mut self, from: &TuiInput) -> Perhaps<bool> {
        //if from.handle_keymap(self, KEYMAP_ADD_SAMPLE)? {
            //return Ok(Some(true))
        //}
        //Ok(Some(true))
    //}
//}

//pub const KEYMAP_ADD_SAMPLE: &'static [KeyBinding<AddSampleModal>] = keymap!(AddSampleModal {
    //[Esc,   NONE, "sampler/add/close", "close help dialog",       |modal: &mut AddSampleModal|{
        //modal.exit();
        //Ok(true)
    //}],
    //[Up,    NONE, "sampler/add/prev",  "select previous entry",   |modal: &mut AddSampleModal|{
        //modal.prev();
        //Ok(true)
    //}],
    //[Down,  NONE, "sampler/add/next",  "select next entry",       |modal: &mut AddSampleModal|{
        //modal.next();
        //Ok(true)
    //}],
    //[Enter, NONE, "sampler/add/enter", "activate selected entry", |modal: &mut AddSampleModal|{
        //if modal.pick()? {
            //modal.exit();
        //}
        //Ok(true)
    //}],
    //[Char('p'), NONE, "sampler/add/preview", "preview selected entry", |modal: &mut AddSampleModal|{
        //modal.try_preview()?;
        //Ok(true)
    //}]
//});
