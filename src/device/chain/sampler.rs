use crate::prelude::*;

pub struct Voice {
    sample:   Arc<Sample>,
    position: usize,
}
impl Voice {
    fn chunk (&mut self, frames: usize) -> Vec<Vec<f32>> {
        let mut chunk = vec![];
        for channel in self.sample.channels.iter() {
            chunk.push(channel[self.position..self.position+frames].into());
        };
        self.position = self.position + frames;
        chunk
    }
}

pub struct Sample {
    name:     String,
    start:    usize,
    end:      usize,
    channels: Vec<Vec<f32>>,
}
impl Sample {
    fn new (name: &str) -> Arc<Self> {
        Arc::new(Self { name: name.to_string(), start: 0, end: 0, channels: vec![] })
    }
    fn play (self: &Arc<Self>) -> Voice {
        Voice { sample: self.clone(), position: self.start }
    }
}

pub struct Sampler {
    name:       String,
    cursor:     (usize, usize),
    samples:    BTreeMap<u7, Arc<Sample>>,
    voices:     Vec<Voice>,
    midi_in:    Port<MidiIn>,
    audio_ins:  Vec<Port<AudioIn>>,
    audio_outs: Vec<Port<AudioOut>>,
}

impl Sampler {
    pub fn new (name: &str) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        let (client, _) = Client::new(name, ClientOptions::NO_START_SERVER)?;
        DynamicDevice::new(render, handle, Self::process, Self {
            name: name.into(),
            cursor: (0, 0),
            samples: BTreeMap::from([
                (u7::from_int_lossy(35), Sample {
                    name: "Kick 1".into(),
                    start: 0,
                    end:   100000,
                    channels: vec![],
                }.into()),
                (u7::from_int_lossy(36).into(), Sample {
                    name: "Kick 2".into(),
                    start: 0,
                    end:   100000,
                    channels: vec![],
                }.into()),
                (u7::from_int_lossy(38).into(), Sample {
                    name: "Snare 1".into(),
                    start: 0,
                    end:   100000,
                    channels: vec![],
                }.into()),
                (u7::from_int_lossy(40).into(), Sample {
                    name: "Snare 2".into(),
                    start: 50000,
                    end:   100000,
                    channels: vec![],
                }.into()),
                (u7::from_int_lossy(42).into(), Sample {
                    name:  "HH Closed".into(),
                    start: 0,
                    end:   50000,
                    channels: vec![],
                }.into()),
                (u7::from_int_lossy(46).into(), Sample {
                    name:   "HH Open".into(),
                    start: 0,
                    end:   25000,
                    channels: vec![]
                }.into()),
            ]),
            voices: vec![],
            midi_in: client.register_port("midi", ::jack::MidiIn::default())?,
            audio_ins:  vec![
                client.register_port("recL", ::jack::AudioIn::default())?,
                client.register_port("recR", ::jack::AudioIn::default())?,
            ],
            audio_outs: vec![
                client.register_port("outL", ::jack::AudioOut::default())?,
                client.register_port("outR", ::jack::AudioOut::default())?,
            ],
        }).activate(client)
    }

    pub fn process (&mut self, _: &Client, scope:  &ProcessScope) -> Control {
        // emit currently playing voices
        // process midi in
        // add new voices
        // emit new voices starting from midi event frames

        //for event in self.midi_in.iter(scope) {
            //let len = 3.min(event.bytes.len());
            //let mut data = [0; 3];
            //data[..len].copy_from_slice(&event.bytes[..len]);
            //if (data[0] >> 4) == 0b1001 { // note on
                //let channel  = data[0] & 0b00001111;
                //let note     = data[1];
                //let velocity = data[2];
                //for sample in self.samples.iter_mut() {
                    //if sample.trigger.0 == channel && sample.trigger.1 == note {
                        //sample.play(velocity);
                    //}
                //}
            //}
            //for sample in self.samples.iter_mut() {
                //if let Some(playing) = sample.playing {
                    //for (index, value) in sample.port.as_mut_slice(scope).iter_mut().enumerate() {
                        //*value = *sample.data[0].get(playing + index).unwrap_or(&0f32);
                    //}
                    //if playing + scope.n_frames() as usize > sample.data[0].len() {
                        //sample.playing = None
                    //} else {
                        //sample.playing = Some(playing + scope.n_frames() as usize)
                    //}
                //}
            //}
        //}
        Control::Continue
    }

    fn load_sample (&mut self, _path: &str) {}
}

