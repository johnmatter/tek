use crate::*;

pub trait ArrangerTheme<E: Engine> {
    fn border_bg     () -> Color;
    fn border_fg     (focused: bool) -> Color;
    fn title_fg      (focused: bool) -> Color;
    fn separator_fg  (focused: bool) -> Color;
    fn hotkey_fg     () -> Color;
    fn mode_bg       () -> Color;
    fn mode_fg       () -> Color;
    fn status_bar_bg () -> Color;
}

impl ArrangerTheme<Tui> for Arranger<Tui> {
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
    fn hotkey_fg () -> Color {
        Color::Rgb(255, 255, 0)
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
