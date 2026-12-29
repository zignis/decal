use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::{
        ff32,
        pf32,
        properties,
    },
    primitives::{
        ColorInterpolation,
        FilterInput,
    },
    utils::{
        ElementWriter,
        IsDefault,
        write_floats,
    },
};
#[cfg(feature = "serde")]
use json::MatrixRows;
#[cfg(feature = "serde")]
pub(crate) use json::write_matrix;
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};
use strict_num::{
    FiniteF32,
    PositiveF32,
};

#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
pub(crate) enum ColorMatrixType {
    Matrix([[FiniteF32; 5]; 4]),
    Saturate(PositiveF32),
    HueRotate(FiniteF32),
    LuminanceToAlpha,
}

impl IsDefault for ColorMatrixType {}

impl Default for ColorMatrixType {
    fn default() -> Self {
        Self::identity()
    }
}

impl ColorMatrixType {
    fn matrix(matrix: [[f32; 5]; 4]) -> Self {
        Self::Matrix(matrix.map(|row| row.map(|element| ff32!(element))))
    }

    fn identity() -> Self {
        Self::matrix([
            [1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0, 0.0],
        ])
    }
}

/// The color matrix filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct ColorMatrix {
    pub(crate) input: Option<FilterInput>,
    pub(crate) kind: ColorMatrixType,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(ColorMatrix {
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
    input {
        /// The rows for red, green, blue and alpha or the name of a matrix. The
        /// last number of a row is added to the result.
        "matrix" => [kind] as MatrixRows,
        /// Changes the saturation. `1` keeps the colors.
        "saturate" => [kind] with |Number(amount)| [ColorMatrixType::Saturate(amount)],
        /// Rotates the hue by an angle in degrees.
        "hue_rotate" => [kind] with |Number(angle)| [ColorMatrixType::HueRotate(angle)],
    }
});

