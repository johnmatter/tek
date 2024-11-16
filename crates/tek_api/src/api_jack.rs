use crate::*;

pub trait JackApi {
    fn jack (&self) -> &Arc<RwLock<JackClient>>;
}
