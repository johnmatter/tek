use crate::*;

impl Audio for ArrangerModel {
    fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        ArrangerRefAudio(self).process(client, scope)
    }
}

pub struct ArrangerRefAudio<'a, T: ArrangerModelApi + Send + Sync>(&'a mut T);

impl<'a, T: ArrangerModelApi + Send + Sync> Audio for ArrangerRefAudio<'a, T> {
    #[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        for track in self.0.tracks_mut().iter_mut() {
            if MIDIPlayerAudio::from(&mut track.player).process(client, scope) == Control::Quit {
                return Control::Quit
            }
        }
        Control::Continue
    }
}

//pub struct ArrangerAudio(pub Arc<RwLock<ArrangerModel>>);

//impl Audio for ArrangerAudio {
    //#[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        //ArrangerRefAudio(&mut*self.0.write().unwrap()).process(client, scope)
    //}
//}

//pub struct ArrangerRefAudio<'a>(pub &'a mut ArrangerModel);

//impl<'a> Audio for ArrangerRefAudio<'a> {
    //#[inline] fn process (&mut self, client: &Client, scope: &ProcessScope) -> Control {
        //for track in self.0.tracks.iter_mut() {
            //if MIDIPlayerAudio::from(&mut track.player).process(client, scope) == Control::Quit {
                //return Control::Quit
            //}
        //}
        //Control::Continue
    //}
//}
