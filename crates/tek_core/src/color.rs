use crate::*;
use rand::{thread_rng, distributions::uniform::UniformSampler};
pub use palette::{*, convert::*, okhsl::*};

/// A color in OKHSL and RGB representations.
#[derive(Debug, Default, Copy, Clone)]
pub struct ItemColor {
    pub okhsl: Okhsl<f32>,
    pub rgb:   Color,
}
/// A color in OKHSL and RGB with lighter and darker variants.
#[derive(Debug, Default, Copy, Clone)]
pub struct ItemColorTriplet {
    pub base:  ItemColor,
    pub light: ItemColor,
    pub dark:  ItemColor,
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
        let lo = Okhsl::new(-180.0, 0.01, 0.2);
        let hi = Okhsl::new( 180.0, 0.9,  0.5);
        UniformOkhsl::new(lo, hi).sample(&mut rng).into()
    }
    pub fn random_dark () -> Self {
        let mut rng = thread_rng();
        let lo = Okhsl::new(-180.0, 0.01, 0.05);
        let hi = Okhsl::new( 180.0, 0.5,  0.2);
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
impl From<ItemColor> for ItemColorTriplet {
    fn from (base: ItemColor) -> Self {
        let mut light    = base.okhsl.clone();
        light.saturation = (light.saturation * 0.9).max(Okhsl::<f32>::min_saturation());
        light.lightness  = (light.lightness  * 1.1).min(Okhsl::<f32>::max_saturation());
        let mut dark     = base.okhsl.clone();
        dark.saturation  = (dark.saturation * 1.1).min(Okhsl::<f32>::max_saturation());
        dark.lightness   = (dark.lightness  * 0.9).max(Okhsl::<f32>::min_saturation());
        Self { base, light: light.into(), dark: dark.into() }
    }
}
impl ItemColorTriplet {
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
        Okhsl::from_color(Srgb::new(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
        ))
    } else {
        unreachable!("only Color::Rgb is supported")
    }
}
