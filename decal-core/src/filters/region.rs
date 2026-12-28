use crate::primitives::{
    FilterUnits,
    IntoOptionalLength,
    Length,
    LengthPercentage,
    Rect,
    Size,
};
use std::fmt::{
    Display,
    Formatter,
};

mod private {
    use crate::{
        macros::properties,
        primitives::{
            Length,
            LengthPercentage,
        },
        utils::IsDefault,
    };
    use smart_default::SmartDefault;

    /// The filter region.
    #[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, SmartDefault)]
    pub struct FilterRegion {
        #[default(Length::percent(-10.0))]
        pub(super) x: LengthPercentage,
        #[default(Length::percent(-10.0))]
        pub(super) y: LengthPercentage,
        #[default(Length::percent(120.0))]
        pub(super) width: LengthPercentage,
        #[default(Length::percent(120.0))]
        pub(super) height: LengthPercentage,
    }

    properties!(FilterRegion {
        /// The x coordinate of the filter region.
        "x" => [x],
        /// The y coordinate of the filter region.
        "y" => [y],
        /// The width of the filter region.
        "width" => [width],
        /// The height of the filter region.
        "height" => [height],
    });

    impl IsDefault for FilterRegion {}

    pub trait HasFilterRegion: Sized {
        #[allow(private_interfaces)]
        fn region_mut(&mut self) -> &mut FilterRegion;
    }
}

pub(crate) use private::*;

const EPSILON: f32 = 1e-3;

impl FilterRegion {
    /// Creates a region in user space units.
    pub(crate) fn user_space(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x: Length::units(x),
            y: Length::units(y),
            width: Length::units(width),
            height: Length::units(height),
        }
    }

    /// Returns how far the region extends past each edge of an element of the
    /// given size. Percentages are resolved against `viewport` in user space
    /// units.
    pub(crate) fn outset(
        &self,
        units: FilterUnits,
        width: f32,
        height: f32,
        viewport: Size<f32>,
    ) -> Rect<f32> {
        let resolve = |length: LengthPercentage, full: f32| length.resolve_abs(full).unwrap_or(0.0);

        let (x, y, w, h) = match units {
            // fractions of the element size
            FilterUnits::ObjectBoundingBox => (
                resolve(self.x, 1.0) * width,
                resolve(self.y, 1.0) * height,
                resolve(self.width, 1.0) * width,
                resolve(self.height, 1.0) * height,
            ),
            // pct are relative to the viewport
            FilterUnits::UserSpaceOnUse => (
                resolve(self.x, viewport.width()),
                resolve(self.y, viewport.height()),
                resolve(self.width, viewport.width()),
                resolve(self.height, viewport.height()),
            ),
        };

        // float error should not add a whole unit
        let units = |distance: f32| (distance - EPSILON).max(0.0).ceil();

        Rect::from_values(
            units(-y),
            units(x + w - width),
            units(y + h - height),
            units(-x),
        )
    }
}

/// Configuration trait for modifying the filter region.
pub trait FilterRegionConfig: HasFilterRegion {
    /// Sets the x-offset of the filter region.
    fn x<T>(mut self, x: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let default = FilterRegion::default().x;
        self.region_mut().x = x.into_optional_length().unwrap_or(default);
        self
    }

    /// Sets the y-offset of the filter region.
    fn y<T>(mut self, y: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let default = FilterRegion::default().y;
        self.region_mut().y = y.into_optional_length().unwrap_or(default);
        self
    }

    /// Sets the width of the filter region.
    fn width<T>(mut self, width: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let default = FilterRegion::default().width;
        self.region_mut().width = width.into_optional_length().unwrap_or(default);
        self
    }

    /// Sets the height of the filter region.
    fn height<T>(mut self, height: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let default = FilterRegion::default().height;
        self.region_mut().height = height.into_optional_length().unwrap_or(default);
        self
    }
}

impl Display for FilterRegion {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let default = Self::default();

        for (name, value, default) in [
            ("x", self.x, default.x),
            ("y", self.y, default.y),
            ("width", self.width, default.width),
            ("height", self.height, default.height),
        ] {
            if value != default {
                write!(f, r#" {name}="{value}""#)?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: Size<f32> = Size::from_values(400.0, 300.0);

    #[test]
    fn outsets_bounding_box_regions() {
        let outset =
            FilterRegion::default().outset(FilterUnits::ObjectBoundingBox, 100.0, 50.0, VIEWPORT);
        assert_eq!(outset.tuple(), (5.0, 10.0, 5.0, 10.0));
    }

    #[test]
    fn outsets_user_space_regions() {
        let region = FilterRegion::user_space(-4.0, 2.0, 120.0, 40.0);
        let outset = region.outset(FilterUnits::UserSpaceOnUse, 100.0, 50.0, VIEWPORT);
        assert_eq!(outset.tuple(), (0.0, 16.0, 0.0, 4.0));
    }

    #[test]
    fn resolves_user_space_pct_against_viewport() {
        let region = FilterRegion {
            x: Length::percent(-5.0),
            ..FilterRegion::user_space(0.0, 0.0, 100.0, 50.0)
        };
        let outset = region.outset(FilterUnits::UserSpaceOnUse, 100.0, 50.0, VIEWPORT);
        assert_eq!(outset.tuple(), (0.0, 0.0, 0.0, 20.0));
    }
}
