use crate::*;

/// Handle input
pub trait Handle<E: Engine>: Send + Sync {
    fn handle (&mut self, context: &E::HandleInput) -> Perhaps<E::Handled>;
}

impl<H, E: Engine> Handle<E> for &mut H where H: Handle<E> {
    fn handle (&mut self, context: &E::HandleInput) -> Perhaps<E::Handled> {
        (*self).handle(context)
    }
}

impl<H, E: Engine> Handle<E> for Option<H> where H: Handle<E> {
    fn handle (&mut self, context: &E::HandleInput) -> Perhaps<E::Handled> {
        if let Some(ref mut handle) = self {
            handle.handle(context)
        } else {
            Ok(None)
        }
    }
}

impl<H, E: Engine> Handle<E> for Mutex<H> where H: Handle<E> {
    fn handle (&mut self, context: &E::HandleInput) -> Perhaps<E::Handled> {
        self.lock().unwrap().handle(context)
    }
}

impl<H, E: Engine> Handle<E> for Arc<Mutex<H>> where H: Handle<E> {
    fn handle (&mut self, context: &E::HandleInput) -> Perhaps<E::Handled> {
        self.lock().unwrap().handle(context)
    }
}

impl<H, E: Engine> Handle<E> for RwLock<H> where H: Handle<E> {
    fn handle (&mut self, context: &E::HandleInput) -> Perhaps<E::Handled> {
        self.write().unwrap().handle(context)
    }
}

impl<H, E: Engine> Handle<E> for Arc<RwLock<H>> where H: Handle<E> {
    fn handle (&mut self, context: &E::HandleInput) -> Perhaps<E::Handled> {
        self.write().unwrap().handle(context)
    }
}
