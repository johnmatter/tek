use crate::core::*;

/// Trait for things that handle input events.
pub trait Handle {
    /// Handle an input event.
    /// Returns Ok(true) if the device handled the event.
    /// This is the mechanism which allows nesting of components;.
    fn handle (&mut self, _e: &AppEvent) -> Usually<bool> {
        Ok(false)
    }
}

#[macro_export] macro_rules! handle {
    ($T:ty) => {
        impl Handle for $T {}
    };
    ($T:ty |$self:ident, $e:ident|$block:tt) => {
        impl Handle for $T {
            fn handle (&mut $self, $e: &AppEvent) -> Usually<bool> {
                $block
            }
        }
    };
    ($T:ty = $handle:path) => {
        impl Handle for $T {
            fn handle (&mut self, e: &AppEvent) -> Usually<bool> {
                $handle(self, e)
            }
        }
    }
}

#[derive(Debug)]
pub enum AppEvent {
    /// Terminal input
    Input(::crossterm::event::Event),
    /// Update values but not the whole form.
    Update,
    /// Update the whole form.
    Redraw,
    /// Device gains focus
    Focus,
    /// Device loses focus
    Blur,
    /// JACK notification
    Jack(JackEvent)
}
