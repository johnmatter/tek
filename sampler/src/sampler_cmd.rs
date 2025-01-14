use crate::*;

//handle!(TuiIn: |self: SamplerTui, input|SamplerTuiCommand::execute_with_state(self, input.event()));

#[derive(Clone, Debug)] pub enum SamplerTuiCommand {
    Import(FileBrowserCommand),
    Select(usize),
    Sample(SamplerCommand),
}
impl EdnCommand<SamplerTui> for SamplerTuiCommand {
    fn from_edn <'a> (state: &SamplerTui, head: &EdnItem<&str>, tail: &'a [EdnItem<&str>]) -> Option<Self> {
        todo!()
    }
}

#[derive(Clone, Debug)] pub enum SamplerCommand {
    RecordBegin(u7),
    RecordCancel,
    RecordFinish,
    SetSample(u7, Option<Arc<RwLock<Sample>>>),
    SetStart(u7, usize),
    SetGain(f32),
    NoteOn(u7, u7),
    NoteOff(u7),
}
impl EdnCommand<Sampler> for SamplerCommand {
    fn from_edn <'a> (state: &Sampler, head: &EdnItem<&str>, tail: &'a [EdnItem<&str>]) -> Option<Self> {
        todo!()
    }
}

input_to_command!(FileBrowserCommand: |state:SamplerTui, input: Event|match input {
    _ => return None
});

command!(|self:FileBrowserCommand,state:SamplerTui|match self {
    _ => todo!()
});

//input_to_command!(SamplerTuiCommand: |state: SamplerTui, input: Event|match state.mode{
    //Some(SamplerMode::Import(..)) => Self::Import(
        //FileBrowserCommand::input_to_command(state, input)?
    //),
    //_ => match input {
        //// load sample
        //kpat!(Shift-Char('L')) => Self::Import(FileBrowserCommand::Begin),
        //kpat!(KeyCode::Up)     => Self::Select(state.note_point().overflowing_add(1).0.min(127)),
        //kpat!(KeyCode::Down)   => Self::Select(state.note_point().overflowing_sub(1).0.min(127)),
        //_ => return None
    //}
//});

command!(|self: SamplerTuiCommand, state: SamplerTui|match self {
    Self::Import(FileBrowserCommand::Begin) => {
        let voices = &state.state.voices;
        let sample = Arc::new(RwLock::new(Sample::new("", 0, 0, vec![])));
        state.mode = Some(SamplerMode::Import(0, FileBrowser::new(None)?));
        None
    },
    Self::Select(index) => {
        let old = state.note_point();
        state.set_note_point(index);
        Some(Self::Select(old))
    },
    Self::Sample(cmd) => cmd.execute(&mut state.state)?.map(Self::Sample),
    _ => todo!()
});

command!(|self: SamplerCommand, state: Sampler|match self {
    Self::SetSample(index, sample) => {
        let i = index.as_int() as usize;
        let old = state.mapped[i].clone();
        state.mapped[i] = sample;
        Some(Self::SetSample(index, old))
    },
    Self::RecordBegin(index) => {
        state.begin_recording(index.as_int() as usize);
        None
    },
    Self::RecordCancel => {
        state.cancel_recording();
        None
    },
    Self::RecordFinish => {
        state.finish_recording();
        None
    },
    _ => todo!()
});
