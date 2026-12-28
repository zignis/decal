use super::gradient_settings::GradientSettings;
use crate::{
    macros::properties,
    primitives::{
        ColorInterpolation,
        GradientTransform,
        GradientUnits,
        IntoOptionalLength,
        Length,
        LengthPercentage,
        SpreadMethod,
        Stop,
    },
    svg::{
        IntoResources,
        Resource,
        ResourceIri,
    },
    utils::{
        ElementWriter,
        angle_to_line,
    },
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};

/// The linear gradient element.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct LinearGradient {
    pub(crate) x1: LengthPercentage,
    pub(crate) y1: LengthPercentage,
    #[default(LengthPercentage::percent(100.0))]
    pub(crate) x2: LengthPercentage,
    pub(crate) y2: LengthPercentage,
    settings: GradientSettings,
}

properties!(LinearGradient {
    /// The x coordinate of the start.
    "x1" => [x1],
    /// The y coordinate of the start.
    "y1" => [y1],
    /// The x coordinate of the end.
    "x2" => [x2],
    /// The y coordinate of the end.
    "y2" => [y2],
    /// The colors of the gradient.
    "stops" => [settings.stops],
    /// The coordinate system of the start and the end.
    "units" => [settings.units],
    /// How the gradient continues outside its start and end.
    "spread_method" => [settings.spread_method],
    /// The transform of the gradient or a list of transforms applied in order.
    "transform" => [settings.transform],
    /// The color space of the colors between the stops.
    "color_interpolation" => [settings.color_interpolation],
    input {
        /// The angle in degrees or the side or corner where the gradient ends.
        "angle" => [x1, y1, x2, y2] with Angle::line,
    }
});

impl LinearGradient {
    /// Creates a new [`LinearGradient`] instance.
    pub fn new() -> Self {
        LinearGradient::default()
    }

    /// Creates a new [`LinearGradient`] oriented at the given angle.
    ///
    /// The angle is in degrees.
    pub fn angle(angle: f32) -> Self {
        let (x1, y1, x2, y2) = angle_to_line(angle);
        LinearGradient {
            x1: LengthPercentage::percent_normalized(x1),
            y1: LengthPercentage::percent_normalized(y1),
            x2: LengthPercentage::percent_normalized(x2),
            y2: LengthPercentage::percent_normalized(y2),
            ..Default::default()
        }
    }

    /// Creates a gradient flowing from bottom to top.
    pub fn top() -> Self {
        Self::new()
            .x1(Length::zero())
            .y1(Length::percent(100.0))
            .x2(Length::zero())
            .y2(Length::zero())
    }

    /// Creates a gradient flowing from left to right.
    pub fn right() -> Self {
        Self::new()
    }

    /// Creates a gradient flowing from top to bottom.
    pub fn bottom() -> Self {
        Self::new()
            .x1(Length::zero())
            .y1(Length::zero())
            .x2(Length::zero())
            .y2(Length::percent(100.0))
    }

    /// Creates a gradient flowing from right to left.
    pub fn left() -> Self {
        Self::new()
            .x1(Length::percent(100.0))
            .y1(Length::zero())
            .x2(Length::zero())
            .y2(Length::zero())
    }

    /// Creates a gradient flowing from bottom-right to top-left.
    pub fn top_left() -> Self {
        Self::new()
            .x1(Length::percent(100.0))
            .y1(Length::percent(100.0))
            .x2(Length::zero())
            .y2(Length::zero())
    }

    /// Creates a gradient flowing from bottom-left to top-right.
    pub fn top_right() -> Self {
        Self::new()
            .x1(Length::zero())
            .y1(Length::percent(100.0))
            .x2(Length::percent(100.0))
            .y2(Length::zero())
    }

    /// Creates a gradient flowing from top-right to bottom-left.
    pub fn bottom_left() -> Self {
        Self::new()
            .x1(Length::percent(100.0))
            .y1(Length::zero())
            .x2(Length::zero())
            .y2(Length::percent(100.0))
    }

