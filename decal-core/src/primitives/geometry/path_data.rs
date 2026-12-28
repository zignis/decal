use crate::primitives::IntoFloatPair;

/// The geometry of a [`Path`](crate::builders::Path) node with `(0, 0)` at its
/// top-left corner.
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

#[cfg(feature = "serde")]
mod json {
    use super::PathData;
    use crate::json::{
        Number,
        Values,
        read_variant,
        schema::impl_schema,
    };
    use serde::{
        Deserialize,
        Deserializer,
        de::{
            Error,
            MapAccess,
            Visitor,
        },
    };
    use std::fmt::Formatter;
    use svgtypes::{
        SimplePathSegment,
        SimplifyingPathParser,
    };

    type Point = Values<Number<f32>, 2>;

    /// The points of a path that has only lines.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
    enum Points {
        /// An open path through the points.
        Polyline(Vec<Point>),
        /// A closed path through the points.
        Polygon(Vec<Point>),
    }

    /// Reads the commands of an SVG path or the points of a path.
    impl<'de> Deserialize<'de> for PathData {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_any(PathVisitor)
        }
    }

    struct PathVisitor;

    impl<'de> Visitor<'de> for PathVisitor {
        type Value = PathData;

        fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            f.write_str(r#"SVG path data like "M0 0 L10 0" or points like { "polygon": [[0, 0]] }"#)
        }

        fn visit_str<E>(self, commands: &str) -> Result<PathData, E>
        where
            E: Error,
        {
            let mut data = PathData::new();

            for segment in SimplifyingPathParser::from(commands) {
                let segment = segment
                    .map_err(|error| E::custom(format_args!("invalid path data: {error}")))?;
                data = append(data, segment)
                    .ok_or_else(|| E::custom("path data has a number that is too large"))?;
            }

            Ok(data)
        }

        fn visit_map<A>(self, object: A) -> Result<PathData, A::Error>
        where
            A: MapAccess<'de>,
        {
            Ok(match read_variant(object)? {
                Points::Polyline(line) => PathData::polyline(coordinates(line)),
                Points::Polygon(polygon) => PathData::polygon(coordinates(polygon)),
            })
        }
    }

    impl_schema!("PathData" [] PathData, |generator| json_schema!({
        "examples": ["M0 0 L10 10"],
        "anyOf": [{ "type": "string" }, generator.subschema_for::<Points>()],
    }));

    fn coordinates(points: Vec<Point>) -> impl Iterator<Item = (f32, f32)> {
        points
            .into_iter()
            .map(|Values([Number(x), Number(y)])| (x, y))
    }

    /// Appends a segment to the path. Returns [`None`] if a number does not fit
    /// into a finite [`f32`].
    fn append(data: PathData, segment: SimplePathSegment) -> Option<PathData> {
        Some(match segment {
            SimplePathSegment::MoveTo { x, y } => data.move_to(finite(x)?, finite(y)?),
            SimplePathSegment::LineTo { x, y } => data.line_to(finite(x)?, finite(y)?),
            SimplePathSegment::Quadratic { x1, y1, x, y } => {
                data.quad_to(finite(x1)?, finite(y1)?, finite(x)?, finite(y)?)
            }
            SimplePathSegment::CurveTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => data.cubic_to(
                finite(x1)?,
                finite(y1)?,
                finite(x2)?,
                finite(y2)?,
                finite(x)?,
                finite(y)?,
            ),
            SimplePathSegment::ClosePath => data.close(),
        })
    }

    fn finite(value: f64) -> Option<f32> {
        let value = value as f32;
        value.is_finite().then_some(value)
    }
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
