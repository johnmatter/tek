use crate::*;

pub trait HasJack {
    fn jack (&self) -> &impl JackApi;
}

pub trait JackApi {
    fn jack (&self) -> &Arc<RwLock<JackClient>>;
    fn transport (&self) -> &RwLock<Option<TransportState>>;
}
