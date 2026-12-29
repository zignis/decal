use std::fmt::{
    Display,
    Formatter,
};

#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
pub(crate) enum FilterInputInner {
    SourceGraphic,
    SourceAlpha,
    /// The primitive at a position of the filter.
    Result(usize),
}

/// The input of a filter primitive.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
pub struct FilterInput(pub(crate) FilterInputInner);

impl FilterInput {
    pub(crate) const SOURCE_GRAPHIC: Self = Self(FilterInputInner::SourceGraphic);
    pub(crate) const SOURCE_ALPHA: Self = Self(FilterInputInner::SourceAlpha);

    /// Creates an input for the primitive at a position of the filter.
    pub(crate) const fn result(idx: usize) -> Self {
        Self(FilterInputInner::Result(idx))
    }

    /// Moves the position of the primitive.
    pub(crate) fn shift(&mut self, count: usize) {
        if let FilterInputInner::Result(idx) = &mut self.0 {
            *idx += count;
        }
    }
}

impl Display for FilterInput {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            FilterInputInner::SourceGraphic => f.write_str("SourceGraphic"),
            FilterInputInner::SourceAlpha => f.write_str("SourceAlpha"),
            FilterInputInner::Result(idx) => write!(f, "result-{}", idx + 1),
        }
    }
}
