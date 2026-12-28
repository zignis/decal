use super::span::{
    Dash,
    Dot,
    Span,
    join,
};
use crate::{
    primitives::{
        Point,
        Rect,
    },
    svg::{
        Contour,
        Edge,
        ScaledRadii,
        inset_radii,
    },
    utils::{
        PathWriter,
        lerp,
    },
};
use std::fmt::Write;

/// The path through the middle of a border that dashes and dots are placed
/// along running clockwise from the top left corner.
#[derive(Debug)]
pub(super) struct Track {
    /// The outer edge of the border.
    outer: Contour,
    /// The inner edge of the border.
    inner: Contour,
    parts: Vec<Part>,
    /// The positions where each corner starts and ends starting with the top
    /// left corner.
    corners: [(f32, f32); 4],
    length: f32,
    /// The widths of the top, right, bottom and left side.
    widths: [f32; 4],
}

/// A line across a border given by the distances along its outer and inner
/// edge.
#[derive(Debug, Clone, Copy)]
struct Cut {
    outer: f32,
    inner: f32,
}

/// The part of a [`Track`] between two cuts.
#[derive(Debug, Clone, Copy)]
struct Part {
    /// The position on the track where the part starts.
    start: f32,
    length: f32,
    from: Cut,
    to: Cut,
}

impl Track {
    /// Returns `None` if the border fills the whole box.
    pub(super) fn new((w, h): (f32, f32), radii: ScaledRadii, border: Rect<f32>) -> Option<Self> {
        let (top, right, bottom, left) = border.tuple();
        let outer = Contour::new(0.0, 0.0, w, h, radii)?;
        let inner = Contour::new(left, top, w - right, h - bottom, inset_radii(radii, border))?;
        let widths = [top, right, bottom, left];
        let sides = [0, 1, 2, 3]
            .map(|side| straight_part(outer.edge(side), inner.edge(side), widths[side] > 0.0));

        // track starts one lap before the end of the left side
        let (_, last) = sides[3];
        let mut end = Cut {
            outer: last.outer - outer.length(),
            inner: last.inner - inner.length(),
        };
        let mut track = Self {
            outer,
            inner,
            parts: Vec::with_capacity(16),
            corners: [(0.0, 0.0); 4],
            length: 0.0,
            widths,
        };

        for (side, (side_start, side_end)) in sides.into_iter().enumerate() {
            let corner_start = track.length;

            if let Some([arc_start, arc_end]) = track.arc_cuts(side) {
                end = track.extend(end, arc_start);
                end = track.extend(end, arc_end);
            }

            end = track.extend(end, side_start);
            track.corners[side] = (corner_start, track.length);
            end = track.extend(end, side_end);
        }

        if track.length > 0.0 {
            Some(track)
        } else {
            None
        }
    }

    /// Returns the cuts where the inner arc of a corner starts and ends or
    /// `None` if the inner edge is sharp there.
    ///
    /// The arcs of both edges have the same center so cuts at the same angle
    /// point to it.
    fn arc_cuts(&self, corner: usize) -> Option<[Cut; 2]> {
        let cut = |(angle, inner)| Cut {
            outer: self.outer.distance_at_angle(corner, angle),
            inner,
        };
        let [start, end] = self.inner.corner_arc(corner)?;
        Some([cut(start), cut(end)])
    }

    /// Adds the part between two cuts and returns where it ends.
    fn extend(&mut self, from: Cut, to: Cut) -> Cut {
        // rounding errors must not turn the part backwards
        let to = Cut {
            outer: to.outer.max(from.outer),
            inner: to.inner.max(from.inner),
        };
        let length = ((to.outer - from.outer) + (to.inner - from.inner)) / 2.0;

        self.parts.push(Part {
            start: self.length,
            length,
            from,
            to,
        });
        self.length += length;
        to
    }

    /// Returns the spans of the sides with a border each from the middle of
    /// one corner to the middle of the next.
    fn spans(&self) -> Vec<Span> {
        let mut spans = Vec::with_capacity(4);

        for side in 0..4 {
            let width = self.widths[side];

            if width <= 0.0 {
                continue;
            }

            let next = next_side(side);
            let mut end = self.corner_middle(next);

            if next == 0 {
                // left side ends past the start of the track
                end += self.length;
            }

            spans.push(Span {
                start: self.corner_middle(side),
                end,
                width,
                before: self.widths[previous_side(side)],
                after: self.widths[next],
            });
        }

        spans
    }

    /// Returns the position that divides a corner by the widths of the sides
    /// that meet at it.
    fn corner_middle(&self, corner: usize) -> f32 {
        let (start, end) = self.corners[corner];
        let before = self.widths[previous_side(corner)];
        let total = before + self.widths[corner];
        let share = if total > 0.0 { before / total } else { 0.5 };
        lerp(start, end, share)
    }

