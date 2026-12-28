use crate::{
    primitives::{
        Rect,
        Size,
    },
    svg::{
        Contour,
        ScaledRadii,
    },
    utils::PathWriter,
};

/// Writes a path describing the filled area of a rectangle with optional
/// rounded corners.
pub(crate) fn write_fill_path<T>(out: &mut T, w: f32, h: f32, r: ScaledRadii) -> std::fmt::Result
where
    T: std::fmt::Write,
{
    write_round_rect(out, 0.0, 0.0, w, h, r)
}

/// Writes a path describing the border area of a rectangle.
///
/// The path consists of an outer ring and an inner ring inset by the border
/// widths.
pub(crate) fn write_border_path<T>(
    out: &mut T,
    w: f32,
    h: f32,
    r: ScaledRadii,
    border: Rect<f32>,
) -> std::fmt::Result
where
    T: std::fmt::Write,
{
    let (bt, br, bb, bl) = border.tuple();
    if bt + br + bb + bl == 0.0 {
        return Ok(());
    }

    write_round_rect(out, 0.0, 0.0, w, h, r)?; // outer ring
    write_inset_edge(out, w, h, r, border) // inner ring
}

/// Writes the edge of the border box inset by `inset`. Corners are rounded by
/// the radii left after the inset.
pub(crate) fn write_inset_edge<T>(
    out: &mut T,
    w: f32,
    h: f32,
    r: ScaledRadii,
    inset: Rect<f32>,
) -> std::fmt::Result
where
    T: std::fmt::Write,
{
    let (top, right, bottom, left) = inset.tuple();
    let (x1, y1, x2, y2) = (left, top, w - right, h - bottom);
    let radii = inset_radii(r, inset);

    if radii.fits(x2 - x1, y2 - y1) {
        return write_round_rect(out, x1, y1, x2, y2, radii);
    }

    match Contour::new(x1, y1, x2, y2, radii) {
        Some(edge) => edge.write(out),
        None => Ok(()),
    }
}

/// Writes a clipping path based on overflow rules and root scene bounds.
///
/// The resulting path restricts rendering to the specified axes while
/// respecting border insets and corner radii.
///
/// `clip_x` and `clip_y` choose the clipped axes.
pub(crate) fn write_clip_path<T>(
    out: &mut T,
    w: f32,
    h: f32,
    r: ScaledRadii,
    border: Rect<f32>,
    (clip_x, clip_y): (bool, bool),
    scene_size: Size<f32>,
) -> std::fmt::Result
where
    T: std::fmt::Write,
{
    let (bt, br, bb, bl) = border.tuple();
    let (scene_w, scene_h) = (scene_size.width(), scene_size.height());
    let (x1, y1) = (bl, bt);
    let (x2, y2) = (w - br, h - bb);
    // radii that overflow the padding box are scaled down
    let ir = inset_radii(r, border).fit(x2 - x1, y2 - y1);

    match (clip_x, clip_y) {
        // no clipping
        (false, false) => Ok(()),
        // full clipping
        (true, true) => write_round_rect(out, x1, y1, x2, y2, ir),
        // clip x (entire height of element is visible, bounded by root height)
        (true, false) => write_round_rect(out, x1, 0.0, x2, scene_h, ir),
        // clip y (entire width of element is visible, bounded by root width)
        (false, true) => write_round_rect(out, 0.0, y1, scene_w, y2, ir),
    }
}

/// Computes [`ScaledRadii`] inset by the provided border widths.
///
/// # Note
/// Radii are clamped to zero to avoid negative values.
pub(crate) fn inset_radii(r: ScaledRadii, border: Rect<f32>) -> ScaledRadii {
    let (bt, br, bb, bl) = border.tuple();
    ScaledRadii {
        h_tl: (r.h_tl - bl).max(0.0),
        h_tr: (r.h_tr - br).max(0.0),
        h_br: (r.h_br - br).max(0.0),
        h_bl: (r.h_bl - bl).max(0.0),
        //
        v_tl: (r.v_tl - bt).max(0.0),
        v_tr: (r.v_tr - bt).max(0.0),
        v_br: (r.v_br - bb).max(0.0),
        v_bl: (r.v_bl - bb).max(0.0),
    }
}

