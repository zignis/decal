use super::gradient_settings::GradientSettings;
use crate::{
    macros::properties,
    primitives::{
        ColorInterpolation,
        GradientTransform,
        GradientUnits,
        IntoOptionalLength,
        LengthPercentage,
        SpreadMethod,
        Stop,
    },
    svg::{
        IntoResources,
        Resource,
        ResourceIri,
    },
    utils::ElementWriter,
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};

/// The radial gradient element.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct RadialGradient {
    #[default(LengthPercentage::percent(50.0))]
    cx: LengthPercentage,
    #[default(LengthPercentage::percent(50.0))]
    cy: LengthPercentage,
    fx: Option<LengthPercentage>,
    fy: Option<LengthPercentage>,
    fr: LengthPercentage,
    #[default(LengthPercentage::percent(50.0))]
    r: LengthPercentage,
    settings: GradientSettings,
}

properties!(RadialGradient {
    /// The x coordinate of the center.
    "cx" => [cx],
    /// The y coordinate of the center.
    "cy" => [cy],
    /// The radius.
    "r" => [r],
    /// The x coordinate of the focal point.
    "fx" => [fx],
    /// The y coordinate of the focal point.
    "fy" => [fy],
    /// The radius of the focal point.
    "fr" => [fr],
    /// The colors of the gradient.
    "stops" => [settings.stops],
    /// The coordinate system of the center and the radius.
    "units" => [settings.units],
    /// How the gradient continues outside its radius.
    "spread_method" => [settings.spread_method],
    /// The transform of the gradient or a list of transforms applied in order.
    "transform" => [settings.transform],
    /// The color space of the colors between the stops.
    "color_interpolation" => [settings.color_interpolation],
});

impl RadialGradient {
    /// Creates a new [`RadialGradient`] instance.
    pub fn new() -> Self {
        RadialGradient::default()
    }

    /// Sets the radius of the radial gradient.
    pub fn r<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.r = value
            .into_optional_length()
            .unwrap_or(LengthPercentage::percent(50.0));
        self
    }

    /// Sets the x coordinate of the end circle of gradient.
    pub fn cx<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.cx = value
            .into_optional_length()
            .unwrap_or(LengthPercentage::percent(50.0));
        self
    }

    /// Sets the y coordinate of the end circle of gradient.
    pub fn cy<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.cy = value
            .into_optional_length()
            .unwrap_or(LengthPercentage::percent(50.0));
        self
    }

    /// Sets the x coordinate of the start circle of gradient.
    pub fn fx<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.fx = value.into_optional_length();
        self
    }

    /// Sets the y coordinate of the start circle of gradient.
    pub fn fy<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.fy = value.into_optional_length();
        self
    }

    /// Sets the radius of the start circle.
    pub fn fr<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.fr = value.into_optional_length().unwrap_or_default();
        self
    }

    /// Adds a color stop to the gradient.
    pub fn stop<T>(mut self, value: T) -> Self
    where
        T: Into<Stop>,
    {
        self.settings.stops.push(value.into());
        self
    }

    /// Adds multiple color stops to the gradient.
    pub fn stops<I, T>(mut self, stops: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<Stop>,
    {
        self.settings
            .stops
            .extend(stops.into_iter().map(Into::into));
        self
    }

    /// Sets the coordinate system used for resolving gradient geometry.
    pub fn units<T>(mut self, value: T) -> Self
    where
        T: Into<Option<GradientUnits>>,
    {
        self.settings.units = value.into().unwrap_or_default();
        self
    }

    /// Sets how the gradient is extended beyond its bounds.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/SVG2/pservers.html#RadialGradientElementSpreadMethodAttribute>
    pub fn spread_method<T>(mut self, value: T) -> Self
    where
        T: Into<Option<SpreadMethod>>,
    {
        self.settings.spread_method = value.into().unwrap_or_default();
        self
    }

    /// Applies a transformation to the gradient.
    pub fn transform<T>(mut self, value: T) -> Self
    where
        T: Into<Option<GradientTransform>>,
    {
        self.settings.transform = value.into().unwrap_or_default();
        self
    }

    /// Sets the color interpolation space used by the gradient.
    pub fn color_interpolation<T>(mut self, value: T) -> Self
    where
        T: Into<Option<ColorInterpolation>>,
    {
        self.settings.color_interpolation = value.into().unwrap_or(ColorInterpolation::SRgb);
        self
    }
}

impl ResourceIri for RadialGradient {}

impl IntoResources for RadialGradient {
    fn into_resources(self) -> Vec<Resource> {
        vec![self.into()]
    }
}

impl Display for RadialGradient {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let gradient = ElementWriter::new(f, "radialGradient")?
            .attr("id", (self.iri(),))?
            .attr_if("r", self.r, self.r != LengthPercentage::percent(50.0))?
            .attr_if("cx", self.cx, self.cx != LengthPercentage::percent(50.0))?
            .attr_if("cy", self.cy, self.cy != LengthPercentage::percent(50.0))?
            .attrs([("fx", self.fx), ("fy", self.fy)])?
            .attr_if("fr", self.fr, !self.fr.is_zero())?;

        self.settings.finish(gradient)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;

    #[test]
    fn renders_default_gradient() {
        let lg = RadialGradient::new();
        assert_xml(
            lg.to_string(),
            format!(r#"<radialGradient id="{}" />"#, lg.iri()),
        );
    }

    #[test]
    fn self_closes_when_no_stops() {
        let lg = RadialGradient::new();
        assert_xml(
            lg.to_string(),
            format!(r#"<radialGradient id="{}" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_stops() {
        let lg = RadialGradient::new()
            .stop(Stop::new().offset(0.0).color("#000"))
            .stop(Stop::new().offset(1.0).color("#fff"));

        assert_xml(
            lg.to_string(),
            format!(
                r#"
<radialGradient id="{}">
    <stop stop-color="rgb(0,0,0)" offset="0" />
    <stop stop-color="rgb(255,255,255)" offset="1" />
</radialGradient>"#,
                lg.iri()
            ),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let gradient_units = GradientUnits::UserSpaceOnUse;
        let spread_method = SpreadMethod::Reflect;
        let color_interpolation = ColorInterpolation::LinearRgb;
        let lg = RadialGradient::new()
            .r(25.0)
            .cx(10.0)
            .cy(15.0)
            .fx(4.5)
            .fy(6.5)
            .fr(8.5)
            .units(gradient_units)
            .spread_method(spread_method)
            .transform(GradientTransform::new().translate_x(10.0))
            .color_interpolation(color_interpolation);

        assert_xml(
            lg.to_string(),
            format!(
                r#"
<radialGradient
    id="{}"
    r="25"
    cx="10"
    cy="15"
    fx="4.5"
    fy="6.5"
    fr="8.5"
    gradientUnits="{gradient_units}"
    spreadMethod="{spread_method}"
    gradientTransform="matrix(1 0 0 1 10 0)"
    color-interpolation="{color_interpolation}"
/>
"#,
                lg.iri(),
            ),
        );
    }
}
