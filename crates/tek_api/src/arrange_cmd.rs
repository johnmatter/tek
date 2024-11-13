use crate::*;

#[derive(Clone)]
pub enum ArrangerCommand {
    Clear,
    Export,
    Import,
    StopAll,
    Scene(ArrangerSceneCommand),
    Track(ArrangerTrackCommand),
    Clip(ArrangerClipCommand),
}

#[derive(Clone)]
pub enum ArrangerSceneCommand {
    Add,
    Delete(usize),
    RandomColor,
    Play(usize),
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum ArrangerTrackCommand {
    Add,
    Delete(usize),
    RandomColor,
    Stop,
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum ArrangerClipCommand {
    Play,
    Get(usize, usize),
    Set(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
    SetLoop(bool),
    RandomColor,
}

impl Command<ArrangerModel> for ArrangerCommand {
    fn execute (self, state: &mut ArrangerModel) -> Perhaps<Self> {
        match self {
            Self::Scene(command) => { return Ok(command.execute(state)?.map(Self::Scene)) },
            Self::Track(command) => { return Ok(command.execute(state)?.map(Self::Track)) },
            Self::Clip(command)  => { return Ok(command.execute(state)?.map(Self::Clip)) },
            _ => todo!()
        }
        Ok(None)
    }
}

impl Command<ArrangerModel> for ArrangerSceneCommand {
    fn execute (self, state: &mut ArrangerModel) -> Perhaps<Self> {
        match self {
            Self::Delete(index) => { state.scene_del(index); },
            _ => todo!()
        }
        Ok(None)
    }
}

impl Command<ArrangerModel> for ArrangerTrackCommand {
    fn execute (self, state: &mut ArrangerModel) -> Perhaps<Self> {
        match self {
            Self::Delete(index) => { state.track_del(index); },
            _ => todo!()
        }
        Ok(None)
    }
}

impl Command<ArrangerModel> for ArrangerClipCommand {
    fn execute (self, state: &mut ArrangerModel) -> Perhaps<Self> {
        match self {
            _ => todo!()
        }
        Ok(None)
    }
}

//impl Command<ArrangerModel> for ArrangerSceneCommand {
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
    //pub fn zoom_in (&mut self) {
        //if let ArrangerEditorMode::Vertical(factor) = self.mode {
            //self.mode = ArrangerEditorMode::Vertical(factor + 1)
        //}
    //}
    //pub fn zoom_out (&mut self) {
        //if let ArrangerEditorMode::Vertical(factor) = self.mode {
            //self.mode = ArrangerEditorMode::Vertical(factor.saturating_sub(1))
        //}
    //}
    //pub fn move_back (&mut self) {
        //match self.selected {
            //ArrangerEditorFocus::Scene(s) => {
                //if s > 0 {
                    //self.scenes.swap(s, s - 1);
                    //self.selected = ArrangerEditorFocus::Scene(s - 1);
                //}
            //},
            //ArrangerEditorFocus::Track(t) => {
                //if t > 0 {
                    //self.tracks.swap(t, t - 1);
                    //self.selected = ArrangerEditorFocus::Track(t - 1);
                    //// FIXME: also swap clip order in scenes
                //}
            //},
            //_ => todo!("arrangement: move forward")
        //}
    //}
    //pub fn move_forward (&mut self) {
        //match self.selected {
            //ArrangerEditorFocus::Scene(s) => {
                //if s < self.scenes.len().saturating_sub(1) {
                    //self.scenes.swap(s, s + 1);
                    //self.selected = ArrangerEditorFocus::Scene(s + 1);
                //}
            //},
            //ArrangerEditorFocus::Track(t) => {
                //if t < self.tracks.len().saturating_sub(1) {
                    //self.tracks.swap(t, t + 1);
                    //self.selected = ArrangerEditorFocus::Track(t + 1);
                    //// FIXME: also swap clip order in scenes
                //}
            //},
            //_ => todo!("arrangement: move forward")
        //}
    //}
