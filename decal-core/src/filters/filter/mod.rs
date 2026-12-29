use crate::{
    filters::{
        FilterRegion,
        FilterRegionConfig,
        HasFilterRegion,
        context::FilterContext,
        presets::Preset,
        primitives::FilterPrimitive,
    },
    macros::properties,
    primitives::{
        ColorInterpolation,
        FilterInput,
        FilterUnits,
        PrimitiveUnits,
        Rect,
        Size,
    },
    svg::ResourceIri,
    utils::{
        ElementWriter,
        IsDefault,
    },
};
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};

#[cfg(feature = "serde")]
mod json;

/// The container for one or more filter primitives.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct Filter {
    pub(crate) filter_units: FilterUnits,
    pub(crate) primitive_units: PrimitiveUnits,
    pub(crate) primitives: Vec<FilterPrimitive>,
    pub(crate) region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    pub(crate) color_interpolation: ColorInterpolation,
    /// The presets that the filter is made of. Empty for custom filters.
    pub(crate) presets: Vec<Preset>,
}

properties!(Filter {
    /// The coordinate system of the filter region.
    "filter_units" => [filter_units],
    /// The coordinate system of the primitives.
    "primitive_units" => [primitive_units],
    /// The color space of the calculations.
    "color_interpolation" => [color_interpolation],
});

impl Filter {
    /// Creates a custom filter.
    ///
    /// The closure adds primitives with the methods of [`FilterContext`]. A
    /// primitive can be the input of the primitives after it, and the last one
    /// is the output of the filter.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let glow = Filter::new(|ctx| {
    ///     let halo = ctx.gaussian_blur(ctx.source_graphic()).std_deviation(5.0);
    ///
    ///     ctx.merge((halo, ctx.source_graphic()));
    /// });
    /// ```
    pub fn new<T>(build: T) -> Self
    where
        T: FnOnce(&FilterContext),
    {
        let ctx = FilterContext::default();
        build(&ctx);

        Filter {
            primitives: ctx.0.into_inner(),
            ..Default::default()
        }
    }

    /// Creates a preset filter.
    pub(crate) fn preset<T>(preset: Preset, build: T) -> Self
    where
        T: FnOnce(&FilterContext),
    {
        Filter {
            presets: vec![preset],
            ..Self::new(build)
        }
    }

    /// Returns the extent of a preset whose region is unset.
    fn preset_extent(&self) -> Option<[u32; 4]> {
        if self.presets.is_empty() || !self.region.is_default() || !self.filter_units.is_default() {
            return None;
        }

        // reach of chained effects add up
        let mut extent = [0_u32; 4];

        for preset in &self.presets {
            for (total, reach) in extent.iter_mut().zip(preset.extent()) {
                *total = total.saturating_add(reach);
            }
        }

        Some(extent)
    }

    /// Returns `true` if the filter region is sized to the element.
    pub(crate) fn has_sized_region(&self) -> bool {
        self.preset_extent()
            .is_some_and(|extent| extent.iter().any(|&reach| reach > 0))
    }

    /// Returns `true` if the filter has no primitives.
    pub(crate) fn is_empty(&self) -> bool {
        self.primitives.is_empty()
    }

    /// Returns how far the filter reaches outside an element of the given size.
    /// Percentages are resolved against `viewport` in user space units.
    pub(crate) fn reach(&self, width: f32, height: f32, viewport: Size<f32>) -> Rect<f32> {
        match self.preset_reach() {
            Some(reach) => reach,
            None => self
                .region
                .outset(self.filter_units, width, height, viewport),
        }
    }

    /// Returns how far a preset whose region is unset reaches outside an
    /// element.
    ///
    /// Returns `None` if the filter is not a preset with an unset region.
    pub(crate) fn preset_reach(&self) -> Option<Rect<f32>> {
        let [top, right, bottom, left] = self.preset_extent()?;
        Some(Rect::from_values(
            top as f32,
            right as f32,
            bottom as f32,
            left as f32,
        ))
    }

    /// Returns a copy of the filter with its region sized to an element of
    /// the given size. The region of the copy is in user space units.
    ///
    /// Returns `None` if the region is not sized to the element.
    pub(crate) fn sized(&self, width: f32, height: f32) -> Option<Filter> {
        if !self.has_sized_region() {
            return None;
        }

        let (top, right, bottom, left) = self.preset_reach()?.tuple();

        Some(self.with_user_region(FilterRegion::user_space(
            -left,
            -top,
            width + left + right,
            height + top + bottom,
        )))
    }

