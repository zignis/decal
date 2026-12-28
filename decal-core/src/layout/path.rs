use crate::{
    layout::{
        Bounds,
        RenderContext,
    },
    macros::node_properties,
    primitives::{
        FillRule,
        Paint,
        PathData,
        StrokeCap,
        StrokeJoin,
    },
    utils::{
        ElementWriter,
        IsDefault,
        PathWriter,
    },
};
use smart_default::SmartDefault;
use std::fmt::Write;
use taffy::Size;
use tiny_skia::PathSegment;

/// The miter limit used by SVG renderers when none is set.
const MITER_LIMIT: f32 = 4.0;

#[derive(Debug, Clone, PartialEq, SmartDefault)]
pub(crate) struct PathMeta {
    /// The finished geometry or `None` if the path draws nothing.
    pub(crate) path: Option<tiny_skia::Path>,
    /// The bounds of the geometry.
    pub(crate) bounds: Option<tiny_skia::Rect>,
    pub(crate) fill: Paint,
    pub(crate) fill_rule: FillRule,
    pub(crate) stroke: Paint,
    #[default(1.0)]
    pub(crate) stroke_width: f32,
    pub(crate) stroke_cap: StrokeCap,
    pub(crate) stroke_join: StrokeJoin,
}

node_properties!(PathMeta {
    Path {
        /// The paint of the area inside the path.
        "fill" => [fill],
        /// Which parts are inside the path if it overlaps itself.
        "fill_rule" => [fill_rule],
        /// The paint of the outline.
        "stroke" => [stroke],
        /// The width of the outline.
        "stroke_width" => [stroke_width] as Number,
        /// The shape at the ends of the outline.
        "stroke_cap" => [stroke_cap],
        /// The shape at the corners of the outline.
        "stroke_join" => [stroke_join],
    }
});

impl PathMeta {
    /// Creates a new [`PathMeta`].
    pub(crate) fn new(data: PathData) -> Self {
        let path = data.finish();
        let bounds = path
            .as_ref()
            .and_then(tiny_skia::Path::compute_tight_bounds);

        Self {
            path,
            bounds,
            ..Default::default()
        }
    }

    /// Computes the size of the node. The intrinsic size reaches from the
    /// origin to the far edges of the geometry.
    pub(crate) fn measure(&self, known_dimensions: Size<Option<f32>>) -> Size<f32> {
        let (width, height) = match self.bounds {
            Some(bounds) => (bounds.right().max(0.0), bounds.bottom().max(0.0)),
            None => (0.0, 0.0),
        };

        Size {
            width: known_dimensions.width.unwrap_or(width),
            height: known_dimensions.height.unwrap_or(height),
        }
    }

    fn has_stroke(&self) -> bool {
        !self.stroke.is_none() && self.stroke_width > 0.0
    }

    /// Returns the area covered by the fill and stroke of the path in the
    /// local space of the node.
    pub(crate) fn ink_bounds(&self) -> Bounds {
        let Some(bounds) = self.bounds else {
            return Bounds::Empty;
        };

        let reach = if self.has_stroke() {
            self.stroke_reach()
        } else if !self.fill.is_none() {
            0.0
        } else {
            return Bounds::Empty;
        };

        Bounds::from_ltrb(
            bounds.left() - reach,
            bounds.top() - reach,
            bounds.right() + reach,
            bounds.bottom() + reach,
        )
    }

    /// Returns how far the stroke can reach past the geometry.
    fn stroke_reach(&self) -> f32 {
        let half = self.stroke_width / 2.0;

        match (self.stroke_join, self.stroke_cap) {
            (StrokeJoin::Miter, _) => half * MITER_LIMIT,
            (_, StrokeCap::Square) => half * std::f32::consts::SQRT_2,
            _ => half,
        }
    }

    /// Renders the path into the output stream.
    pub(crate) fn render<W>(&self, ctx: &mut RenderContext<W>) -> std::fmt::Result
    where
        W: Write,
    {
        let Some(path) = &self.path else {
            return Ok(());
        };

        let has_stroke = self.has_stroke();

        if self.fill.is_none() && !has_stroke {
            return Ok(());
        }

        ElementWriter::new(ctx.out, "path")?
            .write_attr("d", |out| write_path_data(out, path))?
            .attr("fill", (&self.fill,))?
            .attr_if("fill-rule", (self.fill_rule,), !self.fill_rule.is_default())?
            .attr_if("stroke", (&self.stroke,), has_stroke)?
            .attr_if(
                "stroke-width",
                self.stroke_width,
                has_stroke && self.stroke_width != 1.0,
            )?
            .attr_if(
                "stroke-linecap",
                (self.stroke_cap,),
                has_stroke && !self.stroke_cap.is_default(),
            )?
            .attr_if(
                "stroke-linejoin",
                (self.stroke_join,),
                has_stroke && !self.stroke_join.is_default(),
            )?
            .close()
    }
}

