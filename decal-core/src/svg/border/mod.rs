mod span;
mod track;

use crate::{
    primitives::{
        BorderStyle,
        Rect,
    },
    svg::{
        ScaledRadii,
        Shape,
        inset_radii,
        write_border_path,
        write_inset_edge,
        write_round_rect,
    },
};
use std::fmt::Write;
use track::Track;

/// The narrowest side with room for the two lines and the gap of a double
/// border.
const DOUBLE_MIN_WIDTH: f32 = 3.0;

/// The shape that is filled with the paint of a border.
#[derive(Debug)]
pub(crate) struct BorderShape {
    size: (f32, f32),
    radii: ScaledRadii,
    border: Rect<f32>,
    kind: ShapeKind,
}

/// How a border is drawn.
#[derive(Debug)]
enum ShapeKind {
    /// A ring around the border box.
    Solid,
    /// Two rings each a third of the border width.
    Double,
    /// The path of the dashes or dots.
    Marks(String),
    /// A ring clipped to the path of the dashes or dots so that gradients are
    /// laid out over the border box.
    ClippedRing(String),
}

impl BorderShape {
    /// `colors_only` tells if the border is painted with plain colors only.
    pub(crate) fn new(
        style: BorderStyle,
        size: (f32, f32),
        radii: ScaledRadii,
        border: Rect<f32>,
        colors_only: bool,
    ) -> Result<Self, std::fmt::Error> {
        let kind = match style {
            BorderStyle::Double if has_room_for_double(border) => ShapeKind::Double,
            BorderStyle::Solid | BorderStyle::Double => ShapeKind::Solid,
            BorderStyle::Dashed | BorderStyle::Dotted => {
                marks(style, size, radii, border, colors_only)?
            }
        };

        Ok(Self {
            size,
            radii,
            border,
            kind,
        })
    }

    /// Returns `true` if the path is made of rings which are filled with the
    /// even-odd rule.
    pub(crate) fn is_ring(&self) -> bool {
        !matches!(self.kind, ShapeKind::Marks(_))
    }

    /// Returns the path of the dashes or dots that clip the ring.
    pub(crate) fn clip(&self) -> Option<&str> {
        match &self.kind {
            ShapeKind::ClippedRing(d) => Some(d),
            _ => None,
        }
    }
}

impl Shape for BorderShape {
    fn write_path<T>(&self, out: &mut T) -> std::fmt::Result
    where
        T: Write,
    {
        let (w, h) = self.size;
        match &self.kind {
            ShapeKind::Solid | ShapeKind::ClippedRing(_) => {
                write_border_path(out, w, h, self.radii, self.border)
            }
            ShapeKind::Double => write_double_border_path(out, w, h, self.radii, self.border),
            ShapeKind::Marks(d) => out.write_str(d),
        }
    }
}

/// Returns how to draw a dashed or dotted border.
fn marks(
    style: BorderStyle,
    size: (f32, f32),
    radii: ScaledRadii,
    border: Rect<f32>,
    colors_only: bool,
) -> Result<ShapeKind, std::fmt::Error> {
    let Some(track) = Track::new(size, radii, border) else {
        return Ok(ShapeKind::Solid);
    };

    let mut d = String::new();
    let mut stays_inside = true;

    if style == BorderStyle::Dashed {
        track.write_dashes(&mut d)?;
    } else {
        stays_inside = track.write_dots(&mut d)? && dots_fit_corners(size, radii, border);
    }

    if d.is_empty() {
        Ok(ShapeKind::Solid)
    } else if colors_only && stays_inside {
        Ok(ShapeKind::Marks(d))
    } else {
        Ok(ShapeKind::ClippedRing(d))
    }
}

/// Writes the two rings of a double border.
fn write_double_border_path<T>(
    out: &mut T,
    w: f32,
    h: f32,
    r: ScaledRadii,
    border: Rect<f32>,
) -> std::fmt::Result
where
    T: Write,
{
    let (top, right, bottom, left) = border.tuple();
    let third = Rect::from_values(top / 3.0, right / 3.0, bottom / 3.0, left / 3.0);
    let two_thirds = Rect::from_values(
        2.0 * top / 3.0,
        2.0 * right / 3.0,
        2.0 * bottom / 3.0,
        2.0 * left / 3.0,
    );

    write_round_rect(out, 0.0, 0.0, w, h, r)?;
    write_inset_edge(out, w, h, r, third)?;
    write_inset_edge(out, w, h, r, two_thirds)?;
    write_inset_edge(out, w, h, r, border)
}

/// Returns `true` if every side with a border has room for the two lines and
/// the gap of a double border.
fn has_room_for_double(border: Rect<f32>) -> bool {
    let (top, right, bottom, left) = border.tuple();
    [top, right, bottom, left]
        .iter()
        .all(|&width| width == 0.0 || width >= DOUBLE_MIN_WIDTH)
}

