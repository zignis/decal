use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::properties,
    primitives::{
        ColorInterpolation,
        FilterInput,
    },
    utils::ElementWriter,
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};

/// The merge filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct Merge {
    pub(crate) inputs: Vec<FilterInput>,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
}

properties!(Merge {
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl Merge {
    /// Creates a new [`Merge`] primitive.
    ///
    /// The primitive produces no output without an input.
    pub(crate) fn new(inputs: Vec<FilterInput>) -> Self {
        Merge {
            inputs,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        if self.inputs.is_empty() {
            return Ok(());
        }

        ElementWriter::new(f, "feMerge")?
            .write(|out| self.region.fmt(out))?
            .attrs(self.color_interpolation.filter_attr())?
            .attr("result", (result,))?
            .content(|out| {
                for input in &self.inputs {
                    ElementWriter::new(out, "feMergeNode")?
                        .attr("in", (input,))?
                        .close()?;
                }

                Ok(())
            })?
            .close()
    }
}

/// The inputs of a [`Merge`] from bottom to top.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a list of filter inputs",
    note = "use a tuple for inputs with different types"
)]
pub trait MergeInputs {
    /// Returns the inputs as a list.
    fn into_inputs(self) -> Vec<FilterInput>;
}

impl<T> MergeInputs for Vec<T>
where
    T: Into<FilterInput>,
{
    fn into_inputs(self) -> Vec<FilterInput> {
        self.into_iter().map(Into::into).collect()
    }
}

impl<T, const N: usize> MergeInputs for [T; N]
where
    T: Into<FilterInput>,
{
    fn into_inputs(self) -> Vec<FilterInput> {
        self.map(Into::into).to_vec()
    }
}

macro_rules! impl_merge_inputs {
    ($(($($name:ident),+);)*) => {$(
        #[allow(non_snake_case)]
        impl<$($name),+> MergeInputs for ($($name,)+)
        where
            $($name: Into<FilterInput>,)+
        {
            fn into_inputs(self) -> Vec<FilterInput> {
                let ($($name,)+) = self;
                vec![$($name.into()),+]
            }
        }
    )*};
}

impl_merge_inputs! {
    (A, B);
    (A, B, C);
    (A, B, C, D);
    (A, B, C, D, E);
    (A, B, C, D, E, F);
    (A, B, C, D, E, F, G);
    (A, B, C, D, E, F, G, H);
}

impl PrimitiveBuilder<'_, Merge> {
    /// Sets the color interpolation space used when merging inputs.
    pub fn color_interpolation(self, value: ColorInterpolation) -> Self {
        self.set(|merge| merge.color_interpolation = value)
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
        let input = ctx.source_alpha();

        ctx.merge([input]).x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feMerge x="0.5" y="0.6" width="110" height="120" result="result-1">
    <feMergeNode in="{input}" />
</feMerge>
"#
            ),
        );
    }

    #[test]
    fn does_not_render_when_empty() {
        let ctx = FilterContext::default();
        ctx.merge(Vec::<FilterInput>::new());
        assert!(ctx.to_string().is_empty());
    }

    #[test]
    fn converts_different_primitives_for_an_array() {
        let ctx = FilterContext::default();
        let flood = ctx.flood();
        let tile = ctx.tile(None);
        let inputs = [FilterInput::from(&flood), FilterInput::from(&tile)];

        assert_eq!(inputs.into_inputs(), (flood, tile).into_inputs());
    }

    #[test]
    fn renders_with_single_input() {
        let ctx = FilterContext::default();
        let input = ctx.source_graphic();
        ctx.merge([input]);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feMerge result="result-1">
    <feMergeNode in="{input}" />
</feMerge>
"#
            ),
        );
    }

    #[test]
    fn renders_with_multiple_inputs() {
        let ctx = FilterContext::default();

        ctx.merge((
            ctx.source_graphic(),
            ctx.source_alpha(),
            ctx.source_alpha(),
            ctx.source_graphic(),
        ));

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feMerge result="result-1">
    <feMergeNode in="{}" />
    <feMergeNode in="{}" />
    <feMergeNode in="{}" />
    <feMergeNode in="{}" />
</feMerge>
"#,
                ctx.source_graphic(),
                ctx.source_alpha(),
                ctx.source_alpha(),
                ctx.source_graphic(),
            ),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_alpha();
        let color_interpolation = ColorInterpolation::SRgb;

        ctx.merge([input]).color_interpolation(color_interpolation);

        assert_xml(
            ctx.to_string(),
            format!(
                r#"
<feMerge color-interpolation-filters="{color_interpolation}" result="result-1">
    <feMergeNode in="{input}" />
</feMerge>
"#
            ),
        );
    }
}
