use crate::{
    primitives::Point,
    utils::{
        PathWriter,
        lerp,
    },
};
use std::fmt::Write;

/// The number of chords used to measure an arc.
const ARC_CHORDS: usize = 16;

/// An edge or a corner of an outline.
#[derive(Debug, Clone, Copy)]
pub(super) enum Piece {
    /// A horizontal or vertical line.
    Line {
        from: Point<f32>,
        to: Point<f32>,
    },
    Arc(Arc),
}

impl Piece {
    pub(super) fn line(from: (f32, f32), to: (f32, f32)) -> Self {
        Self::Line {
            from: Point::from_values(from.0, from.1),
            to: Point::from_values(to.0, to.1),
        }
    }

    /// Creates a piece without a length.
    pub(super) fn point(at: Point<f32>) -> Self {
        Self::Line { from: at, to: at }
    }

    pub(super) fn from(&self) -> Point<f32> {
        match self {
            Self::Line { from, .. } => *from,
            Self::Arc(arc) => arc.start.point,
        }
    }

    pub(super) fn to(&self) -> Point<f32> {
        match self {
            Self::Line { to, .. } => *to,
            Self::Arc(arc) => arc.end.point,
        }
    }

    pub(super) fn length(&self) -> f32 {
        match self {
            Self::Line { from, to } => (to.x - from.x).hypot(to.y - from.y),
            Self::Arc(arc) => arc.length(),
        }
    }

    /// Returns the point at a distance along the piece.
    pub(super) fn point_at(&self, distance: f32) -> Point<f32> {
        match self {
            Self::Line { from, to } => {
                let length = self.length();
                let t = if length > 0.0 {
                    (distance / length).clamp(0.0, 1.0)
                } else {
                    0.0
                };

                Point::from_values(lerp(from.x, to.x, t), lerp(from.y, to.y, t))
            }
            Self::Arc(arc) => arc.point_at(distance),
        }
    }

    /// Writes the part between two distances starting from the current point.
    /// Walks backwards if `to` is less than `from`.
    pub(super) fn write<T>(&self, d: &mut PathWriter<'_, T>, from: f32, to: f32) -> std::fmt::Result
    where
        T: Write,
    {
        let target = self.point_at(to);
        match self {
            Self::Line {
                from: start,
                to: end,
            } if start.y == end.y => d.horizontal_to(target.x)?,
            Self::Line { .. } => d.vertical_to(target.y)?,
            Self::Arc(arc) if from < to => d.arc_to(arc.rx, arc.ry, target.x, target.y)?,
            Self::Arc(arc) => d.arc_back_to(arc.rx, arc.ry, target.x, target.y)?,
        };

        Ok(())
    }
}

/// The start or the end of an [`Arc`].
#[derive(Debug, Clone, Copy)]
pub(super) struct ArcEnd {
    pub(super) point: Point<f32>,
    pub(super) angle: f32,
}

/// A clockwise arc of an ellipse of at most a quarter turn.
#[derive(Debug, Clone, Copy)]
pub(super) struct Arc {
    center: Point<f32>,
    rx: f32,
    ry: f32,
    pub(super) start: ArcEnd,
    pub(super) end: ArcEnd,
    /// The distance along the arc at evenly spaced angles.
    distances: [f32; ARC_CHORDS + 1],
}

impl Arc {
    pub(super) fn new(center: Point<f32>, rx: f32, ry: f32, start: ArcEnd, end: ArcEnd) -> Self {
        let mut arc = Self {
            center,
            rx,
            ry,
            start,
            end,
            distances: [0.0; ARC_CHORDS + 1],
        };

        let mut previous = arc.point_at_angle(start.angle);

        for idx in 1..=ARC_CHORDS {
            let point = arc.point_at_angle(arc.angle_at_chord(idx));
            let chord = (point.x - previous.x).hypot(point.y - previous.y);
            arc.distances[idx] = arc.distances[idx - 1] + chord;
            previous = point;
        }

        arc
    }

    pub(super) fn length(&self) -> f32 {
        self.distances[ARC_CHORDS]
    }

    /// Returns the angle at the end of a chord.
    fn angle_at_chord(&self, idx: usize) -> f32 {
        let (start, end) = (self.start.angle, self.end.angle);
        start + (end - start) * idx as f32 / ARC_CHORDS as f32
    }

    fn point_at_angle(&self, angle: f32) -> Point<f32> {
        let (sin, cos) = angle.sin_cos();
        Point::from_values(self.center.x + self.rx * cos, self.center.y + self.ry * sin)
    }

    pub(super) fn distance_at_angle(&self, angle: f32) -> f32 {
        let (start, end) = (self.start.angle, self.end.angle);
        let t = ((angle - start) / (end - start)).clamp(0.0, 1.0);
        let chord = t * ARC_CHORDS as f32;
        let idx = (chord as usize).min(ARC_CHORDS - 1);
        let (a, b) = (self.distances[idx], self.distances[idx + 1]);
        lerp(a, b, chord - idx as f32)
    }

    fn point_at(&self, distance: f32) -> Point<f32> {
        if distance <= 0.0 {
            return self.start.point;
        }

        if distance >= self.length() {
            return self.end.point;
        }

        let mut idx = 0;
        while idx + 1 < ARC_CHORDS && self.distances[idx + 1] < distance {
            idx += 1;
        }

        let (a, b) = (self.distances[idx], self.distances[idx + 1]);
        let t = if b > a { (distance - a) / (b - a) } else { 0.0 };
        let start = self.angle_at_chord(idx);
        let end = self.angle_at_chord(idx + 1);
        self.point_at_angle(lerp(start, end, t))
    }
}
