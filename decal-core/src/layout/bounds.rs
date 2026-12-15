use crate::primitives::Rect;

/// The area a drawing may cover.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Bounds {
    /// Nothing is drawn.
    Empty,
    /// The drawing is inside the rect.
    Rect(usvg::Rect),
    /// The drawing may cover any area.
    Unbounded,
}

impl Bounds {
    /// Creates bounds from the edges of a rect.
    ///
    /// Returns [`Bounds::Unbounded`] if the edges are not finite or not
    /// ordered.
    pub(crate) fn from_ltrb(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        usvg::Rect::from_ltrb(left, top, right, bottom).map_or(Self::Unbounded, Self::Rect)
    }

    /// Returns bounds covering both bounds.
    pub(crate) fn union(self, other: Self) -> Self {
        match (self, other) {
            (Self::Empty, bounds) | (bounds, Self::Empty) => bounds,
            (Self::Rect(a), Self::Rect(b)) => Self::from_ltrb(
                a.left().min(b.left()),
                a.top().min(b.top()),
                a.right().max(b.right()),
                a.bottom().max(b.bottom()),
            ),
            _ => Self::Unbounded,
        }
    }

    /// Returns the bounds grown by the given distance past each edge.
    pub(crate) fn outset(self, reach: Rect<f32>) -> Self {
        match self {
            Self::Rect(rect) => Self::from_ltrb(
                rect.left() - reach.left,
                rect.top() - reach.top,
                rect.right() + reach.right,
                rect.bottom() + reach.bottom,
            ),
            bounds => bounds,
        }
    }

    /// Returns the part of the bounds inside the clip rect.
    pub(crate) fn clip(self, clip: usvg::Rect) -> Self {
        match self {
            Self::Empty => Self::Empty,
            Self::Rect(rect) => rect.intersect(&clip).map_or(Self::Empty, Self::Rect),
            Self::Unbounded => Self::Rect(clip),
        }
    }

    /// Returns the bounds mapped by a transform.
    pub(crate) fn transform(self, transform: usvg::Transform) -> Self {
        match self {
            Self::Rect(rect) => rect
                .transform(transform)
                .map_or(Self::Unbounded, Self::Rect),
            bounds => bounds,
        }
    }

    /// Returns `true` if the bounds may overlap the other bounds.
    ///
    /// # Note
    /// Bounds that only touch at an edge do not overlap.
    pub(crate) fn intersects(self, other: Self) -> bool {
        match (self, other) {
            (Self::Empty, _) | (_, Self::Empty) => false,
            (Self::Rect(a), Self::Rect(b)) => {
                a.left() < b.right()
                    && b.left() < a.right()
                    && a.top() < b.bottom()
                    && b.top() < a.bottom()
            }
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: f32, top: f32, right: f32, bottom: f32) -> usvg::Rect {
        usvg::Rect::from_ltrb(left, top, right, bottom).unwrap()
    }

    #[test]
    fn unites_bounds() {
        let a = Bounds::Rect(rect(0.0, 0.0, 10.0, 10.0));
        let b = Bounds::Rect(rect(5.0, -5.0, 20.0, 8.0));
        assert_eq!(a.union(Bounds::Empty), a);
        assert_eq!(a.union(b), Bounds::Rect(rect(0.0, -5.0, 20.0, 10.0)));
        assert_eq!(a.union(Bounds::Unbounded), Bounds::Unbounded);
    }

    #[test]
    fn clips_bounds() {
        let clip = rect(0.0, 0.0, 10.0, 10.0);
        assert_eq!(Bounds::Unbounded.clip(clip), Bounds::Rect(clip));
        assert_eq!(
            Bounds::Rect(rect(20.0, 0.0, 30.0, 10.0)).clip(clip),
            Bounds::Empty
        );
    }

    #[test]
    fn transforms_bounds() {
        let bounds = Bounds::Rect(rect(0.0, 0.0, 10.0, 10.0));
        let rotated = bounds.transform(usvg::Transform::from_rotate(45.0));
        let Bounds::Rect(rotated) = rotated else {
            panic!("expected a rect");
        };
        assert!(rotated.left() < -7.0 && rotated.right() > 7.0);
    }

    #[test]
    fn tests_intersection() {
        let area = Bounds::Rect(rect(0.0, 0.0, 10.0, 10.0));
        assert!(!Bounds::Empty.intersects(area));
        assert!(!Bounds::Unbounded.intersects(Bounds::Empty));
        assert!(Bounds::Unbounded.intersects(area));
        assert!(Bounds::Rect(rect(5.0, 5.0, 15.0, 15.0)).intersects(area));
        assert!(!Bounds::Rect(rect(11.0, 0.0, 15.0, 10.0)).intersects(area));
        // touching edges
        assert!(!Bounds::Rect(rect(10.0, 0.0, 15.0, 10.0)).intersects(area));
    }
}
