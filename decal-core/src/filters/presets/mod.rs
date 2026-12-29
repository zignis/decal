#[cfg(feature = "serde")]
pub(super) use json::{
    Effect,
    write_preset,
};

use crate::primitives::Color;
use strict_num::FiniteF32;

mod blur;
mod brightness;
mod contrast;
mod drop_shadow;
mod grayscale;
mod hue_rotate;
mod invert;
#[cfg(feature = "serde")]
mod json;
mod opacity;
mod posterize;
mod saturate;
mod sepia;

/// The name and the arguments of a preset filter.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
pub(crate) enum Preset {
    Blur(FiniteF32),
    Brightness(FiniteF32),
    Contrast(FiniteF32),
    DropShadow {
        dx: FiniteF32,
        dy: FiniteF32,
        blur_amount: FiniteF32,
        color: Option<Color>,
    },
    Grayscale(FiniteF32),
    HueRotate(FiniteF32),
    Invert(FiniteF32),
    Opacity(FiniteF32),
    Posterize(u8),
    Saturate(FiniteF32),
    Sepia(FiniteF32),
}

impl Preset {
    /// Returns how far the effect reaches outside the element (top, right,
    /// bottom, left).
    pub(crate) fn extent(self) -> [u32; 4] {
        let extent = match self {
            Self::Blur(amount) => [3.0 * amount.get(); 4],
            Self::DropShadow {
                dx,
                dy,
                blur_amount,
                ..
            } => {
                let (dx, dy) = (dx.get(), dy.get());
                let reach = 3.0 * blur_amount.get();
                [reach - dy, reach + dx, reach + dy, reach - dx]
            }
            _ => [0.0; 4],
        };

        extent.map(|reach| reach.max(0.0).ceil() as u32)
    }
}
