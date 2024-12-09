use crate::*;

#[derive(Clone, Debug)]
pub enum ArrangerClipCommand {
    Play,
    Get(usize, usize),
    Set(usize, usize, Option<Arc<RwLock<Phrase>>>),
    Edit(Option<Arc<RwLock<Phrase>>>),
    SetLoop(bool),
    RandomColor,
}

//impl<T: ArrangerApi> Command<T> for ArrangerClipCommand {
    //fn execute (self, state: &mut T) -> Perhaps<Self> {
        //match self {
            //_ => todo!()
        //}
        //Ok(None)
    //}
//}