impl ColorMatrix {
    /// Creates a new [`ColorMatrix`] primitive.
    pub(crate) fn new(input: Option<FilterInput>) -> Self {
        ColorMatrix {
            input,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        let mut color_matrix = ElementWriter::new(f, "feColorMatrix")?
            .write(|out| self.region.fmt(out))?
            .attr("in", self.input.map(|x| (x,)))?;

        color_matrix = match self.kind {
            ColorMatrixType::Matrix(matrix) => {
                let values = matrix.iter().flatten().map(FiniteF32::get);
                color_matrix
                    .attr("type", "matrix")?
                    .write_attr("values", |out| write_floats(out, values))
            }
            ColorMatrixType::Saturate(value) => {
                color_matrix.attr("type", "saturate")?.attr("values", value)
            }
            ColorMatrixType::HueRotate(value) => color_matrix
                .attr("type", "hueRotate")?
                .attr("values", value),
            ColorMatrixType::LuminanceToAlpha => color_matrix.attr("type", "luminanceToAlpha"),
        }?;

        color_matrix
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, ColorMatrix> {
    /// Sets an explicit `4x5` color transformation matrix.
    ///
    /// The values are in row-major order.
    pub fn matrix(self, matrix: [[f32; 5]; 4]) -> Self {
        self.set(|colors| colors.kind = ColorMatrixType::matrix(matrix))
    }

    /// Applies a saturation adjustment.
    pub fn saturate(self, amount: f32) -> Self {
        self.set(|colors| colors.kind = ColorMatrixType::Saturate(pf32!(amount)))
    }

    /// Applies a hue rotation.
    ///
    /// The angle is in degrees.
    pub fn hue_rotate(self, angle: f32) -> Self {
        self.set(|colors| colors.kind = ColorMatrixType::HueRotate(ff32!(angle)))
    }

    /// Converts luminance values to alpha.
    pub fn luminance_to_alpha(self) -> Self {
        self.set(|colors| colors.kind = ColorMatrixType::LuminanceToAlpha)
    }

    /// Resets the color matrix to the identity transform.
    pub fn identity(self) -> Self {
        self.set(|colors| colors.kind = ColorMatrixType::identity())
    }

    /// Sets the color interpolation space used during filtering.
    pub fn color_interpolation(self, value: ColorInterpolation) -> Self {
        self.set(|colors| colors.color_interpolation = value)
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::ColorMatrixType;
    use crate::{
        json::{
            FromJson,
            Number,
            Values,
            from_name,
            impl_deserialize,
            schema::impl_schema,
        },
        utils::IsDefault,
    };
    use serde::{
        Deserialize,
        de::{
            SeqAccess,
            value::SeqAccessDeserializer,
        },
        ser::SerializeMap,
    };
    use strict_num::FiniteF32;

    /// Writes a color matrix with the key of its method unless it is the
    /// default.
    pub(crate) fn write_matrix<M>(kind: &ColorMatrixType, object: &mut M) -> Result<(), M::Error>
    where
        M: SerializeMap,
    {
        if kind.is_default() {
            return Ok(());
        }

        match *kind {
            ColorMatrixType::Matrix(rows) => {
                object.serialize_entry("matrix", &rows.map(|row| row.map(Number)))
            }
            ColorMatrixType::Saturate(amount) => {
                object.serialize_entry("saturate", &Number(amount))
            }
            ColorMatrixType::HueRotate(angle) => {
                object.serialize_entry("hue_rotate", &Number(angle))
            }
            ColorMatrixType::LuminanceToAlpha => {
                object.serialize_entry("matrix", "luminance_to_alpha")
            }
        }
    }

    /// The name of a color matrix.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
    enum MatrixName {
        /// Keeps the colors.
        Identity,
        /// Turns the luminance into the alpha channel.
        LuminanceToAlpha,
    }

    /// The rows for red, green, blue and alpha. The last number of a row is
    /// added to the result.
    type Rows = Values<Values<Number<FiniteF32>, 5>, 4>;

    /// The rows of a color matrix or the name of a matrix.
    pub(super) struct MatrixRows(pub(super) ColorMatrixType);

    impl_deserialize!([] MatrixRows);

    impl FromJson for MatrixRows {
        const EXPECTED: &'static str =
            r#"4 rows with 5 numbers, "identity" or "luminance_to_alpha""#;

        fn from_text(text: &str) -> Option<Self> {
            Some(Self(match from_name(text)? {
                MatrixName::Identity => ColorMatrixType::default(),
                MatrixName::LuminanceToAlpha => ColorMatrixType::LuminanceToAlpha,
            }))
        }

        fn from_list<'de, A>(list: A) -> Result<Self, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let Values(rows) = Rows::deserialize(SeqAccessDeserializer::new(list))?;
            let rows = rows.map(|Values(row)| row.map(|Number(value)| value));
            Ok(Self(ColorMatrixType::Matrix(rows)))
        }
    }

    impl_schema!("ColorMatrix" [] MatrixRows, |generator| json_schema!({
        "anyOf": [generator.subschema_for::<Rows>(), generator.subschema_for::<MatrixName>()],
    }));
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
        ctx.color_matrix(None)
            .luminance_to_alpha()
            .x(0.5)
            .y(0.6)
            .width(110)
            .height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feColorMatrix type="luminanceToAlpha" x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.color_matrix(None);

        assert_xml(
            ctx.to_string(),
            r#"<feColorMatrix type="matrix" values="1 0 0 0 0 0 1 0 0 0 0 0 1 0 0 0 0 0 1 0" result="result-1" />"#,
        );
    }

    #[test]
    fn renders_with_explicit_matrix() {
        let ctx = FilterContext::default();

        ctx.color_matrix(None).matrix([
            [1.0, 0.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 0.0, 2.0],
            [0.0, 0.0, 1.0, 0.0, 3.0],
            [0.0, 0.0, 0.0, 1.0, 4.0],
        ]);

        assert_xml(
            ctx.to_string(),
            r#"<feColorMatrix type="matrix" values="1 0 0 0 1 0 1 0 0 2 0 0 1 0 3 0 0 0 1 4" result="result-1" />"#,
        );
    }

    #[test]
    fn renders_saturate_type() {
        let ctx = FilterContext::default();
        ctx.color_matrix(None).saturate(0.5);

        assert_xml(
            ctx.to_string(),
            r#"<feColorMatrix type="saturate" values="0.5" result="result-1" />"#,
        );
    }

    #[test]
    fn renders_hue_rotate_type() {
        let ctx = FilterContext::default();
        ctx.color_matrix(None).hue_rotate(30.0);

        assert_xml(
            ctx.to_string(),
            r#"<feColorMatrix type="hueRotate" values="30" result="result-1" />"#,
        );
    }

    #[test]
    fn renders_luminance_to_alpha_type() {
        let ctx = FilterContext::default();
        ctx.color_matrix(None).luminance_to_alpha();

        assert_xml(
            ctx.to_string(),
            r#"<feColorMatrix type="luminanceToAlpha" result="result-1" />"#,
        );
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_graphic();
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.color_matrix(input)
            .luminance_to_alpha()
            .color_interpolation(color_interpolation);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feColorMatrix
    type="luminanceToAlpha"
    in="{input}"
    color-interpolation-filters="{color_interpolation}"
    result="result-1"
/>
"#
            ),
        );
    }
}
