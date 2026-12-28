mod corner;
mod piece;

use crate::{
    primitives::Point,
    svg::ScaledRadii,
    utils::PathWriter,
};
use corner::Corner;
use piece::Piece;
use std::{
    f32::consts::{
        FRAC_PI_2,
        PI,
    },
    fmt::Write,
};

/// The number of corners and edges.
const PIECES: usize = 8;

/// The directions of the top, right, bottom and left side.
const DIRECTIONS: [(f32, f32); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];

/// The outline of a rectangle with rounded corners. It runs clockwise from the
/// start of the top left corner.
#[derive(Debug, Clone)]
pub(crate) struct Contour {
    /// The top left corner, the top edge, the top right corner and so on.
    pieces: [Piece; PIECES],
    /// The distance along the outline to the start of each piece.
    starts: [f32; PIECES],
    length: f32,
}

/// The straight part of a side.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Edge {
    /// The coordinate of the start in the direction of the side.
    pub(crate) start: f32,
    /// The coordinate of the end in the direction of the side.
    pub(crate) end: f32,
    /// The distance along the outline to the start.
    distance: f32,
}

impl Edge {
    /// Returns the distance along the outline to the point of the edge that is
    /// closest to a coordinate.
    pub(crate) fn distance_to(&self, coordinate: f32) -> f32 {
        self.distance + coordinate.max(self.start).min(self.end) - self.start
    }
}

impl Contour {
    /// Creates the outline of the rectangle from `(x1, y1)` to `(x2, y2)`.
    ///
    /// Returns `None` if the corners leave nothing of the rectangle.
    pub(crate) fn new(x1: f32, y1: f32, x2: f32, y2: f32, r: ScaledRadii) -> Option<Self> {
        if x2 < x1 || y2 < y1 {
            return None;
        }

        let corners = [
            Corner::new((x1, y1), (r.h_tl, r.v_tl), (-1.0, -1.0), PI),
            Corner::new((x2, y1), (r.h_tr, r.v_tr), (1.0, -1.0), 1.5 * PI),
            Corner::new((x2, y2), (r.h_br, r.v_br), (1.0, 1.0), 0.0),
            Corner::new((x1, y2), (r.h_bl, r.v_bl), (-1.0, 1.0), FRAC_PI_2),
        ];
        let horizontal = |y| {
            uncut(&corners, x1, x2, |corner| {
                Some((corner.cut_x(y)?, corner.sign.0))
            })
        };
        let vertical = |x| {
            uncut(&corners, y1, y2, |corner| {
                Some((corner.cut_y(x)?, corner.sign.1))
            })
        };

        let top = horizontal(y1).map(|(left, right)| Piece::line((left, y1), (right, y1)));
        let right = vertical(x2).map(|(top, bottom)| Piece::line((x2, top), (x2, bottom)));
        let bottom = horizontal(y2).map(|(left, right)| Piece::line((right, y2), (left, y2)));
        let left = vertical(x1).map(|(top, bottom)| Piece::line((x1, bottom), (x1, top)));
        let [top_left, top_right, bottom_right, bottom_left] =
            corners.map(|corner| corner.arc((x1, y1, x2, y2)));

        Self::chain([
            top_left,
            top,
            top_right,
            right,
            bottom_right,
            bottom,
            bottom_left,
            left,
        ])
    }

    /// Joins the pieces. A missing piece becomes a point at the end of the
    /// previous one.
    fn chain(pieces: [Option<Piece>; PIECES]) -> Option<Self> {
        let first = pieces.iter().position(Option::is_some)?;
        let mut end = pieces[first]?.to();
        let mut chained = [Piece::point(end); PIECES];

        for step in 0..PIECES {
            let idx = (first + step) % PIECES;
            chained[idx] = pieces[idx].unwrap_or(Piece::point(end));
            end = chained[idx].to();
        }

        let mut starts = [0.0; PIECES];
        let mut length = 0.0;
        
        for (start, piece) in starts.iter_mut().zip(&chained) {
            *start = length;
            length += piece.length();
        }

        Some(Self {
            pieces: chained,
            starts,
            length,
        })
    }