/// Writes a rectangular path with optional rounded corners.
pub(crate) fn write_round_rect<T>(
    out: &mut T,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    r: ScaledRadii,
) -> std::fmt::Result
where
    T: std::fmt::Write,
{
    if r.h_tl + r.h_tr + r.h_br + r.h_bl == 0.0 {
        PathWriter::new(out)
            .move_to(x1, y1)?
            .horizontal_to(x2)?
            .vertical_to(y2)?
            .horizontal_to(x1)?
            .close()
    } else {
        PathWriter::new(out)
            .move_to(x1 + r.h_tl, y1)?
            .horizontal_to(x2 - r.h_tr)?
            .arc_to(r.h_tr, r.v_tr, x2, y1 + r.v_tr)?
            .vertical_to(y2 - r.v_br)?
            .arc_to(r.h_br, r.v_br, x2 - r.h_br, y2)?
            .horizontal_to(x1 + r.h_bl)?
            .arc_to(r.h_bl, r.v_bl, x1, y2 - r.v_bl)?
            .vertical_to(y1 + r.v_tl)?
            .arc_to(r.h_tl, r.v_tl, x1 + r.h_tl, y1)?
            .close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        primitives::{
            Rect,
            Size,
        },
        svg::ScaledRadii,
        test_utils::str_sink,
    };

    fn rounded_radii(x: f32) -> ScaledRadii {
        ScaledRadii {
            h_tl: x,
            h_tr: x,
            h_br: x,
            h_bl: x,
            v_tl: x,
            v_tr: x,
            v_br: x,
            v_bl: x,
        }
    }

    #[test]
    fn renders_fill_path_with_zero_radius() {
        assert_eq!(
            str_sink(|out| write_fill_path(out, 100.0, 50.0, ScaledRadii::default())),
            "M0 0 H100 V50 H0 Z"
        );
    }

    #[test]
    fn renders_fill_path_with_radius() {
        assert_eq!(
            str_sink(|out| write_fill_path(out, 100.0, 50.0, rounded_radii(10.0))),
            "M10 0 H90 A10 10 0 0 1 100 10 V40 A10 10 0 0 1 90 50 H10 A10 10 0 0 1 0 40 V10 A10 10 0 0 1 10 0 Z"
        );
    }

    /// Radii of 90 and 30 on top corners of a 120px square.
    fn overflowing_radii() -> ScaledRadii {
        ScaledRadii {
            h_tl: 90.0,
            v_tl: 90.0,
            h_tr: 30.0,
            v_tr: 30.0,
            ..ScaledRadii::default()
        }
    }

    //

    #[test]
    fn renders_border_path_with_zero_border() {
        assert!(
            str_sink(|out| write_border_path(
                out,
                100.0,
                50.0,
                rounded_radii(10.0),
                Rect::from_values(0.0, 0.0, 0.0, 0.0)
            ))
            .is_empty()
        );
    }

    #[test]
    fn renders_border_path() {
        assert_eq!(
            str_sink(|out| write_border_path(
                out,
                100.0,
                50.0,
                rounded_radii(10.0),
                Rect::from_values(5.0, 6.0, 7.0, 8.0),
            )),
            "M10 0 H90 A10 10 0 0 1 100 10 V40 A10 10 0 0 1 90 50 H10 A10 10 0 0 1 0 40 V10 A10 10 0 0 1 10 0 ZM10 5 H90 A4 5 0 0 1 94 10 V40 A4 3 0 0 1 90 43 H10 A2 3 0 0 1 8 40 V10 A2 5 0 0 1 10 5 Z"
        );
    }

    #[test]
    fn cuts_inner_corner_where_it_meets_opposite_edge() {
        let path = str_sink(|out| {
            write_border_path(
                out,
                120.0,
                120.0,
                overflowing_radii(),
                Rect::from_values(12.0, 60.0, 12.0, 12.0),
            )
        });
        assert!(path.ends_with("ZM12 90 A78 78 0 0 1 60 18 V108 H12 V90 Z"));
    }

    //

    #[test]
    fn scales_clip_radii_that_overflow() {
        let path = str_sink(|out| {
            write_clip_path(
                out,
                120.0,
                120.0,
                overflowing_radii(),
                Rect::from_values(12.0, 60.0, 12.0, 12.0),
                (true, true),
                Size::from_values(200.0, 200.0),
            )
        });
        assert!(path.starts_with("M60 12 H60 "));
        assert!(path.ends_with("A48 48 0 0 1 60 12 Z"));
    }

    #[test]
    fn renders_clip_path_with_no_clipping() {
        assert!(
            str_sink(|out| {
                write_clip_path(
                    out,
                    100.0,
                    50.0,
                    rounded_radii(10.0),
                    Rect::from_values(5.0, 6.0, 7.0, 8.0),
                    (false, false),
                    Size::from_values(200.0, 200.0),
                )
            })
            .is_empty()
        );
    }

    #[test]
    fn renders_clip_path_with_full_clipping() {
        assert_eq!(
            str_sink(|out| {
                write_clip_path(
                    out,
                    100.0,
                    50.0,
                    rounded_radii(10.0),
                    Rect::from_values(5.0, 6.0, 7.0, 8.0),
                    (true, true),
                    Size::from_values(200.0, 200.0),
                )
            }),
            "M10 5 H90 A4 5 0 0 1 94 10 V40 A4 3 0 0 1 90 43 H10 A2 3 0 0 1 8 40 V10 A2 5 0 0 1 10 5 Z"
        );
    }

    #[test]
    fn renders_clip_path_with_clip_x() {
        assert_eq!(
            str_sink(|out| {
                write_clip_path(
                    out,
                    100.0,
                    50.0,
                    rounded_radii(10.0),
                    Rect::from_values(5.0, 6.0, 7.0, 8.0),
                    (true, false),
                    Size::from_values(200.0, 200.0),
                )
            }),
            "M10 0 H90 A4 5 0 0 1 94 5 V197 A4 3 0 0 1 90 200 H10 A2 3 0 0 1 8 197 V5 A2 5 0 0 1 10 0 Z"
        );
    }

    #[test]
    fn renders_clip_path_with_clip_y() {
        assert_eq!(
            str_sink(|out| {
                write_clip_path(
                    out,
                    100.0,
                    50.0,
                    rounded_radii(10.0),
                    Rect::from_values(5.0, 6.0, 7.0, 8.0),
                    (false, true),
                    Size::from_values(200.0, 200.0),
                )
            }),
            "M2 5 H196 A4 5 0 0 1 200 10 V40 A4 3 0 0 1 196 43 H2 A2 3 0 0 1 0 40 V10 A2 5 0 0 1 2 5 Z"
        );
    }
}
