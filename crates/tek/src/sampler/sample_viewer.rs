use crate::*;
use std::ops::Deref;
use ratatui::{prelude::Rect, widgets::{Widget, canvas::{Canvas, Points}}};

const EMPTY: &[(f64, f64)] = &[(0., 0.), (1., 1.), (2., 2.), (0., 2.), (2., 0.)];

pub struct SampleViewer(pub Option<Arc<RwLock<Sample>>>);
render!(<Tui>|self: SampleViewer|render(|to|{
    let [x, y, width, height] = to.area();
    let area = Rect { x, y, width, height };
    let mut points = vec![];
    let (x_bounds, y_bounds, coords): ([f64;2], [f64;2], &[(f64,f64)]) =
        if let Some(sample) = &self.0 {
            let sample = sample.read().unwrap();
            let start  = sample.start  as f64;
            let end    = sample.end    as f64;
            let length = end - start;
            let step   = length / width as f64;
            let mut t = start;
            while t < end {
                let chunk = &sample.channels[0][t as usize..((t + step) as usize).min(sample.end)];
                let total: f32 = chunk.iter().map(|x|x.abs()).sum();
                let count = chunk.len() as f32;
                let meter = 10. * (total / count).log10();
                points.push((t as f64, meter as f64));
                t += step;
            }
            (
                [sample.start as f64, sample.end as f64],
                [-40., 0.],
                points.as_slice()
            )
        } else {
            (
                [0.0, f64::from(width)],
                [0.0, f64::from(height)],
                EMPTY
            )
        };
    Canvas::default().x_bounds(x_bounds).y_bounds(y_bounds).paint(|ctx|{
        ctx.draw(&Points { coords, color: Color::Rgb(255,0,0) })
    }).render(area, &mut to.buffer);
    Ok(())
}));
