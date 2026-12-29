use crate::{
    filters::FilterRegion,
    macros::properties,
    primitives::FilterInput,
    utils::ElementWriter,
};
use std::fmt::{
    Display,
    Formatter,
};

/// The tile filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Clone, Default)]
pub struct Tile {
    pub(crate) input: Option<FilterInput>,
    pub(crate) region: FilterRegion,
}

properties!(Tile {});

impl Tile {
    /// Creates a new [`Tile`] primitive.
    pub(crate) fn new(input: Option<FilterInput>) -> Self {
        Tile {
            input,
            ..Default::default()
        }
    }

    /// Writes the element with a name for its result.
    pub(crate) fn write_xml(&self, f: &mut Formatter<'_>, result: FilterInput) -> std::fmt::Result {
        ElementWriter::new(f, "feTile")?
            .write(|out| self.region.fmt(out))?
            .attr("in", self.input.map(|x| (x,)))?
            .attr("result", (result,))?
            .close()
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
        ctx.tile(None).x(0.5).y(0.6).width(110).height(120);

        assert_xml(
            ctx.to_string(),
            r#"<feTile x="0.5" y="0.6" width="110" height="120" result="result-1" />"#,
        );
    }

    #[test]
    fn renders() {
        let ctx = FilterContext::default();
        ctx.tile(None);

        assert_xml(ctx.to_string(), r#"<feTile result="result-1" />"#);
    }

    #[test]
    fn renders_with_attrs() {
        let ctx = FilterContext::default();
        let input = ctx.source_alpha();
        ctx.tile(input);

        assert_xml(
            ctx.to_string(),
            format!(r#"<feTile in="{input}" result="result-1" />"#),
        );
    }
}
