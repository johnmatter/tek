use crate::*;

/// Renders multiple things on top of each other,
/// in the order they are provided by the callback.
/// Total size is largest width x largest height.
pub struct Layers<E: Engine, F: CollectCallback<E>>(pub F, PhantomData<E>);

/// Shorthand for defining an instance of [Layers].
#[macro_export] macro_rules! lay {
    ([$($expr:expr),* $(,)?]) => {
        Layers::new(move|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    (![$($expr:expr),* $(,)?]) => {
        Layers::new(|add|{ $(add(&$expr)?;)* Ok(()) })
    };
    ($expr:expr) => {
        Layers::new($expr)
    };
}

impl<
    E: Engine,
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Render<E>)->Usually<()>)->Usually<()>
> Layers<E, F> {
    #[inline]
    pub fn new (build: F) -> Self {
        Self(build, Default::default())
    }
}

impl<E: Engine, F> Render<E> for Layers<E, F>
where
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Render<E>)->Usually<()>)->Usually<()>
{
    fn min_size (&self, area: E::Size) -> Perhaps<E::Size> {
        let mut w: E::Unit = 0.into();
        let mut h: E::Unit = 0.into();
        (self.0)(&mut |layer| {
            if let Some(layer_area) = layer.min_size(area)? {
                w = w.max(layer_area.w());
                h = h.max(layer_area.h());
            }
            Ok(())
        })?;
        Ok(Some([w, h].into()))
    }
    fn render (&self, to: &mut E::Output) -> Usually<()> {
        if let Some(size) = self.min_size(to.area().wh().into())? {
            (self.0)(&mut |layer|to.render_in(to.area().clip(size).into(), &layer))
        } else {
            Ok(())
        }
    }
}


