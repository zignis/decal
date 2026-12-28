use crate::{
    filters::{
        FilterRegion,
        HasFilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::{
        ff32,
        nf32,
        properties,
    },
    primitives::{
        ColorInterpolation,
        FilterInput,
    },
    svg::ResourceIri,
    utils::{
        ElementWriter,
        IsDefault,
        write_floats,
    },
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
    Write,
};
use strict_num::{
    FiniteF32,
    NormalizedF32,
};

#[derive(Debug, Hash, Eq, PartialEq, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(
        rename_all = "snake_case",
        deny_unknown_fields,
        expecting = "an object"
    )
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
enum TransferFunctionInner {
    /// Keeps the values of the channel.
    #[default]
    Identity,
    /// Interpolates between the values of a list.
    Table(
        #[cfg_attr(
            feature = "serde",
            serde(with = "crate::json::Numbers::<NormalizedF32>")
        )]
        Vec<NormalizedF32>,
    ),
    /// Uses the values of a list as steps.
    Discrete(
        #[cfg_attr(
            feature = "serde",
            serde(with = "crate::json::Numbers::<NormalizedF32>")
        )]
        Vec<NormalizedF32>,
    ),
    /// Calculates `slope * value + intercept`.
    Linear {
        /// The factor of the value.
        #[cfg_attr(feature = "serde", serde(with = "crate::json::Number::<FiniteF32>"))]
        slope: FiniteF32,
        /// The number that is added to the result.
        #[cfg_attr(feature = "serde", serde(with = "crate::json::Number::<FiniteF32>"))]
        intercept: FiniteF32,
    },
    /// Calculates `amplitude * value^exponent + offset`.
    Gamma {
        /// The factor of the value.
        #[cfg_attr(feature = "serde", serde(with = "crate::json::Number::<FiniteF32>"))]
        amplitude: FiniteF32,
        /// The exponent of the value.
        #[cfg_attr(feature = "serde", serde(with = "crate::json::Number::<FiniteF32>"))]
        exponent: FiniteF32,
        /// The number that is added to the result.
        #[cfg_attr(feature = "serde", serde(with = "crate::json::Number::<FiniteF32>"))]
        offset: FiniteF32,
    },
}

impl IsDefault for TransferFunctionInner {}

impl TransferFunctionInner {
    fn serialize<T>(&self, out: &mut T, element_name: &str) -> std::fmt::Result
    where
        T: Write,
    {
        if self.is_default() {
            return Ok(());
        }

        let func_el = ElementWriter::new(out, element_name)?;
        match self {
            Self::Identity => unreachable!("identity functions not written"),
            Self::Table(values) | Self::Discrete(values) => {
                let kind = if matches!(self, Self::Table(_)) {
                    "table"
                } else {
                    "discrete"
                };
                let values = values.iter().map(|value| value.get());

                func_el
                    .attr("type", kind)?
                    .write_attr("tableValues", |out| write_floats(out, values))
            }
            Self::Linear { slope, intercept } => func_el
                .attr("type", "linear")?
                .attrs([("slope", *slope), ("intercept", *intercept)]),
            Self::Gamma {
                amplitude,
                exponent,
                offset,
            } => func_el.attr("type", "gamma")?.attrs([
                ("amplitude", *amplitude),
                ("exponent", *exponent),
                ("offset", *offset),
            ]),
        }?
        .close()
    }
}

/// The channel component transfer function for the [`ComponentTransfer`] filter
/// primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct TransferFunction(TransferFunctionInner);

impl TransferFunction {
    /// Returns an identity transfer function.
    pub const fn identity() -> Self {
        Self(TransferFunctionInner::Identity)
    }

    /// Creates a table-based transfer function.
    pub fn table(values: Vec<f32>) -> Self {
        Self(TransferFunctionInner::Table(
            values.into_iter().map(|x| nf32!(x)).collect(),
        ))
    }

    /// Creates a discrete transfer function.
    pub fn discrete(values: Vec<f32>) -> Self {
        Self(TransferFunctionInner::Discrete(
            values.into_iter().map(|x| nf32!(x)).collect(),
        ))
    }

    /// Creates a linear transfer function.
    pub fn linear(slope: f32, intercept: f32) -> Self {
        Self(TransferFunctionInner::Linear {
            slope: ff32!(slope, 1.0),
            intercept: ff32!(intercept),
        })
    }

    /// Creates a gamma transfer function.
    pub fn gamma(amplitude: f32, exponent: f32, offset: f32) -> Self {
        Self(TransferFunctionInner::Gamma {
            amplitude: ff32!(amplitude, 1.0),
            exponent: ff32!(exponent, 1.0),
            offset: ff32!(offset),
        })
    }

    /// Serializes the transfer function.
    fn serialize<T>(&self, out: &mut T, element_name: &str) -> std::fmt::Result
    where
        T: Write,
    {
        self.0.serialize(out, element_name)
    }
}

