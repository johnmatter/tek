//mod collection; pub use self::collection::*;

mod align;              pub use self::align::*;
mod bsp;                pub use self::bsp::*;
mod direction;          pub use self::direction::*;
mod measure;            pub use self::measure::*;
mod ops;                pub use self::ops::*;
mod transform_xy;       pub use self::transform_xy::*;
mod transform_xy_unit;  pub use self::transform_xy_unit::*;

pub use ::tek_engine;
pub(crate) use ::tek_engine::*;
pub(crate) use std::marker::PhantomData;

#[cfg(test)] #[test] fn test_layout () -> Usually<()> {
    use crate::tui::Tui;
    let area: [u16;4] = [10, 10, 20, 20];
    let unit = ();
     // should be independent over E, isn't
    assert_eq!(Content::<Tui>::layout(&unit, area), [15, 15, 0, 0]);
    assert_eq!(Fill::<Tui, _>::x(unit).layout(area), [10, 15, 20, 0]);
    assert_eq!(Fill::<Tui, _>::y(unit).layout(area), [15, 10, 0, 20]);
    assert_eq!(Fill::<Tui, _>::xy(unit).layout(area), area);
    Ok(())
}
