use crate::*;
use KeyCode::Char;

pub struct SamplerTui {
    pub state:   Sampler,
    pub cursor:  (usize, usize),
    pub editing: Option<Arc<RwLock<Sample>>>,
    pub mode:    Option<SamplerMode>,
    /// Size of actual notes area
    pub size:    Measure<TuiOut>,
    /// Lowest note displayed
    pub note_lo: AtomicUsize,
    pub note_pt: AtomicUsize,
    pub color:   ItemPalette
}

impl SamplerTui {
    /// Immutable reference to sample at cursor.
    pub fn sample (&self) -> Option<&Arc<RwLock<Sample>>> {
        for (i, sample) in self.state.mapped.iter().enumerate() {
            if i == self.cursor.0 {
                return sample.as_ref()
            }
        }
        for (i, sample) in self.state.unmapped.iter().enumerate() {
            if i + self.state.mapped.len() == self.cursor.0 {
                return Some(sample)
            }
        }
        None
    }
}

render!(TuiOut: (self: SamplerTui) => {
    let keys_width  = 5;
    let keys        = move||"";//SamplerKeys(self);
    let fg          = self.color.base.rgb;
    let bg          = self.color.darkest.rgb;
    let border      = Fill::xy(Outer(Style::default().fg(fg).bg(bg)));
    let with_border = |x|lay!(border, Fill::xy(x));
    let with_size   = |x|lay!(self.size.clone(), x);
    Tui::bg(bg, Fill::xy(with_border(Bsp::s(
        Tui::fg(self.color.light.rgb, Tui::bold(true, &"Sampler")),
        with_size(Shrink::y(1, Bsp::e(
            Fixed::x(keys_width, keys()),
            Fill::xy(SamplesTui {
                color:   self.color,
                note_hi: self.note_hi(),
                note_pt: self.note_point(),
                height:  self.size.h(),
            }),
        ))),
    ))))
});

struct SamplesTui {
    color:   ItemPalette,
    note_hi: usize,
    note_pt: usize,
    height:  usize,
}
render!(TuiOut: |self: SamplesTui, render|{
    let x           = render.area.x();
    let bg_base     = self.color.darkest.rgb;
    let bg_selected = self.color.darker.rgb;
    let style_empty = Style::default().fg(self.color.base.rgb);
    let style_full  = Style::default().fg(self.color.lighter.rgb);
    for y in 0..self.height {
        let note  = self.note_hi - y as usize;
        let bg    = if note == self.note_pt { bg_selected } else { bg_base };
        let style = Some(style_empty.bg(bg));
        render.blit(&" (no sample) ", x, render.area.y() + y as u16, style);
    }
});

impl NoteRange for SamplerTui {
    fn note_lo (&self) -> &AtomicUsize { &self.note_lo }
    fn note_axis (&self) -> &AtomicUsize { &self.size.y  }
}

impl NotePoint for SamplerTui {
    fn note_len (&self) -> usize {0/*TODO*/}
    fn set_note_len (&self, x: usize) {}
    fn note_point (&self) -> usize { self.note_pt.load(Relaxed) }
    fn set_note_point (&self, x: usize) { self.note_pt.store(x, Relaxed); }
}

pub enum SamplerMode {
    // Load sample from path
    Import(usize, FileBrowser),
}
