use crate::*;
use std::ops::Deref;
use ratatui::{prelude::Rect, widgets::{Widget, canvas::{Canvas, Points}}};

pub struct SampleViewer<'a>(pub Option<&'a Arc<RwLock<Sample>>>);
render!(<Tui>|self: SampleViewer<'a>|render(|to|{
    let [x, y, width, height] = to.area();
    let area = Rect { x, y, width, height };
    Canvas::default()
        .x_bounds([0.0, f64::from(width)])
        .y_bounds([0.0, f64::from(height)])
        .paint(|ctx|{
            ctx.draw(&Points {
                coords: &[(0., 0.), (1., 2.), (3., 4.)],
                color:  Color::Rgb(255,0,0)
            })
            // TODO
        })
        .render(area, &mut to.buffer);
    Ok(())
}));
