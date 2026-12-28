use crate::{
    attributes::CornerRadius,
    primitives::LengthPercentage,
};

/// The corner radii scaled to fit within the bounds of an element.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ScaledRadii {
    pub(crate) h_tl: f32,
    pub(crate) v_tl: f32,
    pub(crate) h_tr: f32,
    pub(crate) v_tr: f32,
    pub(crate) h_br: f32,
    pub(crate) v_br: f32,
    pub(crate) h_bl: f32,
    pub(crate) v_bl: f32,
}

impl ScaledRadii {
    /// Creates circular corners from the radii of the top left, top right,
    /// bottom right and bottom left corner.
    #[cfg(test)]
    pub(crate) fn circular(tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        Self {
            h_tl: tl,
            v_tl: tl,
            h_tr: tr,
            v_tr: tr,
            h_br: br,
            v_br: br,
            h_bl: bl,
            v_bl: bl,
        }
    }

    /// Returns `true` if adjacent radii fit within the given width `w` and
    /// height `h` without overlapping.
    pub(crate) fn fits(&self, w: f32, h: f32) -> bool {
        self.fit_scale(w, h) >= 1.0
    }

    /// Scales all the radii by the same factor so that adjacent radii fit
    /// within the given width `w` and height `h`.
    pub(crate) fn fit(self, w: f32, h: f32) -> Self {
        // scale all the radii by min ratio if adjacent radii exceed the available edge
        // length
        let scale = self.fit_scale(w, h);
        if scale >= 1.0 {
            return self;
        }

        Self {
            h_tl: self.h_tl * scale,
            v_tl: self.v_tl * scale,
            h_tr: self.h_tr * scale,
            v_tr: self.v_tr * scale,
            h_br: self.h_br * scale,
            v_br: self.v_br * scale,
            h_bl: self.h_bl * scale,
            v_bl: self.v_bl * scale,
        }
    }

    /// Returns the factor that makes adjacent radii fit within the given width
    /// `w` and height `h`. It is at least `1.0` if they already fit.
    fn fit_scale(&self, w: f32, h: f32) -> f32 {
        let sides = [
            (self.h_tl + self.h_tr, w),
            (self.h_bl + self.h_br, w),
            (self.v_tl + self.v_bl, h),
            (self.v_tr + self.v_br, h),
        ];
        let mut scale = 1.0_f32;

        for (sum, length) in sides {
            if sum > 0.0 {
                scale = scale.min(length / sum);
            }
        }

        scale.max(0.0)
    }
}

/// Computes scaled corner radii that fit within the given width `w` and height
/// `h`.
pub(crate) fn compute_scaled_radii(r: CornerRadius, w: f32, h: f32) -> ScaledRadii {
    let resolve = |radius: LengthPercentage, length| radius.resolve_abs(length).unwrap_or_default();

    ScaledRadii {
        h_tl: resolve(r.top_left, w),
        v_tl: resolve(r.top_left, h),
        h_tr: resolve(r.top_right, w),
        v_tr: resolve(r.top_right, h),
        h_br: resolve(r.bottom_right, w),
        v_br: resolve(r.bottom_right, h),
        h_bl: resolve(r.bottom_left, w),
        v_bl: resolve(r.bottom_left, h),
    }
    .fit(w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attributes::{
        CornerRadius,
        IntoCornerRadius,
    };

    fn corner_radius<I>(value: I) -> CornerRadius
    where
        I: IntoCornerRadius,
    {
        value.into_corner_radius().unwrap()
    }

    #[test]
    fn defaults_to_zero() {
        let r = compute_scaled_radii(CornerRadius::default(), 100.0, 50.0);
        assert_eq!(r.h_tl, 0.0);
        assert_eq!(r.v_tl, 0.0);
        assert_eq!(r.h_tr, 0.0);
        assert_eq!(r.v_tr, 0.0);
        assert_eq!(r.h_br, 0.0);
        assert_eq!(r.v_br, 0.0);
        assert_eq!(r.h_bl, 0.0);
        assert_eq!(r.v_bl, 0.0);
    }

    #[test]
    fn radii_within_bounds_are_not_scaled() {
        // top-left, top-right, bottom-right, bottom-left
        let r = compute_scaled_radii(corner_radius([10, 11, 12, 13]), 100.0, 100.0);
        assert_eq!(r.h_tl, 10.0);
        assert_eq!(r.v_tl, 10.0);
        assert_eq!(r.h_tr, 11.0);
        assert_eq!(r.v_tr, 11.0);
        assert_eq!(r.h_br, 12.0);
        assert_eq!(r.v_br, 12.0);
        assert_eq!(r.h_bl, 13.0);
        assert_eq!(r.v_bl, 13.0);
    }

    #[test]
    fn horizontal_radii_scales_when_exceeding_width() {
        // top-left + top-right > width
        let r = compute_scaled_radii(corner_radius([40, 40, 0, 0]), 40.0, 100.0);
        assert_eq!(r.h_tl, 20.0);
        assert_eq!(r.v_tl, 20.0);
        assert_eq!(r.h_tr, 20.0);
        assert_eq!(r.v_tr, 20.0);
        assert_eq!(r.h_br, 0.0);
        assert_eq!(r.v_br, 0.0);
        assert_eq!(r.h_bl, 0.0);
        assert_eq!(r.v_bl, 0.0);
    }

    #[test]
    fn vertical_radii_scales_when_exceeding_height() {
        // top-left + bottom-left > height
        let r = compute_scaled_radii(corner_radius([40, 0, 0, 40]), 100.0, 40.0);
        assert_eq!(r.h_tl, 20.0);
        assert_eq!(r.v_tl, 20.0);
        assert_eq!(r.h_tr, 0.0);
        assert_eq!(r.v_tr, 0.0);
        assert_eq!(r.h_br, 0.0);
        assert_eq!(r.v_br, 0.0);
        assert_eq!(r.h_bl, 20.0);
        assert_eq!(r.v_bl, 20.0);
    }

    #[test]
    fn minimum_scale_factor() {
        // min scale from width, height
        let r = compute_scaled_radii(corner_radius([40, 40, 40, 40]), 80.0, 20.0);
        assert_eq!(r.h_tl, 10.0);
        assert_eq!(r.v_tl, 10.0);
        assert_eq!(r.h_tr, 10.0);
        assert_eq!(r.v_tr, 10.0);
        assert_eq!(r.h_br, 10.0);
        assert_eq!(r.v_br, 10.0);
        assert_eq!(r.h_bl, 10.0);
        assert_eq!(r.v_bl, 10.0);
    }

    #[test]
    fn reports_whether_radii_fit() {
        let r = compute_scaled_radii(corner_radius([30, 30, 0, 0]), 100.0, 100.0);
        assert!(r.fits(60.0, 100.0));
        assert!(!r.fits(50.0, 100.0));
        assert!(ScaledRadii::default().fits(0.0, 0.0));
    }

    #[test]
    fn fits_radii_into_smaller_box() {
        let r = compute_scaled_radii(corner_radius([30, 30, 0, 0]), 100.0, 100.0).fit(30.0, 100.0);
        assert_eq!(r.h_tl, 15.0);
        assert_eq!(r.v_tl, 15.0);
        assert_eq!(r.h_tr, 15.0);
        assert_eq!(r.v_tr, 15.0);
        assert_eq!(r.h_br, 0.0);
        assert_eq!(r.h_bl, 0.0);
    }
}
