use crate::{
    filters::{
        Filter,
        presets::Preset,
    },
    macros::ff32,
};

impl Filter {
    /// Creates a grayscale filter effect with the specified intensity.
    ///
    /// `0.0` leaves the image unchanged and `1.0` makes it fully gray.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#grayscaleEquivalent>
    pub fn grayscale(amount: f32) -> Self {
        let amount = ff32!(amount);
        let x = 1.0 - amount.get().clamp(0.0, 1.0);

        Self::preset(Preset::Grayscale(amount), |ctx| {
            ctx.color_matrix()
                .matrix([
                    [
                        0.2126 + 0.7874 * x,
                        0.7152 - 0.7152 * x,
                        0.0722 - 0.0722 * x,
                        0.0,
                        0.0,
                    ],
                    [
                        0.2126 - 0.2126 * x,
                        0.7152 + 0.2848 * x,
                        0.0722 - 0.0722 * x,
                        0.0,
                        0.0,
                    ],
                    [
                        0.2126 - 0.2126 * x,
                        0.7152 - 0.7152 * x,
                        0.0722 + 0.9278 * x,
                        0.0,
                        0.0,
                    ],
                    [0.0, 0.0, 0.0, 1.0, 0.0],
                ])
                .finish();
        })
    }
}