    /// Returns a copy of the filter with the given region in user space units.
    pub(crate) fn with_user_region(&self, region: FilterRegion) -> Filter {
        Filter {
            filter_units: FilterUnits::UserSpaceOnUse,
            region,
            presets: Vec::new(),
            ..self.clone()
        }
    }

    /// Sets the coordinate system used for interpreting the filter region.
    pub fn filter_units<I>(mut self, value: I) -> Self
    where
        I: Into<Option<FilterUnits>>,
    {
        self.filter_units = value.into().unwrap_or_default();
        self
    }

    /// Sets the coordinate system used for interpreting filter primitive
    /// subregions.
    pub fn primitive_units<I>(mut self, value: I) -> Self
    where
        I: Into<Option<PrimitiveUnits>>,
    {
        self.primitive_units = value.into().unwrap_or_default();
        self
    }

    /// Sets the color interpolation space used during filter evaluation.
    pub fn color_interpolation(mut self, value: ColorInterpolation) -> Self {
        self.color_interpolation = value;
        self
    }

    /// Appends another filter into this filter. Metadata is overwritten by the
    /// appended filter.
    fn append(mut self, next: Filter) -> Self {
        // chains with a custom filter are custom filters
        if self.primitives.is_empty() {
            self.presets = next.presets;
        } else if self.presets.is_empty() || next.presets.is_empty() {
            self.presets.clear();
        } else {
            self.presets.extend(next.presets);
        }

        self.filter_units = next.filter_units;
        self.primitive_units = next.primitive_units;
        self.region = next.region;
        self.color_interpolation = next.color_interpolation;

        let count = self.primitives.len();

        for mut primitive in next.primitives {
            primitive.shift_inputs(count);
            self.primitives.push(primitive);
        }

        self
    }

    /// Joins filters into a single one that applies them in order.
    fn chain<I>(filters: I) -> Self
    where
        I: IntoIterator<Item = Filter>,
    {
        filters.into_iter().fold(Self::default(), Self::append)
    }

    /// Returns the URL of all image filter primitives
    pub(crate) fn image_refs(&self) -> Vec<String> {
        let mut image_refs = Vec::new();

        for primitive in &self.primitives {
            if let FilterPrimitive::Image(image) = primitive {
                image_refs.push(image.href().to_string());
            }
        }

        image_refs
    }
}

impl HasFilterRegion for Filter {
    fn set_region<F>(mut self, change: F) -> Self
    where
        F: FnOnce(&mut FilterRegion),
    {
        change(&mut self.region);
        self
    }
}

impl FilterRegionConfig for Filter {}
impl IsDefault for Filter {}
impl ResourceIri for Filter {}

impl Display for Filter {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "filter")?
            .write(|out| self.region.fmt(out))?
            .attr("id", (self.iri(),))?
            .attr_if(
                "filterUnits",
                (&self.filter_units,),
                !self.filter_units.is_default(),
            )?
            .attr_if(
                "primitiveUnits",
                (&self.primitive_units,),
                !self.primitive_units.is_default(),
            )?
            .attrs(self.color_interpolation.filter_attr())?
            .content(|out| write_primitives(&self.primitives, out))?
            .close()
    }
}

/// Writes the primitives with names for their results.
pub(super) fn write_primitives(
    primitives: &[FilterPrimitive],
    f: &mut Formatter<'_>,
) -> std::fmt::Result {
    for (idx, primitive) in primitives.iter().enumerate() {
        primitive.write_xml(f, FilterInput::result(idx))?;
    }

    Ok(())
}

//

impl From<Vec<Filter>> for Filter {
    #[inline]
    fn from(value: Vec<Filter>) -> Self {
        Self::chain(value)
    }
}

