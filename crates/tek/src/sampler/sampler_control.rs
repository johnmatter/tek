use crate::*;
use KeyCode::Char;

handle!(<Tui>|self:SamplerTui,input|SamplerCommand::execute_with_state(self, input));

pub enum SamplerCommand {
    Import(FileBrowserCommand),
    SelectNote(usize),
    SelectField(usize),
    SetName(String),
    SetNote(u7, Option<Arc<RwLock<Sample>>>),
    SetGain(f32),
    NoteOn(u7, u7),
    NoteOff(u7),
    Record(u7),
}

input_to_command!(SamplerCommand: <Tui>|state: SamplerTui, input|match state.mode {
    Some(SamplerMode::Import(..)) => Self::Import(
        FileBrowserCommand::input_to_command(state, input)?
    ),
    _ => match input.event() {
        // load sample
        key_pat!(Shift-Char('L')) => {
            Self::Import(FileBrowserCommand::Begin)
        },
        key_pat!(KeyCode::Up) => {
            Self::SelectNote(state.note_point().overflowing_add(1).0.min(127))
        },
        key_pat!(KeyCode::Down) => {
            Self::SelectNote(state.note_point().overflowing_sub(1).0.min(127))
        },
        _ => return None
    }
        //key_pat!(KeyCode::Char('p')) => if let Some(sample) = self.sample() {
            //voices.write().unwrap().push(Sample::play(sample, 0, &100.into()));
        //},
        //key_pat!(KeyCode::Char('a')) => {
            //let sample = Arc::new(RwLock::new(Sample::new("", 0, 0, vec![])));
            //self.mode = None;//Some(Exit::boxed(AddSampleModal::new(&sample, &voices)?));
            //unmapped.push(sample);
        //},
        //key_pat!(KeyCode::Char('r')) => if let Some(sample) = self.sample() {
            //self.mode = None;//Some(Exit::boxed(AddSampleModal::new(&sample, &voices)?));
        //},
        //key_pat!(KeyCode::Enter) => if let Some(sample) = self.sample() {
            //self.editing = Some(sample.clone());
        //},
        //_ => {
            //return Ok(None)
        //}
    //}
});
command!(|self:SamplerCommand,state:SamplerTui|match self {
    Self::Import(FileBrowserCommand::Begin) => {
        let voices = &state.state.voices;
        let sample = Arc::new(RwLock::new(Sample::new("", 0, 0, vec![])));
        state.mode = Some(SamplerMode::Import(0, FileBrowser::new(None)?));
        None
    },
    Self::SelectNote(index) => {
        let old = state.note_point();
        state.set_note_point(index);
        Some(Self::SelectNote(old))
    },
    Self::Record(index) => {
        let old = state.state.mapped.get(&index).cloned();
        
        Some(Self::SetNote(index, old))
    },
    _ => todo!()
});
