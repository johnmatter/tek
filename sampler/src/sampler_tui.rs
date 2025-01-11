use crate::*;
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
pub struct SampleList<'a> {
    compact: bool,
    sampler: &'a Sampler,
    editor:  &'a MidiEditor
}
impl<'a> SampleList<'a> {
    pub fn new (compact: bool, sampler: &'a Sampler, editor: &'a MidiEditor) -> Self {
        Self { compact, sampler, editor }
    }
}
render!(TuiOut: (self: SampleList<'a>) => {
    let Self { compact, sampler, editor } = self;
    let note_lo = editor.note_lo().load(Relaxed);
    let note_pt = editor.note_point();
    let note_hi = editor.note_hi();
    Outer(Style::default().fg(TuiTheme::g(96))).enclose(Map::new(move||(note_lo..=note_hi).rev(), move|note, i| {
        let offset = |a|Push::y(i as u16, Align::n(Fixed::y(1, Fill::x(a))));
        let mut bg = if note == note_pt { TuiTheme::g(64) } else { Color::Reset };
        let mut fg = TuiTheme::g(160);
        if sampler.mapped[note].is_some() {
            fg = TuiTheme::g(224);
            bg = Color::Rgb(0, if note == note_pt { 96 } else { 64 }, 0);
        }
        if let Some((index, _)) = sampler.recording {
            if note == index {
                bg = if note == note_pt { Color::Rgb(96,24,0) } else { Color::Rgb(64,16,0) };
                fg = Color::Rgb(224,64,32)
            }
        }
        let label = if *compact {
            String::default()
        } else if let Some(sample) = &sampler.mapped[note] {
            let sample = sample.read().unwrap();
            format!("{:8} {:3} {:6}-{:6}/{:6}",
                sample.name,
                sample.gain,
                sample.start,
                sample.end,
                sample.channels[0].len()
            )
        } else {
            String::from("(none)")
        };
        offset(Tui::fg_bg(fg, bg, format!("{note:3} {}", label)))
    }))
});
impl Sampler {
    const EMPTY: &[(f64, f64)] = &[(0., 0.), (1., 1.), (2., 2.), (0., 2.), (2., 0.)];
    pub fn viewer (&self, note_pt: usize) -> impl Content<TuiOut> {
        let sample =  if let Some((_, sample)) = &self.recording {
            Some(sample.clone())
        } else if let Some(sample) = &self.mapped[note_pt] {
            Some(sample.clone())
        } else {
            None
        };
        let min_db = -40.0;
        RenderThunk::new(move|to: &mut TuiOut|{
            let [x, y, width, height] = to.area();
            let area = Rect { x, y, width, height };
            let (x_bounds, y_bounds, lines): ([f64;2], [f64;2], Vec<Line>) =
                if let Some(sample) = &sample {
                    let sample = sample.read().unwrap();
                    let start  = sample.start  as f64;
                    let end    = sample.end    as f64;
                    let length = end - start;
                    let step   = length / width as f64;
                    let mut t  = start;
                    let mut lines = vec![];
                    while t < end {
                        let chunk = &sample.channels[0][t as usize..((t + step) as usize).min(sample.end)];
                        let total: f32 = chunk.iter().map(|x|x.abs()).sum();
                        let count = chunk.len() as f32;
                        let meter = 10. * (total / count).log10();
                        let x = t as f64;
                        let y = meter as f64;
                        lines.push(Line::new(x, min_db, x, y, Color::Green));
                        t += step / 2.;
                    }
                    (
                        [sample.start as f64, sample.end as f64],
                        [min_db, 0.],
                        lines
                    )
                } else {
                    (
                        [0.0, width  as f64],
                        [0.0, height as f64],
                        vec![
                            Line::new(0.0, 0.0, width as f64, height as f64, Color::Red),
                            Line::new(width as f64, 0.0, 0.0, height as f64, Color::Red),
                        ]
                    )
                };

            Canvas::default()
                .x_bounds(x_bounds)
                .y_bounds(y_bounds)
                .paint(|ctx| { for line in lines.iter() { ctx.draw(line) } })
                .render(area, &mut to.buffer);
        })
    }
    pub fn status (&self, index: usize) -> impl Content<TuiOut> {
        Tui::bold(true, Tui::fg(TuiTheme::g(224), self.mapped[index].as_ref().map(|sample|format!(
            "Sample {}-{}",
            sample.read().unwrap().start,
            sample.read().unwrap().end,
        )).unwrap_or_else(||"No sample".to_string())))
    }
}
