use crate::*;

pub struct SamplerStatus<'a>(pub &'a Sampler, pub usize);

render!(TuiOut: (self: SamplerStatus<'a>) => Tui::bold(true, Tui::fg(TuiTheme::g(224), self.0.mapped[self.1].as_ref().map(|sample|format!(
    "Sample {}-{}",
    sample.read().unwrap().start,
    sample.read().unwrap().end,
)).unwrap_or_else(||"No sample".to_string()))));
