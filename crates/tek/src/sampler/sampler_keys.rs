use crate::*;

pub struct SamplerKeys<'a>(pub &'a SamplerTui);
has_color!(|self: SamplerKeys<'a>|self.0.color.base);
render!(<Tui>|self: SamplerKeys<'a>|render(|to|Ok(render_keys_v(to, self))));
impl<'a> NoteRange for SamplerKeys<'a> {
    fn note_lo (&self) -> &AtomicUsize { &self.0.note_lo }
    fn note_axis (&self) -> &AtomicUsize { &self.0.size.y  }
}
impl<'a> NotePoint for SamplerKeys<'a> {
    fn note_len (&self) -> usize {0/*TODO*/}
    fn set_note_len (&self, x: usize) {}
    fn note_point (&self) -> usize { self.0.note_point() }
    fn set_note_point (&self, x: usize) { self.0.set_note_point(x); }
}