impl PortList for Sampler {
    fn midi_ins (&self) -> Usually<Vec<String>> {
        Ok(vec![self.midi_in.name()?])
    }
    fn audio_ins (&self) -> Usually<Vec<String>> {
        let mut ports = vec![];
        for port in self.audio_ins.iter() {
            ports.push(port.name()?);
        }
        Ok(ports)
    }
    fn audio_outs (&self) -> Usually<Vec<String>> {
        let mut ports = vec![];
        for port in self.audio_outs.iter() {
            ports.push(port.name()?);
        }
        Ok(ports)
    }
}

pub fn render (state: &Sampler, buf: &mut Buffer, Rect { x, y, height, .. }: Rect)
    -> Usually<Rect>
{
    let width = 40;
    let style = Style::default().gray();
    format!(" {}", state.name).blit(buf, x+1, y, Some(style.white().bold()));
    for (i, (note, sample)) in state.samples.iter().enumerate() {
        let style = if i == state.cursor.0 {
            Style::default().green()
        } else {
            Style::default()
        };
        let i = i as u16;
        let y1 = y+1+i;
        if y1 >= y + height {
            break
        }
        if i as usize == state.cursor.0 {
            "⯈".blit(buf, x+1, y1, Some(style.bold()));
        }
        let label1 = format!("{note:3}  {:10}", sample.name);
        let label2 = format!("{:>7} {:>7}", sample.start, sample.end);
        label1.blit(buf, x+2, y1, Some(style.bold()));
        label2.blit(buf, x+3+label1.len()as u16, y1, Some(style));
    }
    Ok(Rect { x, y, width, height })
}

//fn render_table (
    //state:  &mut Sampler,
    //stdout: &mut Stdout,
    //offset: (u16, u16),
//) -> Result<(), Box<dyn Error>> {
    //let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    //stdout.queue(move_to(0, 3))?.queue(
        //Print(" Name     Rate     Trigger      Route")
    //)?;
    //for (i, sample) in state.samples.lock().unwrap().iter().enumerate() {
        //let row = 4 + i as u16;
        //for (j, (column, field)) in [
            //(0,  format!(" {:7} ",    sample.name)),
            //(9,  format!(" {:.1}Hz ", sample.rate)),
            //(18, format!(" MIDI C{} {} ", sample.trigger.0, sample.trigger.1)),
            //(33, format!(" {:.1}dB -> Output ", sample.gain)),
            //(50, format!(" {} ", sample.playing.unwrap_or(0))),
        //].into_iter().enumerate() {
            //stdout.queue(move_to(column, row))?;
            //if state.selected_sample == i && state.selected_column == j {
                //stdout.queue(PrintStyledContent(field.to_string().bold().reverse()))?;
            //} else {
                //stdout.queue(PrintStyledContent(field.to_string().bold()))?;
            //}
        //}
    //}
    //Ok(())
//}

//fn render_meters (
    //state:  &mut Sampler,
    //stdout: &mut Stdout,
    //offset: (u16, u16),
//) -> Result<(), Box<dyn Error>> {
    //let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    //for (i, sample) in state.samples.lock().iter().enumerate() {
        //let row = 4 + i as u16;
        //stdout.queue(move_to(32, row))?.queue(
            //PrintStyledContent("▁".green())
        //)?;
    //}
    //Ok(())
//}

pub fn handle (state: &mut Sampler, event: &AppEvent) -> Usually<bool> {
    Ok(handle_keymap(state, event, KEYMAP)?)
}
pub const KEYMAP: &'static [KeyBinding<Sampler>] = keymap!(Sampler {
    [Up,    NONE, "cursor_up",   "move cursor up",   cursor_up],
    [Down,  NONE, "cursor_down", "move cursor down", cursor_down],
    [Enter, NONE, "enter",       "activate",         enter],
});
fn cursor_up (state: &mut Sampler) -> Usually<bool> {
    state.cursor.0 = if state.cursor.0 == 0 {
        state.samples.len() - 1
    } else {
        state.cursor.0 - 1
    };
    Ok(true)
}
fn cursor_down (state: &mut Sampler) -> Usually<bool> {
    state.cursor.0 = (state.cursor.0 + 1) % state.samples.len();
    Ok(true)
}
fn enter (state: &mut Sampler) -> Usually<bool> {
    Ok(true)
}
