use crate::{
    filters::{
        FilterRegion,
        primitives::PrimitiveBuilder,
    },
    macros::{
        ff32,
        properties,
    },
    primitives::FilterInput,
    utils::ElementWriter,
};
use std::fmt::{
    Display,
    Formatter,
};
use strict_num::FiniteF32;

/// The offset filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, Default)]
pub struct Offset {
    pub(crate) input: Option<FilterInput>,
    dx: FiniteF32,
    dy: FiniteF32,
    pub(crate) region: FilterRegion,
}

properties!(Offset {
    /// The horizontal offset.
    "dx" => [dx] as Number,
    /// The vertical offset.
    "dy" => [dy] as Number,
});

impl Offset {
    /// Creates a new [`Offset`] primitive.
    pub(crate) fn new(input: Option<FilterInput>) -> Self {
        Offset {
            input,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feOffset")?
            .write(|out| self.region.fmt(out))?
            .attr("in", self.input.map(|x| (x,)))?
            .attr_if("dx", self.dx, self.dx.get() != 0.0)?
            .attr_if("dy", self.dy, self.dy.get() != 0.0)?
            .attr("result", (result,))?
            .close()
    }
}

impl PrimitiveBuilder<'_, Offset> {
    /// Sets the horizontal offset.
    pub fn dx(self, dx: f32) -> Self {
        self.set(|offset| offset.dx = ff32!(dx))
    }

    /// Sets the vertical offset.
    pub fn dy(self, dy: f32) -> Self {
        self.set(|offset| offset.dy = ff32!(dy))
    }
}

#[cfg(test)]
mod tests {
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
        ctx.offset(None).x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feOffset x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.offset(None);

        assert_xml(ctx.to_string(), r#"<feOffset result="result-1" />"#);
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_graphic();
        ctx.offset(input).dx(2.5).dy(4.5);

        assert_xml(
            ctx.to_string(),
            format!(r#"<feOffset in="{input}" dx="2.5" dy="4.5" result="result-1" />"#),
        );
    }
}