/// Returns `true` if dots centered in the border stay inside it at every
/// corner.
fn dots_fit_corners((w, h): (f32, f32), radii: ScaledRadii, border: Rect<f32>) -> bool {
    let (top, right, bottom, left) = border.tuple();
    // border gets narrower where the inner corners are cut
    if !inset_radii(radii, border).fits(w - left - right, h - top - bottom) {
        return false;
    }

    [
        (left, top, radii.h_tl, radii.v_tl),
        (top, right, radii.h_tr, radii.v_tr),
        (right, bottom, radii.h_br, radii.v_br),
        (bottom, left, radii.h_bl, radii.v_bl),
    ]
    .into_iter()
    .all(|(before, after, rx, ry)| dots_fit_corner(before, after, rx, ry))
}

/// Returns `true` if dots stay inside a corner with the given radii between
/// sides with the widths `before` and `after`.
fn dots_fit_corner(before: f32, after: f32, rx: f32, ry: f32) -> bool {
    let is_sharp = rx == 0.0 && ry == 0.0;
    match (before > 0.0, after > 0.0) {
        (true, true) => before == after && rx == ry && (is_sharp || rx >= before),
        // arcs narrow a border that ends at the corner to nothing
        (true, false) | (false, true) => is_sharp,
        (false, false) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::str_sink;

    fn uniform(width: f32) -> Rect<f32> {
        Rect::from_values(width, width, width, width)
    }

    fn shape(style: BorderStyle, border: Rect<f32>, colors_only: bool) -> BorderShape {
        BorderShape::new(
            style,
            (100.0, 60.0),
            ScaledRadii::default(),
            border,
            colors_only,
        )
        .unwrap()
    }

    #[test]
    fn draws_joined_dashes_as_solid_border() {
        // no side has room for a gap
        let shape = BorderShape::new(
            BorderStyle::Dashed,
            (12.0, 12.0),
            ScaledRadii::default(),
            uniform(4.0),
            true,
        )
        .unwrap();
        assert!(matches!(shape.kind, ShapeKind::Solid));
    }

    #[test]
    fn clips_ring_to_dashes_painted_with_gradients() {
        let colors = shape(BorderStyle::Dashed, uniform(4.0), true);
        assert!(!colors.is_ring());
        assert!(colors.clip().is_none());

        let gradient = shape(BorderStyle::Dashed, uniform(4.0), false);
        assert!(gradient.is_ring());
        assert!(gradient.clip().is_some());
    }

    #[test]
    fn checks_whether_dots_fit_corners() {
        let size = (100.0, 60.0);
        assert!(dots_fit_corners(size, ScaledRadii::default(), uniform(4.0)));
        assert!(dots_fit_corners(
            size,
            ScaledRadii::circular(4.0, 10.0, 0.0, 20.0),
            uniform(4.0)
        ));
        // a round corner narrower than the border
        assert!(!dots_fit_corners(
            size,
            ScaledRadii::circular(2.0, 0.0, 0.0, 0.0),
            uniform(4.0)
        ));
        // sides of different widths
        let uneven = Rect::from_values(2.0, 4.0, 4.0, 4.0);
        assert!(!dots_fit_corners(size, ScaledRadii::default(), uneven));
        // free ends at sharp and round corners
        let bottom = Rect::from_values(0.0, 0.0, 4.0, 0.0);
        assert!(dots_fit_corners(size, ScaledRadii::default(), bottom));
        assert!(!dots_fit_corners(
            size,
            ScaledRadii::circular(0.0, 0.0, 12.0, 0.0),
            bottom
        ));
    }

    #[test]
    fn clips_ring_to_dots_that_may_not_fit() {
        let regular = shape(BorderStyle::Dotted, uniform(4.0), true);
        assert!(matches!(regular.kind, ShapeKind::Marks(_)));

        let uneven = shape(
            BorderStyle::Dotted,
            Rect::from_values(2.0, 4.0, 4.0, 4.0),
            true,
        );
        assert!(uneven.clip().is_some());
    }

    #[test]
    fn draws_double_border_as_two_rings() {
        let double = shape(BorderStyle::Double, uniform(6.0), true);
        assert!(double.is_ring());
        assert_eq!(
            str_sink(|out| double.write_path(out)),
            "M0 0 H100 V60 H0 ZM2 2 H98 V58 H2 ZM4 4 H96 V56 H4 ZM6 6 H94 V54 H6 Z"
        );

        // sides thinner than 3 pixels have no room for the gap
        let thin = shape(
            BorderStyle::Double,
            Rect::from_values(2.0, 6.0, 6.0, 6.0),
            true,
        );
        assert!(matches!(thin.kind, ShapeKind::Solid));
    }
}
