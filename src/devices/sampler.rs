//! Sampler (currently 16bit WAVs at system rate; TODO convert/resample)

use crate::{core::*, view::*, model::MODAL};

/// The sampler plugin plays sounds.
pub struct Sampler {
    pub name:        String,
    pub cursor:      (usize, usize),
    pub editing:     Option<Arc<RwLock<Sample>>>,
    pub mapped:      BTreeMap<u7, Arc<RwLock<Sample>>>,
    pub unmapped:    Vec<Arc<RwLock<Sample>>>,
    pub voices:      Vec<Voice>,
    pub ports:       JackPorts,
    pub buffer:      Vec<Vec<f32>>,
    pub output_gain: f32
}

render!(Sampler |self, buf, area| {
    let Rect { x, y, height, .. } = area;
    let style = Style::default().gray();
    let title = format!(" {} ({})", self.name, self.voices.len());
    title.blit(buf, x+1, y, Some(style.white().bold().not_dim()))?;
    let mut width = title.len() + 2;
    let mut y1 = 1;
    let mut j = 0;
    for (note, sample) in self.mapped.iter()
        .map(|(note, sample)|(Some(note), sample))
        .chain(self.unmapped.iter().map(|sample|(None, sample)))
    {
        if y1 >= height {
            break
        }
        let active = j == self.cursor.0;
        width = width.max(draw_sample(buf, x, y + y1, note, &*sample.read().unwrap(), active)?);
        y1 = y1 + 1;
        j = j + 1;
    }
    let height = ((2 + y1) as u16).min(height);
    Ok(Rect { x, y, width: (width as u16).min(area.width), height })
});

fn draw_sample (
    buf: &mut Buffer, x: u16, y: u16, note: Option<&u7>, sample: &Sample, focus: bool
) -> Usually<usize> {
    let style = if focus { Style::default().green() } else { Style::default() };
    if focus {
        "🬴".blit(buf, x+1, y, Some(style.bold()))?;
    }
    let label1 = format!("{:3} {:12}",
        note.map(|n|n.to_string()).unwrap_or(String::default()),
        sample.name);
    let label2 = format!("{:>6} {:>6}  +0.0",
        sample.start,
        sample.end);
    label1.blit(buf, x+2, y, Some(style.bold()))?;
    label2.blit(buf, x+3+label1.len()as u16, y, Some(style))?;
    Ok(label1.len() + label2.len() + 4)
}

handle!(Sampler |self, event| handle_keymap(self, event, KEYMAP_SAMPLER));

/// Key bindings for sampler device.
pub const KEYMAP_SAMPLER: &'static [KeyBinding<Sampler>] = keymap!(Sampler {
    [Up, NONE, "cursor_up", "move cursor up", |state: &mut Sampler| {
        state.cursor.0 = if state.cursor.0 == 0 {
            state.mapped.len() + state.unmapped.len() - 1
        } else {
            state.cursor.0 - 1
        };
        Ok(true)
    }],
    [Down, NONE, "cursor_down", "move cursor down", |state: &mut Sampler| {
        state.cursor.0 = (state.cursor.0 + 1) % (state.mapped.len() + state.unmapped.len());
        Ok(true)
    }],
    [Char('t'), NONE, "sample_play", "play current sample",  |state: &mut Sampler| {
        if let Some(sample) = state.sample() {
            state.voices.push(Sample::play(sample, 0, &100.into()))
        }
        Ok(true)
    }],
    [Char('a'), NONE, "sample_add", "add a new sample", |state: &mut Sampler| {
        let sample = Sample::new("", 0, 0, vec![]);
        *MODAL.lock().unwrap() = Some(Exit::boxed(AddSampleModal::new(&sample)?));
        state.unmapped.push(sample);
        Ok(true)
    }],
    [Char('r'), NONE, "sample_replace", "replace selected sample", |state: &mut Sampler| {
        if let Some(sample) = state.sample() {
            *MODAL.lock().unwrap() = Some(Exit::boxed(AddSampleModal::new(&sample)?));
        }
        Ok(true)
    }],
    [Enter, NONE, "sample_edit", "edit selected sample", |state: &mut Sampler| {
        if let Some(sample) = state.sample() {
            state.editing = Some(sample.clone());
        }
        Ok(true)
    }],
});

process!(Sampler = Sampler::process);

