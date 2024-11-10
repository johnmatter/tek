use crate::*;

#[derive(Clone)]
pub enum ArrangementCommand {
    Clear,
    Export,
    Import,
    StopAll,
    Scene(ArrangementSceneCommand),
    Track(ArrangementTrackCommand),
    Clip(ArrangementClipCommand),
}

#[derive(Clone)]
pub enum ArrangementSceneCommand {
    Add,
    Delete(usize),
    RandomColor,
    Play(usize),
    Swap(usize),
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum ArrangementTrackCommand {
    Add,
    Delete(usize),
    RandomColor,
    Stop,
    Swap(usize),
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum ArrangementClipCommand {
    Play,
    Get(usize, usize),
    Set(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
    SetLoop(bool),
    RandomColor,
}

impl Command<Arrangement> for ArrangementCommand {
    fn execute (self, state: &mut Arrangement) -> Perhaps<Self> {
        match self {
            Self::Clear   => todo!(),
            Self::Export  => todo!(),
            Self::Import  => todo!(),
            Self::StopAll => todo!(),
            Self::Scene(command) => { return Ok(command.execute(state)?.map(Self::Scene)) },
            Self::Track(command) => { return Ok(command.execute(state)?.map(Self::Track)) },
            Self::Clip(command)  => { return Ok(command.execute(state)?.map(Self::Clip)) },
        }
        return Ok(None)
    }
}

impl Command<Arrangement> for ArrangementSceneCommand {
    fn execute (self, state: &mut Arrangement) -> Perhaps<Self> {
        todo!()
    }
}

impl Command<Arrangement> for ArrangementTrackCommand {
    fn execute (self, state: &mut Arrangement) -> Perhaps<Self> {
        todo!()
    }
}

impl Command<Arrangement> for ArrangementClipCommand {
    fn execute (self, state: &mut Arrangement) -> Perhaps<Self> {
        todo!()
    }
}

//impl Command<Arrangement> for ArrangementSceneCommand {
//}
            //Edit(phrase)   => { state.state.phrase = phrase.clone() },
            //ToggleViewMode => { state.state.mode.to_next(); },
            //Delete         => { state.state.delete(); },
            //Activate       => { state.state.activate(); },
            //ZoomIn         => { state.state.zoom_in(); },
            //ZoomOut        => { state.state.zoom_out(); },
            //MoveBack       => { state.state.move_back(); },
            //MoveForward    => { state.state.move_forward(); },
            //RandomColor    => { state.state.randomize_color(); },
            //Put            => { state.state.phrase_put(); },
            //Get            => { state.state.phrase_get(); },
            //AddScene       => { state.state.scene_add(None, None)?; },
            //AddTrack       => { state.state.track_add(None, None)?; },
            //ToggleLoop     => { state.state.toggle_loop() },
