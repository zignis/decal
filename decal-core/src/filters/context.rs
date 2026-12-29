use crate::{
    filters::primitives::{
        Blend,
        ColorMatrix,
        ComponentTransfer,
        Composite,
        ConvolveMatrix,
        DiffuseLighting,
        DisplacementMap,
        DropShadow,
        FilterPrimitive,
        Flood,
        GaussianBlur,
        Image,
        Merge,
        MergeInputs,
        Morphology,
        Offset,
        PrimitiveBuilder,
        SpecularLighting,
        Tile,
        Turbulence,
    },
    primitives::{
        FilterInput,
        LightSource,
    },
};
use std::cell::RefCell;

/// The primitives of a custom filter.
///
/// # Reference
///
/// <https://www.w3.org/TR/filter-effects-1/#FilterPrimitivesOverview>
#[derive(Debug, Default)]
pub struct FilterContext(pub(crate) RefCell<Vec<FilterPrimitive>>);

impl FilterContext {
    /// Returns the filtered element as an input.
    pub fn source_graphic(&self) -> FilterInput {
        FilterInput::SOURCE_GRAPHIC
    }

    /// Returns the alpha channel of the filtered element as an input.
    pub fn source_alpha(&self) -> FilterInput {
        FilterInput::SOURCE_ALPHA
    }