impl Sampler {
    pub fn new (name: &str, mapped: Option<BTreeMap<u7, Arc<RwLock<Sample>>>>) -> Usually<JackDevice> {
        Jack::new(name)?
            .midi_in("midi")
            .audio_in("recL")
            .audio_in("recR")
            .audio_out("outL")
            .audio_out("outR")
            .run(|ports|Box::new(Self {
                name:     name.into(),
                cursor:   (0, 0),
                editing:  None,
                mapped:   mapped.unwrap_or_else(||BTreeMap::new()),
                unmapped: vec![],
                voices:   vec![],
                ports,
                buffer:   vec![vec![0.0;16384];2],
                output_gain: 0.5,
            }))
    }

    /// Immutable reference to sample at cursor.
    pub fn sample (&self) -> Option<&Arc<RwLock<Sample>>> {
        for (i, sample) in self.mapped.values().enumerate() {
            if i == self.cursor.0 {
                return Some(sample)
            }
        }
        for (i, sample) in self.unmapped.iter().enumerate() {
            if i + self.mapped.len() == self.cursor.0 {
                return Some(sample)
            }
        }
        None
    }

    pub fn process (&mut self, _: &Client, scope: &ProcessScope) -> Control {
        self.process_midi_in(scope);
        self.clear_output_buffer();
        self.process_audio_out(scope);
        self.write_output_buffer(scope);
        Control::Continue
    }

    /// Create [Voice]s from [Sample]s in response to MIDI input.
    fn process_midi_in (&mut self, scope: &ProcessScope) {
        for RawMidi { time, bytes } in self.ports.midi_ins.get("midi").unwrap().iter(scope) {
            if let LiveEvent::Midi { message, .. } = LiveEvent::parse(bytes).unwrap() {
                if let MidiMessage::NoteOn { ref key, ref vel } = message {
                    if let Some(sample) = self.mapped.get(key) {
                        self.voices.push(Sample::play(sample, time as usize, vel));
                    }
                }
            }
        }
    }

    /// Zero the output buffer.
    fn clear_output_buffer (&mut self) {
        for buffer in self.buffer.iter_mut() {
            buffer.fill(0.0);
        }
    }

    /// Mix all currently playing samples into the output.
    fn process_audio_out (&mut self, scope: &ProcessScope) {
        let channel_count = self.buffer.len();
        self.voices.retain_mut(|voice|{
            for index in 0..scope.n_frames() as usize {
                if let Some(frame) = voice.next() {
                    for (channel, sample) in frame.iter().enumerate() {
                        // Averaging mixer:
                        //self.buffer[channel % channel_count][index] = (
                            //(self.buffer[channel % channel_count][index] + sample * self.output_gain) / 2.0
                        //);
                        self.buffer[channel % channel_count][index] +=
                            sample * self.output_gain;
                    }
                } else {
                    return false
                }
            }
            return true
        });
    }

    /// Write output buffer to output ports.
    fn write_output_buffer (&mut self, scope: &ProcessScope) {
        for (i, port) in self.ports.audio_outs.values_mut().enumerate() {
            let buffer = &self.buffer[i];
            for (i, value) in port.as_mut_slice(scope).iter_mut().enumerate() {
                *value = *buffer.get(i).unwrap_or(&0.0);
            }
        }
    }
}

/// Load sample from WAV and assign to MIDI note.
#[macro_export] macro_rules! sample {
    ($note:expr, $name:expr, $src:expr) => {{
        let (end, data) = read_sample_data($src)?;
        (
            u7::from_int_lossy($note).into(),
            Sample::new($name, 0, end, data).into()
        )
    }};
}

/// Read WAV from file
pub fn read_sample_data (src: &str) -> Usually<(usize, Vec<Vec<f32>>)> {
    let mut channels: Vec<wavers::Samples<f32>> = vec![];
    for channel in wavers::Wav::from_path(src)?.channels() {
        channels.push(channel);
    }
    let mut end = 0;
    let mut data: Vec<Vec<f32>> = vec![];
    for samples in channels.iter() {
        let channel = Vec::from(samples.as_ref());
        end = end.max(channel.len());
        data.push(channel);
    }
    Ok((end, data))
}

/// A sound sample.
pub struct Sample {
    pub name:     String,
    pub start:    usize,
    pub end:      usize,
    pub channels: Vec<Vec<f32>>,
}

impl Sample {
    pub fn new (
        name: &str, start: usize, end: usize, channels: Vec<Vec<f32>>
    ) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(Self { name: name.to_string(), start, end, channels }))
    }
    pub fn play (sample: &Arc<RwLock<Self>>, after: usize, velocity: &u7) -> Voice {
        Voice {
            sample: sample.clone(),
            after,
            position: sample.read().unwrap().start,
            velocity: velocity.as_int() as f32 / 127.0
        }
    }
}

