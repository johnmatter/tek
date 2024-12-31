use crate::*;

pub struct Meters<'a>(pub &'a[f32]);

render!(Tui: (self: Meters<'a>) => col!([
    &format!("L/{:>+9.3}", self.0[0]),
    &format!("R/{:>+9.3}", self.0[1]),
]));
