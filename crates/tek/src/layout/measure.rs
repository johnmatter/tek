use crate::*;

/// A widget that tracks its render width and height
#[derive(Default)]
pub struct Measure<E: Engine>(PhantomData<E>, AtomicUsize, AtomicUsize, bool);

impl<E: Engine> Clone for Measure<E> {
    fn clone (&self) -> Self {
        Self(
            Default::default(),
            AtomicUsize::from(self.1.load(Ordering::Relaxed)),
            AtomicUsize::from(self.2.load(Ordering::Relaxed)),
            self.3
        )
    }
}

impl<E: Engine> std::fmt::Debug for Measure<E> {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        f.debug_struct("Measure")
            .field("width",  &self.1)
            .field("height", &self.2)
            .finish()
    }
}

impl<E: Engine> Measure<E> {
    pub fn w (&self) -> usize { self.1.load(Ordering::Relaxed) }
    pub fn h (&self) -> usize { self.2.load(Ordering::Relaxed) }
    pub fn wh (&self) -> [usize;2] { [self.w(), self.h()] }
    pub fn set_w (&self, w: impl Into<usize>) { self.1.store(w.into(), Ordering::Relaxed) }
    pub fn set_h (&self, h: impl Into<usize>) { self.2.store(h.into(), Ordering::Relaxed) }
    pub fn set_wh (&self, w: impl Into<usize>, h: impl Into<usize>) { self.set_w(w); self.set_h(h); }
    pub fn new () -> Self { Self(PhantomData::default(), 0.into(), 0.into(), false) }
    pub fn debug () -> Self { Self(PhantomData::default(), 0.into(), 0.into(), true) }
    pub fn format (&self) -> String { format!("{}x{}", self.w(), self.h()) }
}

impl Render<Tui> for Measure<Tui> {
    fn min_size (&self, _: [u16;2]) -> Perhaps<[u16;2]> {
        Ok(Some([0u16.into(), 0u16.into()].into()))
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        let w = to.area().w();
        self.set_w(w);
        let h = to.area().h();
        self.set_h(h);
        Ok(if self.3 {
            to.blit(&format!(" {w} x {h} "), to.area.x(), to.area.y(), Some(
                Style::default().bold().italic().bg(Color::Rgb(255, 0, 255)).fg(Color::Rgb(0,0,0))
            ))
        })
    }
}
