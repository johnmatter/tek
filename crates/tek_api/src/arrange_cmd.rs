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
    Swap(usize, usize),
    SetSize(usize),
    SetZoom(usize),
}

#[derive(Clone)]
pub enum ArrangementTrackCommand {
    Add,
    Delete(usize),
    RandomColor,
    Stop,
    Swap(usize, usize),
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
            Self::Scene(command) => { return Ok(command.execute(state)?.map(Self::Scene)) },
            Self::Track(command) => { return Ok(command.execute(state)?.map(Self::Track)) },
            Self::Clip(command)  => { return Ok(command.execute(state)?.map(Self::Clip)) },
            _ => todo!()
        }
        Ok(None)
    }
}

impl Command<Arrangement> for ArrangementSceneCommand {
    fn execute (self, state: &mut Arrangement) -> Perhaps<Self> {
        match self {
            Self::Delete(index) => { state.scene_del(index); },
            _ => todo!()
        }
        Ok(None)
    }
}

impl Command<Arrangement> for ArrangementTrackCommand {
    fn execute (self, state: &mut Arrangement) -> Perhaps<Self> {
        match self {
            Self::Delete(index) => { state.track_del(index); },
            _ => todo!()
        }
        Ok(None)
    }
}

impl Command<Arrangement> for ArrangementClipCommand {
    fn execute (self, state: &mut Arrangement) -> Perhaps<Self> {
        match self {
            _ => todo!()
        }
        Ok(None)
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
    //pub fn zoom_in (&mut self) {
        //if let ArrangementEditorMode::Vertical(factor) = self.mode {
            //self.mode = ArrangementEditorMode::Vertical(factor + 1)
        //}
    //}
    //pub fn zoom_out (&mut self) {
        //if let ArrangementEditorMode::Vertical(factor) = self.mode {
            //self.mode = ArrangementEditorMode::Vertical(factor.saturating_sub(1))
        //}
    //}
    //pub fn move_back (&mut self) {
        //match self.selected {
            //ArrangementEditorFocus::Scene(s) => {
                //if s > 0 {
                    //self.scenes.swap(s, s - 1);
                    //self.selected = ArrangementEditorFocus::Scene(s - 1);
                //}
            //},
            //ArrangementEditorFocus::Track(t) => {
                //if t > 0 {
                    //self.tracks.swap(t, t - 1);
                    //self.selected = ArrangementEditorFocus::Track(t - 1);
                    //// FIXME: also swap clip order in scenes
                //}
            //},
            //_ => todo!("arrangement: move forward")
        //}
    //}
    //pub fn move_forward (&mut self) {
        //match self.selected {
            //ArrangementEditorFocus::Scene(s) => {
                //if s < self.scenes.len().saturating_sub(1) {
                    //self.scenes.swap(s, s + 1);
                    //self.selected = ArrangementEditorFocus::Scene(s + 1);
                //}
            //},
            //ArrangementEditorFocus::Track(t) => {
                //if t < self.tracks.len().saturating_sub(1) {
                    //self.tracks.swap(t, t + 1);
                    //self.selected = ArrangementEditorFocus::Track(t + 1);
                    //// FIXME: also swap clip order in scenes
                //}
            //},
            //_ => todo!("arrangement: move forward")
        //}
    //}
