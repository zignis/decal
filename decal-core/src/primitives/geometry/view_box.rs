use crate::{
    macros::ff32,
    utils::FloatWriter,
};
use std::fmt::{
    Display,
    Formatter,
    Write,
};
use strict_num::FiniteF32;

/// The SVG `viewBox`, specifying the position and dimensions of the internal
/// coordinate system.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(
        from = "crate::json::Values<crate::json::Number<FiniteF32>, 4>",
        into = "crate::json::Values<crate::json::Number<FiniteF32>, 4>"
    )
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ViewBox {
    min_x: FiniteF32,
    min_y: FiniteF32,
    width: FiniteF32,
    height: FiniteF32,
}

impl ViewBox {
    /// Creates a new [`ViewBox`] instance.
    pub fn new(min_x: f32, min_y: f32, width: f32, height: f32) -> Self {
        Self {
            min_x: ff32!(min_x),
            min_y: ff32!(min_y),
            width: ff32!(width),
            height: ff32!(height),
        }
    }
}

impl Display for ViewBox {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_float(self.min_x.get())?;
        f.write_char(' ')?;
        f.write_float(self.min_y.get())?;
        f.write_char(' ')?;
        f.write_float(self.width.get())?;
        f.write_char(' ')?;
        f.write_float(self.height.get())
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::ViewBox;
    use crate::json::{
        Number,
        Values,
    };
    use strict_num::FiniteF32;

    impl From<Values<Number<FiniteF32>, 4>> for ViewBox {
        fn from(Values([min_x, min_y, width, height]): Values<Number<FiniteF32>, 4>) -> Self {
            Self {
                min_x: min_x.0,
                min_y: min_y.0,
                width: width.0,
                height: height.0,
            }
        }
    }

    impl From<ViewBox> for Values<Number<FiniteF32>, 4> {
        fn from(view_box: ViewBox) -> Self {
            let ViewBox {
                min_x,
                min_y,
                width,
                height,
            } = view_box;

            Self([min_x, min_y, width, height].map(Number))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders() {
        assert_eq!(
            ViewBox::new(0.2, 0.3, 150.0, 250.0).to_string(),
            "0.2 0.3 150 250"
        );
    }
}