/// A currently playing instance of a sample.
pub struct Voice {
    pub sample:   Arc<RwLock<Sample>>,
    pub after:    usize,
    pub position: usize,
    pub velocity: f32,
}

impl Iterator for Voice {
    type Item = [f32;2];
    fn next (&mut self) -> Option<Self::Item> {
        if self.after > 0 {
            self.after = self.after - 1;
            return Some([0.0, 0.0])
        }
        let sample = self.sample.read().unwrap();
        if self.position < sample.end {
            let position = self.position;
            self.position = self.position + 1;
            return Some([
                sample.channels[0][position] * self.velocity,
                sample.channels[0][position] * self.velocity,
            ])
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
    search:  Option<String>,
}

exit!(AddSampleModal);

render!(AddSampleModal |self,buf,area|{
    make_dim(buf);
    let area = center_box(area, 64, 20);
    fill_fg(buf, area, Color::Reset);
    fill_bg(buf, area, Nord::bg_lo(true, true));
    fill_char(buf, area, ' ');
    format!("{}", &self.dir.to_string_lossy())
        .blit(buf, area.x+2, area.y+1, Some(Style::default().bold()))?;
    "Select sample:"
        .blit(buf, area.x+2, area.y+2, Some(Style::default().bold()))?;
    for (i, (is_dir, name)) in self.subdirs.iter()
        .map(|path|(true, path))
        .chain(self.files.iter().map(|path|(false, path)))
        .enumerate()
        .skip(self.offset)
    {
        let t = if is_dir { "" } else { "" };
        format!("{t} {}", name.to_string_lossy())
            .blit(buf, area.x + 2, area.y + 3 + i as u16, Some(if i == self.cursor {
                Style::default().green()
            } else {
                Style::default().white()
            }))?;
    }
    Lozenge(Style::default()).draw(buf, area)
});

handle!(AddSampleModal |self,e|{
    if handle_keymap(self, e, KEYMAP_ADD_SAMPLE)? {
        return Ok(true)
    }
    Ok(true)
});

impl AddSampleModal {
    fn new (sample: &Arc<RwLock<Sample>>) -> Usually<Self> {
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
            search: None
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
    fn pick (&mut self) -> Usually<bool> {
        if self.cursor == 0 {
            if let Some(parent) = self.dir.parent() {
                self.dir = parent.into();
                self.rescan()?;
                self.cursor = 0;
                return Ok(false)
            }
        }
        if self.cursor < self.subdirs.len() {
            self.dir = self.dir.join(&self.subdirs[self.cursor]);
            self.rescan()?;
            self.cursor = 0;
            return Ok(false)
        }
        if (self.cursor - self.subdirs.len()) < self.files.len() {
            let file = &self.files[self.cursor - self.subdirs.len()];
            let path = self.dir.join(file);
            let (end, channels) = read_sample_data(&path.to_string_lossy())?;
            let mut sample = self.sample.write().unwrap();
            sample.name = file.to_string_lossy().into();
            sample.end = end;
            sample.channels = channels;
            return Ok(true)
        }
        return Ok(false)
    }
}

pub const KEYMAP_ADD_SAMPLE: &'static [KeyBinding<AddSampleModal>] = keymap!(AddSampleModal {
    [Esc,   NONE, "add_sample_close", "close help dialog",       |modal: &mut AddSampleModal|{
        modal.exit();
        Ok(true)
    }],
    [Up,    NONE, "add_sample_prev",  "select previous entry",   |modal: &mut AddSampleModal|{
        modal.prev();
        Ok(true)
    }],
    [Down,  NONE, "add_sample_next",  "select next entry",       |modal: &mut AddSampleModal|{
        modal.next();
        Ok(true)
    }],
    [Enter, NONE, "add_sample_enter", "activate selected entry", |modal: &mut AddSampleModal|{
        if modal.pick()? {
            modal.exit();
        }
        Ok(true)
    }],
});

fn scan (dir: &PathBuf) -> Usually<(Vec<OsString>, Vec<OsString>)> {
    Ok(read_dir(dir)?.fold(
        (vec!["..".into()], vec![]),
        |(mut subdirs, mut files), entry|{
            let entry = entry.expect("failed to read drectory entry");
            let meta = entry.metadata().expect("failed to read entry metadata");
            if meta.is_file() {
                files.push(entry.file_name());
            } else if meta.is_dir() {
                subdirs.push(entry.file_name());
            }
            (subdirs, files)
        }))
}