impl<const N: usize> From<[Filter; N]> for Filter {
    #[inline]
    fn from(value: [Filter; N]) -> Self {
        Self::chain(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;

    #[test]
    fn renders_with_no_primitives() {
        let filter = Filter::new(|_| {});
        assert_xml(
            filter.to_string(),
            format!(r#"<filter id="{}"></filter>"#, filter.iri()),
        );
    }

    #[test]
    fn renders_with_filter_region() {
        let filter = Filter::new(|_| {}).x(0.5).y(0.6).width(110).height(120);
        assert_xml(
            filter.to_string(),
            format!(
                r#"<filter id="{}" x="0.5" y="0.6" width="110" height="120"></filter>"#,
                filter.iri()
            ),
        );
    }

    #[test]
    fn renders() {
        let filter = Filter::new(|ctx| {
            ctx.flood();
            ctx.gaussian_blur(None);
        });

        assert_xml(
            filter.to_string(),
            format!(
                r##"
<filter id="{}">
    <feFlood flood-color="rgb(0,0,0)" result="result-1" />
    <feGaussianBlur result="result-2" />
</filter>
"##,
                filter.iri()
            ),
        );
    }

    #[test]
    fn renders_with_attrs() {
        let filter_units = FilterUnits::UserSpaceOnUse;
        let primitive_units = PrimitiveUnits::ObjectBoundingBox;
        let color_interpolation = ColorInterpolation::SRgb;
        let filter = Filter::new(|_| {})
            .filter_units(filter_units)
            .primitive_units(primitive_units)
            .color_interpolation(color_interpolation);

        assert_xml(
            filter.to_string(),
            format!(
                r#"
<filter
    id="{}"
    filterUnits="{filter_units}"
    primitiveUnits="{primitive_units}"
    color-interpolation-filters="{color_interpolation}">
</filter>
"#,
                filter.iri()
            ),
        );
    }

    #[test]
    fn appended_filters_keep_their_inputs() {
        let glow = Filter::new(|ctx| {
            let halo = ctx.gaussian_blur(ctx.source_alpha());
            let light = ctx.composite(ctx.flood(), &halo);
            ctx.merge((halo, light));
        });

        let offset = Filter::new(|ctx| {
            ctx.offset(None);
        });

        let filter = Filter::from([offset, glow]);

        assert_xml(
            filter.to_string(),
            format!(
                r##"
<filter id="{}">
    <feOffset result="result-1" />
    <feGaussianBlur in="SourceAlpha" result="result-2" />
    <feFlood flood-color="rgb(0,0,0)" result="result-3" />
    <feComposite in="result-3" in2="result-2" result="result-4" />
    <feMerge result="result-5">
        <feMergeNode in="result-2" />
        <feMergeNode in="result-4" />
    </feMerge>
</filter>
"##,
                filter.iri()
            ),
        );
    }

    #[test]
    fn overwrites_metadata_from_last_filter() {
        let filter = Filter::from([Filter::new(|_| {}).x(-45), Filter::new(|_| {}).x(-30)]);

        assert_xml(
            filter.to_string(),
            format!(
                r#"
<filter id="{}" x="-30"></filter>
"#,
                filter.iri()
            ),
        );
    }

    #[test]
    fn sizes_region_of_drop_shadow_to_element() {
        let filter = Filter::drop_shadow(2.0, 4.0, 8.0, None).sized(100.0, 50.0);
        let filter = filter.expect("region should be sized");

        // reaches 3 std dev around the element
        assert_eq!(filter.filter_units, FilterUnits::UserSpaceOnUse);
        assert_eq!(
            filter.region,
            FilterRegion::user_space(-22.0, -20.0, 100.0 + 22.0 + 26.0, 50.0 + 20.0 + 28.0)
        );
    }

    #[test]
    fn sizes_region_of_chained_presets() {
        let filter = Filter::from([Filter::grayscale(1.0), Filter::blur(2.0), Filter::blur(1.0)]);
        assert_eq!(
            filter.sized(10.0, 10.0).unwrap().region,
            FilterRegion::user_space(-9.0, -9.0, 28.0, 28.0)
        );
    }

    #[test]
    fn keeps_default_region_of_local_effects() {
        assert!(Filter::grayscale(1.0).sized(10.0, 10.0).is_none());
    }

    #[test]
    fn keeps_region_of_custom_filters() {
        let custom = Filter::new(|ctx| {
            ctx.gaussian_blur(None).std_deviation(5.0);
        });

        assert!(custom.sized(10.0, 10.0).is_none());
        assert!(
            Filter::from([Filter::blur(5.0), custom])
                .sized(10.0, 10.0)
                .is_none()
        );
        assert!(Filter::blur(5.0).x(-0.5).sized(10.0, 10.0).is_none());
        assert!(
            Filter::blur(5.0)
                .filter_units(FilterUnits::UserSpaceOnUse)
                .sized(10.0, 10.0)
                .is_none()
        );
    }
}
