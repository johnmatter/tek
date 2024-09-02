//! Rendering of application to display.

use crate::*;
pub(crate) use ratatui::prelude::CrosstermBackend;

/// Trait for things that are displayed to the user.
pub trait Render<T, U>: Send + Sync {
    fn render (&self, to: &mut T) -> Perhaps<U>;
}

/// Options can be rendered optionally.
impl<R, T, U> Render<T, U> for Option<R> where R: Render<T, U> {
    fn render (&self, to: &mut T) -> Perhaps<U> {
        match self {
            Some(component) => component.render(to),
            None => Ok(None)
        }
    }
}

/// Boxed references can be rendered.
impl<'a, T, U> Render<T, U> for Box<dyn Render<T, U> + 'a> {
    fn render (&self, to: &mut T) -> Perhaps<U> {
        (**self).render(to)
    }
}

/// Immutable references can be rendered.
impl<R, T, U> Render<T, U> for &R where R: Render<T, U> {
    fn render (&self, to: &mut T) -> Perhaps<U> {
        (*self).render(to)
    }
}

/// Mutable references can be rendered.
impl<R, T, U> Render<T, U> for &mut R where R: Render<T, U> {
    fn render (&self, to: &mut T) -> Perhaps<U> {
        (**self).render(to)
    }
}

/// Counted references can be rendered.
impl<R, T, U> Render<T, U> for Arc<R> where R: Render<T, U> {
    fn render (&self, to: &mut T) -> Perhaps<U> {
        self.as_ref().render(to)
    }
}

/// References behind a [Mutex] can be rendered.
impl<R, T, U> Render<T, U> for Mutex<R> where R: Render<T, U> {
    fn render (&self, to: &mut T) -> Perhaps<U> {
        self.lock().unwrap().render(to)
    }
}

/// References behind a [RwLock] can be rendered.
impl<R, T, U> Render<T, U> for RwLock<R> where R: Render<T, U> {
    fn render (&self, to: &mut T) -> Perhaps<U> {
        self.read().unwrap().render(to)
    }
}