/// The component transfer filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct ComponentTransfer {
    pub(crate) input: Option<FilterInput>,
    func_r: TransferFunction,
    func_g: TransferFunction,
    func_b: TransferFunction,
    func_a: TransferFunction,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(ComponentTransfer {
    /// The function of the red channel.
    "func_r" => [func_r],
    /// The function of the green channel.
    "func_g" => [func_g],
    /// The function of the blue channel.
    "func_b" => [func_b],
    /// The function of the alpha channel.
    "func_a" => [func_a],
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl ComponentTransfer {
    /// Creates a new [`ComponentTransfer`] primitive.
    pub(crate) fn new() -> Self {
        ComponentTransfer::default()
    }
}

impl HasFilterRegion for ComponentTransfer {
    fn region_mut(&mut self) -> &mut FilterRegion {
        &mut self.region
    }
}

impl ResourceIri for ComponentTransfer {}

impl Display for ComponentTransfer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "feComponentTransfer")?
            .write(|out| self.region.fmt(out))?
            .attr("in", self.input.map(|x| (x,)))?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (self.iri(),))?
            .content(|out| {
                self.func_r.serialize(out, "feFuncR")?;
                self.func_g.serialize(out, "feFuncG")?;
                self.func_b.serialize(out, "feFuncB")?;
                self.func_a.serialize(out, "feFuncA")?;
                Ok(())
            })?
            .close()
    }
}

impl PrimitiveBuilder<'_, ComponentTransfer> {
    /// Sets the input for the component transfer operation.
    pub fn input<T>(mut self, input: T) -> Self
    where
        T: Into<FilterInput>,
    {
        self.inner.input = Some(input.into());
        self
    }

    /// Sets the red channel transfer function.
    pub fn func_r(mut self, func: TransferFunction) -> Self {
        self.inner.func_r = func;
        self
    }

    /// Sets the green channel transfer function.
    pub fn func_g(mut self, func: TransferFunction) -> Self {
        self.inner.func_g = func;
        self
    }

    /// Sets the blue channel transfer function.
    pub fn func_b(mut self, func: TransferFunction) -> Self {
        self.inner.func_b = func;
        self
    }

    /// Sets the transfer function of the three color channels.
    pub(crate) fn func_rgb(self, func: TransferFunction) -> Self {
        self.func_r(func.clone()).func_g(func.clone()).func_b(func)
    }

    /// Sets the alpha channel transfer function.
    pub fn func_a(mut self, func: TransferFunction) -> Self {
        self.inner.func_a = func;
        self
    }

    /// Sets the color interpolation space used during filtering.
    pub fn color_interpolation(mut self, value: ColorInterpolation) -> Self {
        self.inner.color_interpolation = value;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        filters::{
            FilterContext,
            FilterRegionConfig,
        },
        test_utils::assert_xml,
    };

    #[test]
    fn renders_with_filter_region() {
        let ctx = FilterContext::default();
        ctx.component_transfer()
            .x(0.5)
            .y(0.6)
            .width(110)
            .height(120)
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feComponentTransfer
    x="0.5"
    y="0.6"
    width="110"
    height="120"
    result="{}">
</feComponentTransfer>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.component_transfer().finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"<feComponentTransfer result="{}"></feComponentTransfer>"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders_with_transfer_functions() {
        let ctx = FilterContext::default();
        ctx.component_transfer()
            .func_r(TransferFunction::table(vec![0.01, 0.02, 0.03]))
            .func_g(TransferFunction::table(vec![0.11, 0.12, 0.13]))
            .func_b(TransferFunction::table(vec![0.21, 0.22, 0.23]))
            .func_a(TransferFunction::table(vec![0.31, 0.32, 0.33]))
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feComponentTransfer result="{}">
    <feFuncR type="table" tableValues="0.01 0.02 0.03" />
    <feFuncG type="table" tableValues="0.11 0.12 0.13" />
    <feFuncB type="table" tableValues="0.21 0.22 0.23" />
    <feFuncA type="table" tableValues="0.31 0.32 0.33" />
</feComponentTransfer>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn does_not_render_identity_function() {
        let ctx = FilterContext::default();
        ctx.component_transfer()
            .func_r(TransferFunction::identity())
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"<feComponentTransfer result="{}"></feComponentTransfer>"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders_with_table_function() {
        let ctx = FilterContext::default();
        ctx.component_transfer()
            .func_r(TransferFunction::table(vec![0.1, 0.2, 0.3]))
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feComponentTransfer result="{}">
    <feFuncR type="table" tableValues="0.1 0.2 0.3" />
</feComponentTransfer>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders_with_discrete_function() {
        let ctx = FilterContext::default();
        ctx.component_transfer()
            .func_r(TransferFunction::discrete(vec![0.1, 0.2]))
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feComponentTransfer result="{}">
    <feFuncR type="discrete" tableValues="0.1 0.2" />
</feComponentTransfer>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders_with_linear_function() {
        let ctx = FilterContext::default();
        ctx.component_transfer()
            .func_r(TransferFunction::linear(0.2, 0.5))
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feComponentTransfer result="{}">
    <feFuncR type="linear" slope="0.2" intercept="0.5" />
</feComponentTransfer>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders_with_gamma_function() {
        let ctx = FilterContext::default();
        ctx.component_transfer()
            .func_r(TransferFunction::gamma(1.2, 0.5, 0.2))
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feComponentTransfer result="{}">
    <feFuncR type="gamma" amplitude="1.2" exponent="0.5" offset="0.2" />
</feComponentTransfer>
"#,
                node.iri()
            ),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = FilterInput::source_graphic();
        let color_interpolation = ColorInterpolation::SRgb;
        ctx.component_transfer()
            .input(input)
            .color_interpolation(color_interpolation)
            .finish();
        let node = &ctx.into_primitives()[0];

        assert_xml(
            node.to_string(),
            format!(
                r#"
<feComponentTransfer
    in="{input}"
    color-interpolation-filters="{color_interpolation}"
    result="{}">
</feComponentTransfer>
"#,
                node.iri()
            ),
        );
    }
}
