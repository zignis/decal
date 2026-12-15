use crate::{
    primitives::{
        FilterUnits,
        IntoOptionalLength,
        Length,
        LengthPercentage,
        Rect,
        Size,
    },
    utils::IsDefault,
};
use std::fmt::{
    Display,
    Formatter,
};

mod private {
    use crate::{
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

    impl IsDefault for FilterRegion {}

    pub trait HasFilterRegion: Sized {
        #[allow(private_interfaces)]
        fn region_mut(&mut self) -> &mut FilterRegion;
    }
}

pub(crate) use private::*;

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
}

/// Configuration trait for modifying the filter region.
pub trait FilterRegionConfig: HasFilterRegion {
    /// Sets the x-offset of the filter region.
    fn x<T>(mut self, x: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.region_mut().x = x.into_optional_length().unwrap_or(Length::percent(-10.0));
        self
    }

    /// Sets the y-offset of the filter region.
    fn y<T>(mut self, y: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.region_mut().y = y.into_optional_length().unwrap_or(Length::percent(-10.0));
        self
    }

    /// Sets the width of the filter region.
    fn width<T>(mut self, width: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.region_mut().width = width
            .into_optional_length()
            .unwrap_or(Length::percent(120.0));
        self
    }

    /// Sets the height of the filter region.
    fn height<T>(mut self, height: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.region_mut().height = height
            .into_optional_length()
            .unwrap_or(Length::percent(120.0));
        self
    }
}

impl Display for FilterRegion {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.is_default() {
            return Ok(());
        }

        if self.x != Length::percent(-10.0) {
            write!(f, r#" x="{}""#, self.x)?;
        }

        if self.y != Length::percent(-10.0) {
            write!(f, r#" y="{}""#, self.y)?;
        }

        if self.width != Length::percent(120.0) {
            write!(f, r#" width="{}""#, self.width)?;
        }

        if self.height != Length::percent(120.0) {
            write!(f, r#" height="{}""#, self.height)?;
        }

        Ok(())
    }
}
