use crate::{
    filters::{
        FilterRegion,
        FilterRegionConfig,
        HasFilterRegion,
        context::FilterContext,
        primitives::FilterPrimitive,
    },
    primitives::{
        ColorInterpolation,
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
use std::{
    fmt::{
        Display,
        Formatter,
    },
    hash::Hash,
};

/// The container for one or more [`FilterPrimitive`].
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct Filter {
    filter_units: FilterUnits,
    primitive_units: PrimitiveUnits,
    primitives: Vec<FilterPrimitive>,
    region: FilterRegion,
    #[default(ColorInterpolation::LinearRgb)]
    color_interpolation: ColorInterpolation,
    /// How far the effect reaches outside the element (top, right, bottom,
    /// left). Only set by the presets.
    extent: Option<[u32; 4]>,
}

impl Filter {
    /// Creates a new [`Filter`] by executing a builder function on a fresh
    /// [`FilterContext`].
    ///
    /// The provided closure receives a mutable reference to a
    /// [`FilterContext`], which is used to construct and configure filter
    /// primitives.
    ///
    /// # Note
    /// Primitives are deduplicated automatically by the context, so
    /// extra care is needed when defining multiple instances of similar filter
    /// primitives, expecting them to use the result of the previous filter
    /// primitive as their input.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let filter = Filter::new(|ctx| {
    ///     let background = ctx.flood().color(Color::rgb(255, 255, 0)).finish();
    ///
    ///     ctx.gaussian_blur()
    ///         .input(background)
    ///         .std_deviation(5.0)
    ///         .finish();
    /// });
    /// ```
    pub fn new<T>(build: T) -> Self
    where
        T: FnOnce(&mut FilterContext),
    {
        Filter {
            primitives: {
                let mut ctx = FilterContext::default();
                build(&mut ctx);
                ctx.into_primitives()
            },
            ..Default::default()
        }
    }

    /// Creates a preset filter.
    pub(crate) fn preset<T>(build: T) -> Self
    where
        T: FnOnce(&mut FilterContext),
    {
        Filter {
            extent: Some([0; 4]),
            ..Self::new(build)
        }
    }

    /// Sets how far the effect reaches outside the element.
    pub(crate) fn extent(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        let units = |value: f32| value.max(0.0).ceil() as u32;
        self.extent = Some([units(top), units(right), units(bottom), units(left)]);
        self
    }

    /// Returns the extent of a preset whose region is unset.
    fn preset_extent(&self) -> Option<[u32; 4]> {
        self.extent
            .filter(|_| self.region.is_default() && self.filter_units.is_default())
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
        self.preset_reach().unwrap_or_else(|| {
            self.region
                .outset(self.filter_units, width, height, viewport)
        })
    }

    /// Returns how far a preset whose region is unset reaches outside an
    /// element.
    ///
    /// Returns `None` if the filter is not a preset with an unset region.
    pub(crate) fn preset_reach(&self) -> Option<Rect<f32>> {
        self.preset_extent().map(|[top, right, bottom, left]| {
            Rect::from_values(top as f32, right as f32, bottom as f32, left as f32)
        })
    }

    /// Returns a copy of the filter with its region sized to an element of
    /// the given size. The region of the copy is in user space units.
    ///
    /// Returns `None` if the region is not sized to the element.
    pub(crate) fn sized(&self, width: f32, height: f32) -> Option<Filter> {
        if !self.has_sized_region() {
            return None;
        }

        let [top, right, bottom, left] = self.extent?.map(|reach| reach as f32);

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
            extent: None,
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
        // reach of chained effects add up
        self.extent = if self.primitives.is_empty() {
            next.extent
        } else {
            match (self.extent, next.extent) {
                (Some([t1, r1, b1, l1]), Some([t2, r2, b2, l2])) => {
                    Some([t1 + t2, r1 + r2, b1 + b2, l1 + l2])
                }
                _ => None,
            }
        };
        self.filter_units = next.filter_units;
        self.primitive_units = next.primitive_units;
        self.region = next.region;
        self.color_interpolation = next.color_interpolation;
        self.primitives.extend(next.primitives);

        self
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
    fn region_mut(&mut self) -> &mut FilterRegion {
        &mut self.region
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
            .attr_if(
                "color-interpolation-filters",
                (&self.color_interpolation,),
                self.color_interpolation != ColorInterpolation::LinearRgb,
            )?
            .content(|out| {
                self.primitives
                    .iter()
                    .try_for_each(|primitive| primitive.fmt(out))
            })?
            .close()
    }
}

//

impl From<Vec<Filter>> for Filter {
    #[inline]
    fn from(value: Vec<Filter>) -> Self {
        let mut filter = Filter::default();

        for next in value {
            filter = filter.append(next);
        }

        filter
    }
}

impl<const N: usize> From<[Filter; N]> for Filter {
    #[inline]
    fn from(value: [Filter; N]) -> Self {
        let mut filter = Filter::default();

        for next in value {
            filter = filter.append(next);
        }

        filter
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
            ctx.flood().finish();
            ctx.gaussian_blur().finish();
        });
        let flood = &filter.primitives[0];
        let blur = &filter.primitives[1];

        assert_xml(
            filter.to_string(),
            format!(
                r#"
<filter id="{}">
    {flood}
    {blur}
</filter>
"#,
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
    fn appends_filter() {
        let filter = Filter::from(vec![
            Filter::new(|ctx| {
                ctx.flood().finish();
            }),
            Filter::new(|ctx| {
                ctx.gaussian_blur().finish();
            }),
            Filter::new(|ctx| {
                ctx.flood().finish();
            }),
        ]);
        let primitives = &filter.primitives;

        assert_xml(
            filter.to_string(),
            format!(
                r#"
<filter id="{}">
    {}{}{}
</filter>
"#,
                filter.iri(),
                primitives[0],
                primitives[1],
                primitives[2]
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
            ctx.gaussian_blur().std_deviation(5.0).finish();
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
