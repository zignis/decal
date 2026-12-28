use crate::primitives::IntoFloatPair;

/// The geometry of a [`Path`] node with `(0, 0)` at its top-left corner.
///
/// # Panics
///
/// Every method panics if a coordinate is not finite.
#[derive(Debug, Clone, Default)]
pub struct PathData(tiny_skia::PathBuilder);

impl PathData {
    /// Creates an empty [`PathData`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an open path through the given points.
    pub fn polyline<I, P>(points: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: IntoFloatPair,
    {
        let mut data = Self::new();
        let mut points = points.into_iter().map(IntoFloatPair::into_float_pair);

        if let Some((x, y)) = points.next() {
            data = data.move_to(x, y);
        }

        for (x, y) in points {
            data = data.line_to(x, y);
        }

        data
    }

    /// Creates a closed path through the given points.
    pub fn polygon<I, P>(points: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: IntoFloatPair,
    {
        Self::polyline(points).close()
    }

    /// Starts a new subpath at `(x, y)`.
    pub fn move_to(mut self, x: f32, y: f32) -> Self {
        assert_finite(&[x, y]);
        self.0.move_to(x, y);
        self
    }

    /// Draws a straight line to `(x, y)`.
    pub fn line_to(mut self, x: f32, y: f32) -> Self {
        assert_finite(&[x, y]);
        self.0.line_to(x, y);
        self
    }

    /// Draws a quadratic Bézier curve to `(x, y)` with the control point
    /// `(x1, y1)`.
    pub fn quad_to(mut self, x1: f32, y1: f32, x: f32, y: f32) -> Self {
        assert_finite(&[x1, y1, x, y]);
        self.0.quad_to(x1, y1, x, y);
        self
    }

    /// Draws a cubic Bézier curve to `(x, y)` with the control points
    /// `(x1, y1)` and `(x2, y2)`.
    pub fn cubic_to(mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) -> Self {
        assert_finite(&[x1, y1, x2, y2, x, y]);
        self.0.cubic_to(x1, y1, x2, y2, x, y);
        self
    }

    /// Closes the current subpath with a straight line to its start.
    pub fn close(mut self) -> Self {
        self.0.close();
        self
    }

    /// Finishes the geometry.
    ///
    /// Returns `None` if the path draws nothing.
    pub(crate) fn finish(self) -> Option<tiny_skia::Path> {
        self.0.finish()
    }
}

// TODO: can this be made global a helper function?
fn assert_finite(values: &[f32]) {
    assert!(
        values.iter().all(|value| value.is_finite()),
        "path coordinates must be finite"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_polyline() {
        let path = PathData::polyline([(0.0, 0.0), (10.0, 5.0), (20.0, 0.0)])
            .finish()
            .unwrap();
        assert_eq!(path.len(), 3);
    }

    #[test]
    fn closes_polygon() {
        let path = PathData::polygon([(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)])
            .finish()
            .unwrap();
        assert_eq!(path.segments().last(), Some(tiny_skia::PathSegment::Close));
    }

    #[test]
    fn empty_path_draws_nothing() {
        assert!(PathData::new().finish().is_none());
        assert!(PathData::polyline::<_, (f32, f32)>([]).finish().is_none());
    }

    #[test]
    #[should_panic(expected = "path coordinates must be finite")]
    fn rejects_non_finite_coordinates() {
        let _ = PathData::new().move_to(f32::NAN, 0.0);
    }
}
