use crate::*;

#[derive(Copy,Clone)]
pub struct TuiTheme;

impl Theme for TuiTheme {}

pub trait Theme {
    const HOTKEY_FG: Color = Color::Rgb(255, 255, 0);
    fn black () -> Color {
        Color::Rgb(0, 0, 0)
    }
    fn bg () -> Color {
        Color::Rgb(28, 35, 25)
    }
    fn border_bg () -> Color {
        Color::Rgb(40, 50, 30)
    }
    fn border_fg (focused: bool) -> Color {
        if focused { Color::Rgb(100, 110, 40) } else { Color::Rgb(70, 80, 50) }
    }
    fn title_fg (focused: bool) -> Color {
        if focused { Color::Rgb(150, 160, 90) } else { Color::Rgb(120, 130, 100) }
    }
    fn separator_fg (_: bool) -> Color {
        Color::Rgb(0, 0, 0)
    }
    fn mode_bg () -> Color {
        Color::Rgb(150, 160, 90)
    }
    fn mode_fg () -> Color {
        Color::Rgb(255, 255, 255)
    }
    fn status_bar_bg () -> Color {
        Color::Rgb(28, 35, 25)
    }
}
