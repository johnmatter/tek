use crate::*;
fn view_meter <'a> (label: &'a str, value: f32) -> impl Content<TuiOut> + 'a {
    col!(
        FieldH(ItemPalette::G[128], label, format!("{:>+9.3}", value)),
        Fixed::xy(if value >= 0.0 { 13 }
            else if value >= -1.0 { 12 }
            else if value >= -2.0 { 11 }
            else if value >= -3.0 { 10 }
            else if value >= -4.0 { 9  }
            else if value >= -6.0 { 8  }
            else if value >= -9.0 { 7  }
            else if value >= -12.0 { 6 }
            else if value >= -15.0 { 5 }
            else if value >= -20.0 { 4 }
            else if value >= -25.0 { 3 }
            else if value >= -30.0 { 2 }
            else if value >= -40.0 { 1 }
            else { 0 }, 1, Tui::bg(if value >= 0.0  { Red }
                else if value >= -3.0 { Yellow }
                else { Green }, ())))
}
fn view_meters (values: &[f32;2]) -> impl Content<TuiOut> + use<'_> {
    Bsp::s(
        format!("L/{:>+9.3}", values[0]),
        format!("R/{:>+9.3}", values[1]),
    )
}
#[cfg(test)] mod test_view_meter {
    use super::*;
    use proptest::prelude::*;
    #[test] fn test_view_meter () {
        let _ = view_meter("", 0.0);
        let _ = view_meters(&[0.0, 0.0]);
    }
    proptest! {
        #[test] fn proptest_view_meter (
            label in "\\PC*", value in f32::MIN..f32::MAX
        ) {
            let _ = view_meter(&label, value);
        }
        #[test] fn proptest_view_meters (
            value1 in f32::MIN..f32::MAX,
            value2 in f32::MIN..f32::MAX
        ) {
            let _ = view_meters(&[value1, value2]);
        }
    }
}
