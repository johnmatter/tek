use crate::*;

pub trait HasJack {
    fn jack (&self) -> &Arc<RwLock<JackConnection>>;
}