/// Writes the commands of a path as SVG path data.
fn write_path_data<W>(out: &mut W, path: &tiny_skia::Path) -> std::fmt::Result
where
    W: Write,
{
    let mut d = PathWriter::new(out);

    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                d.move_to(p.x, p.y)?;
            }
            PathSegment::LineTo(p) => {
                d.line_to(p.x, p.y)?;
            }
            PathSegment::QuadTo(p1, p) => {
                d.quad_to(p1.x, p1.y, p.x, p.y)?;
            }
            PathSegment::CubicTo(p1, p2, p) => {
                d.cubic_to((p1.x, p1.y), (p2.x, p2.y), (p.x, p.y))?;
            }
            PathSegment::Close => d.close()?,
        }
    }

    Ok(())
}

#[cfg(feature = "serde")]
mod json {
    use super::PathMeta;
    use std::fmt::Write;
    use tiny_skia::PathSegment;

    impl PathMeta {
        /// Returns the geometry as SVG path data without rounding it.
        pub(crate) fn path_data(&self) -> Result<String, std::fmt::Error> {
            let mut data = String::new();
            let Some(path) = &self.path else {
                return Ok(data);
            };

            for segment in path.segments() {
                if !data.is_empty() {
                    data.push(' ');
                }

                match segment {
                    PathSegment::MoveTo(p) => write!(data, "M{} {}", p.x, p.y)?,
                    PathSegment::LineTo(p) => write!(data, "L{} {}", p.x, p.y)?,
                    PathSegment::QuadTo(p1, p) => {
                        write!(data, "Q{} {} {} {}", p1.x, p1.y, p.x, p.y)?;
                    }
                    PathSegment::CubicTo(p1, p2, p) => {
                        write!(data, "C{} {} {} {} {} {}", p1.x, p1.y, p2.x, p2.y, p.x, p.y)?
                    }
                    PathSegment::Close => data.push('Z'),
                }
            }

            Ok(data)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle() -> PathData {
        PathData::polygon([(10.0, 0.0), (30.0, 20.0), (10.0, 20.0)])
    }

    #[test]
    fn measures_from_origin() {
        let meta = PathMeta::new(triangle());
        let size = meta.measure(Size {
            width: None,
            height: None,
        });
        assert_eq!((size.width, size.height), (30.0, 20.0));
    }

    #[test]
    fn measures_tight_curve_bounds() {
        // control point lies far below the curve
        let meta = PathMeta::new(
            PathData::new()
                .move_to(0.0, 0.0)
                .quad_to(10.0, 40.0, 20.0, 0.0),
        );
        let size = meta.measure(Size {
            width: None,
            height: None,
        });
        assert_eq!((size.width, size.height), (20.0, 20.0));
    }

    #[test]
    fn known_dimensions_override_geometry() {
        let meta = PathMeta::new(triangle());
        let size = meta.measure(Size {
            width: Some(5.0),
            height: None,
        });
        assert_eq!((size.width, size.height), (5.0, 20.0));
    }

    #[test]
    fn unpainted_path_has_no_ink() {
        assert!(matches!(
            PathMeta::new(triangle()).ink_bounds(),
            Bounds::Empty
        ));
    }

    #[test]
    fn stroke_reaches_past_geometry() {
        let meta = PathMeta {
            stroke: Paint::color(crate::primitives::Color::rgb(0, 0, 0)),
            stroke_width: 4.0,
            stroke_join: StrokeJoin::Round,
            ..PathMeta::new(triangle())
        };
        assert!(matches!(
            meta.ink_bounds(),
            Bounds::Rect(rect) if rect.left() == 8.0 && rect.bottom() == 22.0
        ));
    }

    #[test]
    fn writes_path_data() {
        let path = PathData::new()
            .move_to(0.0, 0.0)
            .line_to(10.0, 0.0)
            .quad_to(15.0, 5.0, 10.0, 10.0)
            .cubic_to(8.0, 12.0, 2.0, 12.0, 0.0, 10.0)
            .close()
            .finish()
            .unwrap();

        let mut out = String::new();
        write_path_data(&mut out, &path).unwrap();
        assert_eq!(out, "M0 0 L10 0 Q15 5 10 10 C8 12 2 12 0 10 Z");
    }
}
