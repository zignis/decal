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
        primitives::LengthPercentage,
        utils::IsDefault,
    };

    /// The region of a filter or a primitive.
    #[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, Default)]
    pub struct FilterRegion {
        pub(super) x: Option<LengthPercentage>,
        pub(super) y: Option<LengthPercentage>,
        pub(super) width: Option<LengthPercentage>,
        pub(super) height: Option<LengthPercentage>,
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
        fn set_region<F>(self, change: F) -> Self
        where
            F: FnOnce(&mut FilterRegion);
    }
}

pub(crate) use private::*;

const EPSILON: f32 = 1e-3;
// initial values of the filter element (in percent)
const INITIAL_OFFSET: f32 = -10.0;
const INITIAL_SIZE: f32 = 120.0;

impl FilterRegion {
    /// Creates a region in user space units.
    pub(crate) fn user_space(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x: Some(Length::units(x)),
            y: Some(Length::units(y)),
            width: Some(Length::units(width)),
            height: Some(Length::units(height)),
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

        let x = self.x.unwrap_or(Length::percent(INITIAL_OFFSET));
        let y = self.y.unwrap_or(Length::percent(INITIAL_OFFSET));
        let w = self.width.unwrap_or(Length::percent(INITIAL_SIZE));
        let h = self.height.unwrap_or(Length::percent(INITIAL_SIZE));

        let (x, y, w, h) = match units {
            // fractions of the element size
            FilterUnits::ObjectBoundingBox => (
                resolve(x, 1.0) * width,
                resolve(y, 1.0) * height,
                resolve(w, 1.0) * width,
                resolve(h, 1.0) * height,
            ),
            // pct are relative to the viewport
            FilterUnits::UserSpaceOnUse => (
                resolve(x, viewport.width()),
                resolve(y, viewport.height()),
                resolve(w, viewport.width()),
                resolve(h, viewport.height()),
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
    fn x<T>(self, x: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let x = x.into_optional_length();
        self.set_region(|region| region.x = x)
    }

    /// Sets the y-offset of the filter region.
    fn y<T>(self, y: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let y = y.into_optional_length();
        self.set_region(|region| region.y = y)
    }

    /// Sets the width of the filter region.
    fn width<T>(self, width: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let width = width.into_optional_length();
        self.set_region(|region| region.width = width)
    }

    /// Sets the height of the filter region.
    fn height<T>(self, height: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        let height = height.into_optional_length();
        self.set_region(|region| region.height = height)
    }
}

impl Display for FilterRegion {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for (name, value) in [
            ("x", self.x),
            ("y", self.y),
            ("width", self.width),
            ("height", self.height),
        ] {
            if let Some(value) = value {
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
            x: Some(Length::percent(-5.0)),
            ..FilterRegion::user_space(0.0, 0.0, 100.0, 50.0)
        };
        let outset = region.outset(FilterUnits::UserSpaceOnUse, 100.0, 50.0, VIEWPORT);
        assert_eq!(outset.tuple(), (0.0, 0.0, 0.0, 20.0));
    }
}