    pub(crate) fn length(&self) -> f32 {
        self.length
    }

    /// Returns the straight part of a side counted clockwise from the top.
    pub(crate) fn edge(&self, side: usize) -> Edge {
        let idx = 2 * side + 1;
        let (dx, dy) = DIRECTIONS[side];
        let coordinate = |point: Point<f32>| point.x * dx + point.y * dy;

        Edge {
            start: coordinate(self.pieces[idx].from()),
            end: coordinate(self.pieces[idx].to()),
            distance: self.starts[idx],
        }
    }

    /// Returns the angle and the distance along the outline where the arc of a
    /// corner starts and ends. Returns `None` if the corner is sharp.
    ///
    /// The corners are counted clockwise from the top left.
    pub(crate) fn corner_arc(&self, corner: usize) -> Option<[(f32, f32); 2]> {
        let idx = 2 * corner;
        let Piece::Arc(arc) = &self.pieces[idx] else {
            return None;
        };
        let start = self.starts[idx];

        Some([
            (arc.start.angle, start),
            (arc.end.angle, start + arc.length()),
        ])
    }

    /// Returns the distance along the outline to an angle of a corner or to the
    /// corner itself if it is sharp.
    pub(crate) fn distance_at_angle(&self, corner: usize, angle: f32) -> f32 {
        let idx = 2 * corner;
        match &self.pieces[idx] {
            Piece::Arc(arc) => self.starts[idx] + arc.distance_at_angle(angle),
            Piece::Line { .. } => self.starts[idx],
        }
    }

    /// Returns the point at a distance along the outline.
    pub(crate) fn point_at(&self, distance: f32) -> Point<f32> {
        if self.length == 0.0 {
            return self.pieces[0].from();
        }

        let distance = distance.rem_euclid(self.length);
        let mut idx = 0;
        for (candidate, piece) in self.pieces.iter().enumerate() {
            if self.starts[candidate] <= distance && piece.length() > 0.0 {
                idx = candidate;
            }
        }

        self.pieces[idx].point_at(distance - self.starts[idx])
    }

    /// Writes the part of the outline between two distances starting from the
    /// current point. Walks backwards if `to` is less than `from`.
    pub(crate) fn write_between<T>(
        &self,
        d: &mut PathWriter<'_, T>,
        from: f32,
        to: f32,
    ) -> std::fmt::Result
    where
        T: Write,
    {
        if self.length == 0.0 {
            return Ok(());
        }

        let is_forward = from <= to;
        let (low, high) = if is_forward { (from, to) } else { (to, from) };
        let shift = low.div_euclid(self.length) * self.length;
        let (low, high) = (low - shift, high - shift);

        // parts past the start of the outline continue on a second lap
        for step in 0..2 * PIECES {
            let step = if is_forward {
                step
            } else {
                2 * PIECES - 1 - step
            };
            let lap = step / PIECES;
            let idx = step % PIECES;
            let piece = &self.pieces[idx];
            let start = self.starts[idx] + lap as f32 * self.length;
            let a = low.max(start);
            let b = high.min(start + piece.length());

            if a < b {
                if is_forward {
                    piece.write(d, a - start, b - start)?;
                } else {
                    piece.write(d, b - start, a - start)?;
                }
            }
        }

        Ok(())
    }

    /// Writes the outline as a closed path.
    pub(crate) fn write<T>(&self, out: &mut T) -> std::fmt::Result
    where
        T: Write,
    {
        let mut d = PathWriter::new(out);
        let start = self.pieces[0].from();
        d.move_to(start.x, start.y)?;
        self.write_between(&mut d, 0.0, self.length)?;
        d.close()
    }
}