    /// Returns the cut at a position which may lie up to a lap past the end.
    fn cut_at(&self, position: f32) -> Cut {
        let (position, lap) = if position >= self.length {
            (position - self.length, 1.0)
        } else {
            (position, 0.0)
        };

        let mut part = &self.parts[0];

        for candidate in &self.parts {
            if candidate.length > 0.0 && candidate.start <= position {
                part = candidate;
            }
        }

        let t = if part.length > 0.0 {
            ((position - part.start) / part.length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let Part { from, to, .. } = *part;

        Cut {
            outer: lerp(from.outer, to.outer, t) + lap * self.outer.length(),
            inner: lerp(from.inner, to.inner, t) + lap * self.inner.length(),
        }
    }

    /// Writes the dashes or nothing if they join into a solid ring.
    pub(super) fn write_dashes<T>(&self, out: &mut T) -> std::fmt::Result
    where
        T: Write,
    {
        let mut dashes = Vec::new();

        for span in self.spans() {
            span.place_dashes(&mut dashes);
        }

        let dashes = join(dashes, self.length);

        if let [dash] = dashes[..]
            && dash.end >= dash.start + self.length
        {
            return Ok(());
        }

        let mut d = PathWriter::new(out);

        for dash in dashes {
            self.write_dash(&mut d, dash)?;
        }

        Ok(())
    }

    fn write_dash<T>(&self, d: &mut PathWriter<'_, T>, dash: Dash) -> std::fmt::Result
    where
        T: Write,
    {
        let from = self.cut_at(dash.start);
        let to = self.cut_at(dash.end);
        let start = self.outer.point_at(from.outer);
        let corner = self.inner.point_at(to.inner);

        d.move_to(start.x, start.y)?;
        self.outer.write_between(d, from.outer, to.outer)?;
        d.line_to(corner.x, corner.y)?;
        self.inner.write_between(d, to.inner, from.inner)?;
        d.close()
    }

    /// Writes the dots and returns `true` if every span has room for them.
    pub(super) fn write_dots<T>(&self, out: &mut T) -> Result<bool, std::fmt::Error>
    where
        T: Write,
    {
        let mut dots = Vec::new();
        let mut fits = true;

        for span in self.spans() {
            fits &= span.place_dots(&mut dots);
        }

        let mut d = PathWriter::new(out);

        for Dot { center, diameter } in dots {
            let cut = self.cut_at(center);
            let outer = self.outer.point_at(cut.outer);
            let inner = self.inner.point_at(cut.inner);
            let center = Point::from_values((outer.x + inner.x) / 2.0, (outer.y + inner.y) / 2.0);
            let radius = diameter / 2.0;

            d.move_to(center.x + radius, center.y)?
                .arc_to(radius, radius, center.x - radius, center.y)?
                .arc_to(radius, radius, center.x + radius, center.y)?
                .close()?;
        }

        Ok(fits)
    }
}

/// Returns the side before a side in clockwise order.
fn previous_side(side: usize) -> usize {
    (side + 3) % 4
}

/// Returns the side after a side in clockwise order.
fn next_side(side: usize) -> usize {
    (side + 1) % 4
}

/// Returns the cuts where the straight part of a side starts and ends.
fn straight_part(outer: Edge, inner: Edge, has_border: bool) -> (Cut, Cut) {
    let cut = |outer_at, inner_at| Cut {
        outer: outer.distance_to(outer_at),
        inner: inner.distance_to(inner_at),
    };

    if has_border {
        let start = outer.start.max(inner.start);
        let end = outer.end.min(inner.end);
        (cut(start, start), cut(end, end))
    } else {
        (cut(outer.start, inner.start), cut(outer.end, inner.end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::str_sink;

    #[test]
    fn writes_dash_across_border() {
        let border = Rect::from_values(4.0, 4.0, 4.0, 4.0);
        let track = Track::new((100.0, 40.0), ScaledRadii::default(), border).unwrap();
        let dash = Dash {
            start: 10.0,
            end: 18.0,
        };
        let path = str_sink(|out| track.write_dash(&mut PathWriter::new(out), dash));
        assert_eq!(path, "M10 0 H18 L18 4 H10 Z");
    }

    #[test]
    fn writes_dashes_on_box_as_tall_as_border() {
        // inner edge is a line
        let border = Rect::from_values(1.0, 0.0, 0.0, 0.0);
        let track = Track::new((20.0, 1.0), ScaledRadii::default(), border).unwrap();
        assert_eq!(
            str_sink(|out| track.write_dashes(out)),
            "M0 0 H3 L3 1 H0 ZM5.6667 0 H8.6667 L8.6667 1 H5.6667 ZM11.3333 0 H14.3333 L14.3333 1 H11.3333 ZM17 0 H20 L20 1 H17 Z"
        );
    }

    #[test]
    fn cuts_round_corners_toward_their_center() {
        let cases = [
            (
                ScaledRadii::circular(12.0, 12.0, 12.0, 12.0),
                Rect::from_values(4.0, 4.0, 4.0, 4.0),
                (12.0, 12.0),
            ),
            // right border cuts the inner top left arc
            (
                ScaledRadii::circular(90.0, 30.0, 0.0, 0.0),
                Rect::from_values(12.0, 60.0, 12.0, 12.0),
                (90.0, 90.0),
            ),
        ];

        for (radii, border, (cx, cy)) in cases {
            let track = Track::new((120.0, 120.0), radii, border).unwrap();
            let inner_end = track
                .inner
                .point_at(track.inner.corner_arc(0).unwrap()[1].1);
            let (start, end) = track.corners[0];

            for step in 0..=20 {
                let cut = track.cut_at(start + (end - start) * step as f32 / 20.0);
                let a = track.outer.point_at(cut.outer);
                let b = track.inner.point_at(cut.inner);

                // cuts fan out from the end of the inner arc
                if (b.x - inner_end.x).hypot(b.y - inner_end.y) < 0.01 {
                    continue;
                }

                let cross = (a.x - cx) * (b.y - cy) - (a.y - cy) * (b.x - cx);
                let lengths = (a.x - cx).hypot(a.y - cy) * (b.x - cx).hypot(b.y - cy);
                assert!((cross / lengths).abs() < 0.01, "{a:?} {b:?}");
            }
        }
    }
}
