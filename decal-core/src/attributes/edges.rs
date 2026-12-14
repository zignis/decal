use crate::primitives::{
    Length,
    Rect,
    Size,
};

/// Values that can be expanded into four edges (using shorthands).
///
/// - `x`: all edges
/// - `(vertical, horizontal)`
/// - `(top, horizontal, bottom)`
/// - `(top, right, bottom, left)`
pub trait IntoEdges<L>
where
    L: Copy,
{
    /// Converts the value into four edges, or `None` to reset them.
    fn into_edges(self) -> Option<Rect<L>>;
}

impl<const AUTO: bool> IntoEdges<Length<AUTO, true>> for Option<Rect<Length<AUTO, true>>> {
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        self
    }
}

impl<const AUTO: bool> IntoEdges<Length<AUTO, true>> for Rect<Length<AUTO, true>> {
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        Some(self)
    }
}

impl<const AUTO: bool, T> IntoEdges<Length<AUTO, true>> for T
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        (self, self, self, self).into_edges()
    }
}

impl<const AUTO: bool, T> IntoEdges<Length<AUTO, true>> for (T, T)
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        let (vertical, horizontal) = self;
        (vertical, horizontal, vertical, horizontal).into_edges()
    }
}

impl<const AUTO: bool, T> IntoEdges<Length<AUTO, true>> for (T, T, T)
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        let (top, horizontal, bottom) = self;
        (top, horizontal, bottom, horizontal).into_edges()
    }
}

impl<const AUTO: bool, T> IntoEdges<Length<AUTO, true>> for (T, T, T, T)
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        let (top, right, bottom, left) = self;
        Some(Rect {
            top: top.into(),
            right: right.into(),
            bottom: bottom.into(),
            left: left.into(),
        })
    }
}

impl<const AUTO: bool, T> IntoEdges<Length<AUTO, true>> for [T; 2]
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        let [vertical, horizontal] = self;
        (vertical, horizontal).into_edges()
    }
}

impl<const AUTO: bool, T> IntoEdges<Length<AUTO, true>> for [T; 3]
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        let [top, horizontal, bottom] = self;
        (top, horizontal, bottom).into_edges()
    }
}

impl<const AUTO: bool, T> IntoEdges<Length<AUTO, true>> for [T; 4]
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_edges(self) -> Option<Rect<Length<AUTO, true>>> {
        let [top, right, bottom, left] = self;
        (top, right, bottom, left).into_edges()
    }
}

/// Values that can be expanded into a pair of lengths.
pub trait IntoPair<L>
where
    L: Copy,
{
    /// Converts the value into a pair, or `None` to reset it.
    fn into_pair(self) -> Option<(L, L)>;
}

impl<const AUTO: bool> IntoPair<Length<AUTO, true>> for Option<Size<Length<AUTO, true>>> {
    fn into_pair(self) -> Option<(Length<AUTO, true>, Length<AUTO, true>)> {
        self.map(|size| (size.width, size.height))
    }
}

impl<const AUTO: bool> IntoPair<Length<AUTO, true>> for Size<Length<AUTO, true>> {
    fn into_pair(self) -> Option<(Length<AUTO, true>, Length<AUTO, true>)> {
        Some((self.width, self.height))
    }
}

impl<const AUTO: bool, T> IntoPair<Length<AUTO, true>> for T
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_pair(self) -> Option<(Length<AUTO, true>, Length<AUTO, true>)> {
        Some((self.into(), self.into()))
    }
}

impl<const AUTO: bool, T> IntoPair<Length<AUTO, true>> for (T, T)
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_pair(self) -> Option<(Length<AUTO, true>, Length<AUTO, true>)> {
        Some((self.0.into(), self.1.into()))
    }
}

impl<const AUTO: bool, T> IntoPair<Length<AUTO, true>> for [T; 2]
where
    T: Into<Length<AUTO, true>> + Copy,
{
    fn into_pair(self) -> Option<(Length<AUTO, true>, Length<AUTO, true>)> {
        let [x, y] = self;
        (x, y).into_pair()
    }
}