/// Returns the part of an edge between `start` and `end` that no corner cuts
/// off.
///
/// `cut` returns where the cut of a corner ends and the sign of the corner on
/// the axis of the edge.
fn uncut(
    corners: &[Corner; 4],
    mut start: f32,
    mut end: f32,
    cut: impl Fn(&Corner) -> Option<(f32, f32)>,
) -> Option<(f32, f32)> {
    for corner in corners {
        match cut(corner) {
            Some((at, sign)) if sign < 0.0 => start = start.max(at),
            Some((at, _)) => end = end.min(at),
            None => {}
        }
    }

    if start <= end {
        Some((start, end))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::str_sink;

    #[test]
    fn outlines_rounded_rectangle() {
        let radii = ScaledRadii::circular(10.0, 0.0, 0.0, 0.0);
        let contour = Contour::new(0.0, 0.0, 100.0, 50.0, radii).unwrap();
        assert_eq!(
            str_sink(|out| contour.write(out)),
            "M0 10 A10 10 0 0 1 10 0 H100 V50 H0 V10 Z"
        );
    }

    #[test]
    fn cuts_corner_that_runs_past_opposite_edge() {
        // top left arc of radius 78 reaches past the right edge at x = 60
        let radii = ScaledRadii::circular(78.0, 0.0, 0.0, 0.0);
        let contour = Contour::new(12.0, 12.0, 60.0, 108.0, radii).unwrap();
        assert_eq!(
            str_sink(|out| contour.write(out)),
            "M12 90 A78 78 0 0 1 60 18 V108 H12 V90 Z"
        );
    }

    #[test]
    fn has_no_outline_when_corners_cover_rectangle() {
        // arc centered at (100, 100) with radius 90 misses the rectangle
        let radii = ScaledRadii::circular(90.0, 0.0, 0.0, 0.0);
        assert!(Contour::new(10.0, 10.0, 20.0, 20.0, radii).is_none());
        assert!(Contour::new(10.0, 0.0, 5.0, 10.0, ScaledRadii::default()).is_none());
    }

    #[test]
    fn measures_outline() {
        let radii = ScaledRadii::circular(20.0, 20.0, 20.0, 20.0);
        let contour = Contour::new(0.0, 0.0, 40.0, 40.0, radii).unwrap();
        let circle = 2.0 * PI * 20.0;
        assert!((contour.length() - circle).abs() < 0.1);

        // halfway along the top left corner
        let point = contour.point_at(contour.length() / 8.0);
        let diagonal = 20.0 - 20.0 * std::f32::consts::FRAC_1_SQRT_2;
        assert!((point.x - diagonal).abs() < 0.01);
        assert!((point.y - diagonal).abs() < 0.01);
    }

    #[test]
    fn finds_distance_at_angle() {
        let radii = ScaledRadii::circular(20.0, 20.0, 20.0, 20.0);
        let contour = Contour::new(0.0, 0.0, 40.0, 40.0, radii).unwrap();
        let [(start_angle, start), (end_angle, end)] = contour.corner_arc(1).unwrap();
        assert_eq!((start_angle, end_angle), (1.5 * PI, 2.0 * PI));
        assert_eq!(contour.distance_at_angle(1, start_angle), start);
        assert_eq!(contour.distance_at_angle(1, end_angle), end);
        assert!((contour.distance_at_angle(1, 1.75 * PI) - (start + end) / 2.0).abs() < 1e-4);

        let sharp = Contour::new(0.0, 0.0, 40.0, 40.0, ScaledRadii::default()).unwrap();
        assert!(sharp.corner_arc(2).is_none());
        assert_eq!(sharp.distance_at_angle(2, 0.25 * PI), 80.0);
    }

    #[test]
    fn writes_part_of_outline() {
        let contour = Contour::new(0.0, 0.0, 100.0, 50.0, ScaledRadii::default()).unwrap();
        let mut out = String::new();
        let mut d = PathWriter::new(&mut out);

        // from the middle of the left edge around the top left corner
        contour.write_between(&mut d, 275.0, 310.0).unwrap();
        contour.write_between(&mut d, 310.0, 275.0).unwrap();
        assert_eq!(out, "V0 H10 H0 V25 ");
    }
}
