use crate::*;

#[derive(Debug)]
pub struct ArrangerModel {
    /// State of the JACK transport.
    transport: TransportModel,
    /// Collection of phrases.
    phrases:   Vec<Arc<RwLock<Phrase>>>,
    /// Collection of tracks.
    tracks:    Vec<ArrangerTrack>,
    /// Collection of scenes.
    scenes:    Vec<ArrangerScene>,
    /// Name of arranger
    name:      Arc<RwLock<String>>,
}

impl HasJack for ArrangerModel {
    fn jack (&self) -> &Arc<RwLock<JackClient>> {
        &self.transport.jack()
    }
}

impl HasClock for ArrangerModel {
    fn clock (&self) -> &Arc<Clock> {
        &self.transport.clock()
    }
}

//impl TransportModelApi for ArrangerModel {
    //fn transport (&self) -> &jack::Transport {
        //&self.transport.transport()
    //}
    //fn metronome (&self) -> bool {
        //self.transport.metronome()
    //}
//}

impl HasPhrases for ArrangerModel {
    fn phrases (&self) -> &Vec<Arc<RwLock<Phrase>>> {
        &self.phrases
    }
    fn phrases_mut (&mut self) -> &mut Vec<Arc<RwLock<Phrase>>> {
        &mut self.phrases
    }
}

impl ArrangerApi for ArrangerModel {
    fn name (&self) -> &Arc<RwLock<String>> {
        &self.name
    }
    fn tracks (&self) -> &Vec<ArrangerTrack> {
        &self.tracks
    }
    fn tracks_mut (&mut self) -> &mut Vec<ArrangerTrack> {
        &mut self.tracks
    }
    fn scenes (&self) -> &Vec<ArrangerScene> {
        &self.scenes
    }
    fn scenes_mut (&mut self) -> &mut Vec<ArrangerScene> {
        &mut self.scenes
    }
}