    /// Creates a gradient flowing from top-left to bottom-right.
    pub fn bottom_right() -> Self {
        Self::new()
            .x1(Length::zero())
            .y1(Length::zero())
            .x2(Length::percent(100.0))
            .y2(Length::percent(100.0))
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

    /// Sets the x coordinate of the start point of gradient.
    pub fn x1<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.x1 = value.into_optional_length().unwrap_or_default();
        self
    }

    /// Sets the y coordinate of the start point of gradient.
    pub fn y1<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.y1 = value.into_optional_length().unwrap_or_default();
        self
    }

    /// Sets the x coordinate of the end point of gradient.
    pub fn x2<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.x2 = value
            .into_optional_length()
            .unwrap_or(LengthPercentage::percent(100.0));
        self
    }

    /// Sets the y coordinate of the end point of gradient.
    pub fn y2<T>(mut self, value: T) -> Self
    where
        T: IntoOptionalLength<LengthPercentage>,
    {
        self.y2 = value.into_optional_length().unwrap_or_default();
        self
    }

    /// Sets how the gradient is extended beyond its bounds.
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

impl ResourceIri for LinearGradient {}

impl IntoResources for LinearGradient {
    fn into_resources(self) -> Vec<Resource> {
        vec![self.into()]
    }
}

impl Display for LinearGradient {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let gradient = ElementWriter::new(f, "linearGradient")?
            .attr("id", (self.iri(),))?
            .attr_if("x1", self.x1, !self.x1.is_zero())?
            .attr_if("y1", self.y1, !self.y1.is_zero())?
            .attr_if("x2", self.x2, self.x2 != LengthPercentage::percent(100.0))?
            .attr_if("y2", self.y2, !self.y2.is_zero())?;

        self.settings.finish(gradient)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;

    #[test]
    fn renders_default_gradient() {
        let lg = LinearGradient::new();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_to_top() {
        let lg = LinearGradient::top();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" y1="100%" x2="0" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_to_right() {
        let lg = LinearGradient::right();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_to_bottom() {
        let lg = LinearGradient::bottom();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" x2="0" y2="100%" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_to_left() {
        let lg = LinearGradient::left();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" x1="100%" x2="0" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_to_top_left() {
        let lg = LinearGradient::top_left();
        assert_xml(
            lg.to_string(),
            format!(
                r#"<linearGradient id="{}" x1="100%" y1="100%" x2="0" />"#,
                lg.iri()
            ),
        );
    }

    #[test]
    fn renders_to_top_right() {
        let lg = LinearGradient::top_right();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" y1="100%" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_to_bottom_left() {
        let lg = LinearGradient::bottom_left();
        assert_xml(
            lg.to_string(),
            format!(
                r#"<linearGradient id="{}" x1="100%" x2="0" y2="100%" />"#,
                lg.iri()
            ),
        );
    }

    #[test]
    fn renders_to_bottom_right() {
        let lg = LinearGradient::bottom_right();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" y2="100%" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_with_angle() {
        let lg = LinearGradient::angle(90.0);
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" y1="50%" y2="50%" />"#, lg.iri()),
        );
    }

    #[test]
    fn self_closes_when_no_stops() {
        let lg = LinearGradient::new();
        assert_xml(
            lg.to_string(),
            format!(r#"<linearGradient id="{}" />"#, lg.iri()),
        );
    }

    #[test]
    fn renders_stops() {
        let lg = LinearGradient::new()
            .stop(Stop::new().offset(0.0).color("#000"))
            .stop(Stop::new().offset(1.0).color("#fff"));

        assert_xml(
            lg.to_string(),
            format!(
                r#"
<linearGradient id="{}">
    <stop stop-color="rgb(0,0,0)" offset="0" />
    <stop stop-color="rgb(255,255,255)" offset="1" />
</linearGradient>"#,
                lg.iri()
            ),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let gradient_units = GradientUnits::UserSpaceOnUse;
        let spread_method = SpreadMethod::Reflect;
        let color_interpolation = ColorInterpolation::LinearRgb;
        let lg = LinearGradient::new()
            .units(gradient_units)
            .spread_method(spread_method)
            .transform(GradientTransform::new().translate_x(10.0))
            .color_interpolation(color_interpolation);

        assert_xml(
            lg.to_string(),
            format!(
                r#"
<linearGradient
    id="{}"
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
