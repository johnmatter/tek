use crate::*;
use rand::{thread_rng, distributions::uniform::UniformSampler};
pub use ratatui::prelude::Color;

pub trait HasColor {
    fn color (&self) -> ItemColor;
    fn color_mut (&self) -> &mut ItemColor;
}

/// A color in OKHSL and RGB representations.
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct ItemColor {
    pub okhsl: Okhsl<f32>,
    pub rgb:   Color,
}
/// A color in OKHSL and RGB with lighter and darker variants.
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct ItemPalette {
    pub base:     ItemColor,
    pub light:    ItemColor,
    pub lighter:  ItemColor,
    pub lightest: ItemColor,
    pub dark:     ItemColor,
    pub darker:   ItemColor,
    pub darkest:  ItemColor,
}
/// Adds TUI RGB representation to an OKHSL value.
impl From<Okhsl<f32>> for ItemColor {
    fn from (okhsl: Okhsl<f32>) -> Self { Self { okhsl, rgb: okhsl_to_rgb(okhsl) } }
}
/// Adds OKHSL representation to a TUI RGB value.
impl From<Color> for ItemColor {
    fn from (rgb: Color) -> Self { Self { rgb, okhsl: rgb_to_okhsl(rgb) } }
}
impl ItemColor {
    pub fn random () -> Self {
        let mut rng = thread_rng();
        let lo = Okhsl::new(-180.0, 0.01, 0.25);
        let hi = Okhsl::new( 180.0, 0.9,  0.5);
        UniformOkhsl::new(lo, hi).sample(&mut rng).into()
    }
    pub fn random_dark () -> Self {
        let mut rng = thread_rng();
        let lo = Okhsl::new(-180.0, 0.025, 0.075);
        let hi = Okhsl::new( 180.0, 0.5,   0.150);
        UniformOkhsl::new(lo, hi).sample(&mut rng).into()
    }
    pub fn random_near (color: Self, distance: f32) -> Self {
        color.mix(Self::random(), distance)
    }
    pub fn mix (&self, other: Self, distance: f32) -> Self {
        if distance > 1.0 { panic!("color mixing takes distance between 0.0 and 1.0"); }
        self.okhsl.mix(other.okhsl, distance).into()
    }
}
impl From<Color> for ItemPalette {
    fn from (base: Color) -> Self {
        Self::from(ItemColor::from(base))
    }
}
impl From<ItemColor> for ItemPalette {
    fn from (base: ItemColor) -> Self {
        let mut light      = base.okhsl.clone();
        light.lightness    = (light.lightness * 4. / 3.).min(Okhsl::<f32>::max_lightness());
        let mut lighter    = light.clone();
        lighter.lightness  = (lighter.lightness * 5. / 3.).min(Okhsl::<f32>::max_lightness());
        let mut lightest   = lighter.clone();
        lightest.lightness = (lightest.lightness * 4. / 3.).min(Okhsl::<f32>::max_lightness());

        let mut dark       = base.okhsl.clone();
        dark.lightness     = (dark.lightness  * 0.75).max(Okhsl::<f32>::min_lightness());
        dark.saturation    = (dark.saturation * 0.75).max(Okhsl::<f32>::min_saturation());
        let mut darker     = dark.clone();
        darker.lightness   = (darker.lightness  * 0.66).max(Okhsl::<f32>::min_lightness());
        darker.saturation  = (darker.saturation * 0.66).max(Okhsl::<f32>::min_saturation());
        let mut darkest    = darker.clone();
        darkest.lightness  = (darkest.lightness  * 0.50).max(Okhsl::<f32>::min_lightness());
        darkest.saturation = (darkest.saturation * 0.50).max(Okhsl::<f32>::min_saturation());

        Self {
            base,
            light:    light.into(),
            lighter:  lighter.into(),
            lightest: lightest.into(),
            dark:     dark.into(),
            darker:   darker.into(),
            darkest:  darkest.into(),
        }
    }
}
impl ItemPalette {
    pub fn random () -> Self {
        ItemColor::random().into()
    }
    pub fn random_near (color: Self, distance: f32) -> Self {
        color.base.mix(ItemColor::random(), distance).into()
    }
}
pub fn okhsl_to_rgb (color: Okhsl<f32>) -> Color {
    let Srgb { red, green, blue, .. }: Srgb<f32> = Srgb::from_color_unclamped(color);
    Color::Rgb((red   * 255.0) as u8, (green * 255.0) as u8, (blue  * 255.0) as u8,)
}
pub fn rgb_to_okhsl (color: Color) -> Okhsl<f32> {
    if let Color::Rgb(r, g, b) = color {
        Okhsl::from_color(Srgb::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0))
    } else {
        unreachable!("only Color::Rgb is supported")
    }
}
