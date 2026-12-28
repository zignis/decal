use crate::{
    primitives::{
        ColorInterpolation,
        GradientTransform,
        GradientUnits,
        SpreadMethod,
        Stop,
    },
    utils::{
        ElementWriter,
        Initialized,
        IsDefault,
    },
};
use smart_default::SmartDefault;
use std::fmt::Write;

/// The settings of Linear and Radial gradients.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub(super) struct GradientSettings {
    pub(super) stops: Vec<Stop>,
    pub(super) units: GradientUnits,
    pub(super) spread_method: SpreadMethod,
    pub(super) transform: GradientTransform,
    #[default(ColorInterpolation::SRgb)]
    pub(super) color_interpolation: ColorInterpolation,
}

impl GradientSettings {
    /// Writes the settings and closes the `gradient` element.
    pub(super) fn finish<T>(&self, gradient: ElementWriter<'_, T, Initialized>) -> std::fmt::Result
    where
        T: Write,
    {
        let gradient = gradient
            .attr_if("gradientUnits", (&self.units,), !self.units.is_default())?
            .attr_if(
                "spreadMethod",
                (&self.spread_method,),
                !self.spread_method.is_default(),
            )?
            .attr_if(
                "color-interpolation",
                (&self.color_interpolation,),
                self.color_interpolation != ColorInterpolation::SRgb,
            )?
            .write(|out| self.transform.write(out, "gradientTransform"))?;

        if self.stops.is_empty() {
            gradient.close()
        } else {
            gradient
                .content(|out| self.stops.iter().try_for_each(|stop| write!(out, "{stop}")))?
                .close()
        }
    }
}
