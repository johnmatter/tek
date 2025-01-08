use crate::*;

pub struct Meter<'a>(pub &'a str, pub f32);
render!(TuiOut: (self: Meter<'a>) => col!(
    Field(TuiTheme::g(128).into(), self.0, format!("{:>+9.3}", self.1)),
    Fixed::xy(if self.1 >= 0.0  { 13 }
        else if self.1 >= -1.0 { 12 }
        else if self.1 >= -2.0 { 11 }
        else if self.1 >= -3.0 { 10 }
        else if self.1 >= -4.0 { 9  }
        else if self.1 >= -6.0 { 8  }
        else if self.1 >= -9.0 { 7  }
        else if self.1 >= -12.0 { 6 }
        else if self.1 >= -15.0 { 5 }
        else if self.1 >= -20.0 { 4 }
        else if self.1 >= -25.0 { 3 }
        else if self.1 >= -30.0 { 2 }
        else if self.1 >= -40.0 { 1 }
        else { 0 }, 1, Tui::bg(if self.1 >= 0.0  { Color::Red }
            else if self.1 >= -3.0 { Color::Yellow }
            else { Color::Green }, ()))));

pub struct Meters<'a>(pub &'a[f32]);
render!(TuiOut: (self: Meters<'a>) => col!(
    format!("L/{:>+9.3}", self.0[0]),
    format!("R/{:>+9.3}", self.0[1])));
