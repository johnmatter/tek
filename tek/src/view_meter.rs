use crate::*;
impl Tek {
    fn view_meter <'a> (&'a self, label: &'a str, value: f32) -> impl Content<TuiOut> + 'a {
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
    fn view_meters (&self, values: &[f32;2]) -> impl Content<TuiOut> + use<'_> {
        Bsp::s(
            format!("L/{:>+9.3}", values[0]),
            format!("R/{:>+9.3}", values[1]),
        )
    }
}
