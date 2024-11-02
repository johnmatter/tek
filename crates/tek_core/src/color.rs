use crate::*;
use rand::{thread_rng, distributions::uniform::UniformSampler};
pub use palette::{*, convert::*, okhsl::*};

#[derive(Debug, Copy, Clone)]
pub struct ItemColor {
    pub okhsl: Okhsl<f32>,
    pub rgb:   Color,
}
#[derive(Debug, Copy, Clone)]
pub struct ItemColorTriplet {
    pub base:  ItemColor,
    pub light: ItemColor,
    pub dark:  ItemColor,
}
impl From<Okhsl<f32>> for ItemColor {
    fn from (okhsl: Okhsl<f32>) -> Self {
        Self { okhsl, rgb: okhsl_to_rgb(okhsl) }
    }
}
impl ItemColor {
    pub fn random () -> Self {
        random_okhsl().into()
    }
    pub fn random_dark () -> Self {
        random_okhsl_dark().into()
    }
    pub fn random_near (other: Self, distance: f32) -> Self {
        if distance > 1.0 {
            panic!("random_color_near requires distance between 0.0 and 1.0");
        }
        other.okhsl.mix(random_okhsl(), distance).into()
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

pub fn random_okhsl () -> Okhsl<f32> {
    let mut rng = thread_rng();
    UniformOkhsl::new(
        Okhsl::new(-180.0, 0.01, 0.2),
        Okhsl::new( 180.0, 0.9,  0.5),
    ).sample(&mut rng)
}

pub fn random_okhsl_dark () -> Okhsl<f32> {
    let mut rng = thread_rng();
    UniformOkhsl::new(
        Okhsl::new(-180.0, 0.01, 0.05),
        Okhsl::new( 180.0, 0.5,  0.2),
    ).sample(&mut rng)
}

pub fn okhsl_to_rgb (color: Okhsl<f32>) -> Color {
    let Srgb { red, green, blue, .. }: Srgb<f32> = Srgb::from_color_unclamped(color);
    Color::Rgb((red   * 255.0) as u8, (green * 255.0) as u8, (blue  * 255.0) as u8,)
}

pub fn random_color () -> Color {
    okhsl_to_rgb(random_okhsl())
}

pub fn random_color_dark () -> Color {
    okhsl_to_rgb(random_okhsl_dark())
}

pub fn random_color_near (color: Color, distance: f32) -> Color {
    let (r, g, b) = if let Color::Rgb(r, g, b) = color {
        (r, g, b)
    } else {
        panic!("random_color_near works only with Color::Rgb")
    };
    if distance > 1.0 {
        panic!("random_color_near requires distance between 0.0 and 1.0");
    }
    okhsl_to_rgb(Okhsl::from_color(Srgb::new(
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
    )).mix(random_okhsl(), distance))
}