    /// Adds a [`Flood`] filter primitive.
    pub fn flood(&self) -> PrimitiveBuilder<'_, Flood> {
        self.add(Flood::default())
    }

    /// Adds an [`Image`] filter primitive.
    pub fn image(&self, href: &str) -> PrimitiveBuilder<'_, Image> {
        self.add(Image::new(href))
    }

    /// Adds a [`GaussianBlur`] filter primitive.
    pub fn gaussian_blur<T>(&self, input: T) -> PrimitiveBuilder<'_, GaussianBlur>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(GaussianBlur::new(input.into()))
    }

    /// Adds a [`Turbulence`] filter primitive.
    pub fn turbulence(&self) -> PrimitiveBuilder<'_, Turbulence> {
        self.add(Turbulence::default())
    }

    /// Adds a [`ColorMatrix`] filter primitive.
    pub fn color_matrix<T>(&self, input: T) -> PrimitiveBuilder<'_, ColorMatrix>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(ColorMatrix::new(input.into()))
    }

    /// Adds a [`ComponentTransfer`] filter primitive.
    pub fn component_transfer<T>(&self, input: T) -> PrimitiveBuilder<'_, ComponentTransfer>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(ComponentTransfer::new(input.into()))
    }

    /// Adds a [`DisplacementMap`] filter primitive.
    pub fn displacement_map<T, U>(&self, input: T, map: U) -> PrimitiveBuilder<'_, DisplacementMap>
    where
        T: Into<Option<FilterInput>>,
        U: Into<Option<FilterInput>>,
    {
        self.add(DisplacementMap::new(input.into(), map.into()))
    }

    /// Adds a [`Composite`] filter primitive.
    pub fn composite<T, U>(&self, input: T, input2: U) -> PrimitiveBuilder<'_, Composite>
    where
        T: Into<Option<FilterInput>>,
        U: Into<Option<FilterInput>>,
    {
        self.add(Composite::new(input.into(), input2.into()))
    }

    /// Adds a [`Blend`] filter primitive.
    pub fn blend<T, U>(&self, input: T, input2: U) -> PrimitiveBuilder<'_, Blend>
    where
        T: Into<Option<FilterInput>>,
        U: Into<Option<FilterInput>>,
    {
        self.add(Blend::new(input.into(), input2.into()))
    }

    /// Adds a [`Merge`] filter primitive.
    ///
    /// Inputs of the same type are passed as an array / [`Vec`]; and inputs of
    /// different types are passed as a tuple of up to 8 or converted to
    /// [`FilterInput`] for an array.
    pub fn merge<T>(&self, inputs: T) -> PrimitiveBuilder<'_, Merge>
    where
        T: MergeInputs,
    {
        self.add(Merge::new(inputs.into_inputs()))
    }

    /// Adds a [`SpecularLighting`] filter primitive.
    pub fn specular_lighting<T>(
        &self,
        input: T,
        light_source: LightSource,
    ) -> PrimitiveBuilder<'_, SpecularLighting>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(SpecularLighting::new(input.into(), light_source))
    }

    /// Adds a [`DiffuseLighting`] filter primitive.
    pub fn diffuse_lighting<T>(
        &self,
        input: T,
        light_source: LightSource,
    ) -> PrimitiveBuilder<'_, DiffuseLighting>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(DiffuseLighting::new(input.into(), light_source))
    }

    /// Adds a [`ConvolveMatrix`] filter primitive.
    pub fn convolve_matrix<T>(
        &self,
        input: T,
        kernel_matrix: Vec<f32>,
    ) -> PrimitiveBuilder<'_, ConvolveMatrix>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(ConvolveMatrix::new(input.into(), kernel_matrix))
    }

    /// Adds a [`DropShadow`] filter primitive.
    pub fn drop_shadow<T>(&self, input: T) -> PrimitiveBuilder<'_, DropShadow>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(DropShadow::new(input.into()))
    }

    /// Adds a [`Morphology`] filter primitive.
    pub fn morphology<T>(&self, input: T) -> PrimitiveBuilder<'_, Morphology>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(Morphology::new(input.into()))
    }

    /// Adds an [`Offset`] filter primitive.
    pub fn offset<T>(&self, input: T) -> PrimitiveBuilder<'_, Offset>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(Offset::new(input.into()))
    }

    /// Adds a [`Tile`] filter primitive.
    pub fn tile<T>(&self, input: T) -> PrimitiveBuilder<'_, Tile>
    where
        T: Into<Option<FilterInput>>,
    {
        self.add(Tile::new(input.into()))
    }

    fn add<T>(&self, primitive: T) -> PrimitiveBuilder<'_, T>
    where
        T: Into<FilterPrimitive>,
    {
        let mut primitives = self.0.borrow_mut();
        primitives.push(primitive.into());
        PrimitiveBuilder::new(self, primitives.len() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        filters::{
            FilterRegionConfig,
            filter::write_primitives,
        },
        primitives::Length,
    };
    use std::fmt::{
        Display,
        Formatter,
    };

    impl Display for FilterContext {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            write_primitives(&self.0.borrow(), f)
        }
    }

    #[test]
    fn defaults_to_empty_context() {
        assert!(FilterContext::default().to_string().is_empty());
    }

    #[test]
    fn primitives_keep_the_order_of_the_calls() {
        let ctx = FilterContext::default();
        let blur = ctx.gaussian_blur(ctx.source_alpha());
        let offset = ctx.offset(ctx.tile(&blur));
        ctx.blend(offset, blur);

        assert_eq!(
            ctx.to_string(),
            concat!(
                r#"<feGaussianBlur in="SourceAlpha" result="result-1" />"#,
                r#"<feTile in="result-1" result="result-2" />"#,
                r#"<feOffset in="result-2" result="result-3" />"#,
                r#"<feBlend in="result-3" in2="result-1" result="result-4" />"#,
            )
        );
    }

    #[test]
    fn changes_a_primitive_after_another_was_added() {
        let ctx = FilterContext::default();
        let blur = ctx.gaussian_blur(None);
        ctx.offset(&blur);
        blur.std_deviation(2.0).x(4);

        assert_eq!(
            ctx.to_string(),
            concat!(
                r#"<feGaussianBlur x="4" stdDeviation="2" result="result-1" />"#,
                r#"<feOffset in="result-1" result="result-2" />"#,
            )
        );
    }

    #[test]
    fn keeps_explicit_region_of_primitives() {
        let ctx = FilterContext::default();
        ctx.tile(None)
            .x(Length::percent(-10.0))
            .width(Length::percent(120.0))
            .y(1)
            .y(None);

        assert_eq!(
            ctx.to_string(),
            r#"<feTile x="-10%" width="120%" result="result-1" />"#
        );
    }
}
