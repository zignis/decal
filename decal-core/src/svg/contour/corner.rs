use super::piece::{
    Arc,
    ArcEnd,
    Piece,
};
use crate::primitives::Point;
use std::f32::consts::{
    FRAC_PI_2,
    PI,
    TAU,
};

/// A corner of a rectangle with the ellipse that rounds it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Corner {
    /// The corner of the rectangle.
    point: Point<f32>,
    /// The center of the ellipse.
    center: Point<f32>,
    /// The radii of the ellipse or zero for a sharp corner.
    rx: f32,
    ry: f32,
    /// The direction from the center to the corner as `-1.0` or `1.0` on each
    /// axis.
    pub(super) sign: (f32, f32),
    /// The angle where the arc starts.
    start: f32,
}

impl Corner {
    pub(super) fn new(
        (x, y): (f32, f32),
        (rx, ry): (f32, f32),
        sign: (f32, f32),
        start: f32,
    ) -> Self {
        // flat ellipses leave the corner sharp
        let (rx, ry) = if rx > 0.0 && ry > 0.0 {
            (rx, ry)
        } else {
            (0.0, 0.0)
        };

        Self {
            point: Point::from_values(x, y),
            center: Point::from_values(x - sign.0 * rx, y - sign.1 * ry),
            rx,
            ry,
            sign,
            start,
        }
    }

    /// Returns where the cut of the corner ends on the horizontal line at `y`
    /// or `None` if it does not reach the line.
    pub(super) fn cut_x(&self, y: f32) -> Option<f32> {
        if self.rx == 0.0 || self.sign.1 * (y - self.center.y) <= 0.0 {
            return None;
        }

        // edge of the rectangle touches the ellipse
        if y == self.point.y {
            return Some(self.center.x);
        }

        let t = ((y - self.center.y) / self.ry).abs().min(1.0);
        Some(self.center.x + self.sign.0 * self.rx * (1.0 - t * t).sqrt())
    }

    /// Returns where the cut of the corner ends on the vertical line at `x` or
    /// `None` if it does not reach the line.
    pub(super) fn cut_y(&self, x: f32) -> Option<f32> {
        if self.rx == 0.0 || self.sign.0 * (x - self.center.x) <= 0.0 {
            return None;
        }

        // edge of the rectangle touches the ellipse
        if x == self.point.x {
            return Some(self.center.y);
        }

        let t = ((x - self.center.x) / self.rx).abs().min(1.0);
        Some(self.center.y + self.sign.1 * self.ry * (1.0 - t * t).sqrt())
    }

    /// Returns the part of the arc inside the given bounds or `None` if there
    /// is none or the corner is sharp.
    pub(super) fn arc(&self, (x1, y1, x2, y2): (f32, f32, f32, f32)) -> Option<Piece> {
        if self.rx == 0.0 {
            return None;
        }

        let last = self.start + FRAC_PI_2;
        // other two arcs start on the horizontal edge
        let starts_on_vertical = self.sign.0 * self.sign.1 > 0.0;
        let (start, end) = if starts_on_vertical {
            (
                self.end_on_vertical(y1, y2, self.start)?,
                self.end_on_horizontal(x1, x2, last)?,
            )
        } else {
            (
                self.end_on_horizontal(x1, x2, self.start)?,
                self.end_on_vertical(y1, y2, last)?,
            )
        };

        if start.angle < end.angle {
            let arc = Arc::new(self.center, self.rx, self.ry, start, end);
            Some(Piece::Arc(arc))
        } else {
            None
        }
    }

    /// Returns the end of the arc on the vertical edge. It is at `angle` unless
    /// the arc is cut.
    fn end_on_vertical(&self, y1: f32, y2: f32, angle: f32) -> Option<ArcEnd> {
        // cut where the arc runs past the opposite edge
        if self.center.y < y1 || self.center.y > y2 {
            let y = self.center.y.clamp(y1, y2);
            return Some(self.cut_end(self.cut_x(y)?, y));
        }

        Some(ArcEnd {
            point: Point::from_values(self.point.x, self.center.y),
            angle,
        })
    }

    /// Returns the end of the arc on the horizontal edge. It is at `angle`
    /// unless the arc is cut.
    fn end_on_horizontal(&self, x1: f32, x2: f32, angle: f32) -> Option<ArcEnd> {
        // cut where the arc runs past the opposite edge
        if self.center.x < x1 || self.center.x > x2 {
            let x = self.center.x.clamp(x1, x2);
            return Some(self.cut_end(x, self.cut_y(x)?));
        }

        Some(ArcEnd {
            point: Point::from_values(self.center.x, self.point.y),
            angle,
        })
    }

    /// Returns the end of an arc that is cut at a point.
    fn cut_end(&self, x: f32, y: f32) -> ArcEnd {
        let point = Point::from_values(x, y);
        ArcEnd {
            point,
            angle: self.angle_of(point),
        }
    }

    /// Returns the angle of a point on the ellipse within the quarter turn of
    /// the corner.
    fn angle_of(&self, point: Point<f32>) -> f32 {
        let x = (point.x - self.center.x) / self.rx;
        let y = (point.y - self.center.y) / self.ry;
        let angle = y.atan2(x);
        let offset = (angle - self.start + PI).rem_euclid(TAU) - PI;
        self.start + offset.clamp(0.0, FRAC_PI_2)
    }
}
