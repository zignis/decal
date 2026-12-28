/// A 3D affine transform.
///
/// `linear[row][column]` maps the `column` axis into the `row` axis. The z-axis
/// points toward the viewer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Matrix3d {
    linear: [[f32; 3]; 3],
    translation: [f32; 3],
}

impl Matrix3d {
    /// The transform that leaves every point in place.
    const IDENTITY: Self = Self {
        linear: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: [0.0; 3],
    };

    pub(crate) fn from_translate(x: f32, y: f32, z: f32) -> Self {
        Self {
            translation: [x, y, z],
            ..Self::IDENTITY
        }
    }

    /// Creates a rotation around the x-axis by an angle in degrees.
    pub(crate) fn from_rotate_x(angle: f32) -> Self {
        let (sin, cos) = sin_cos(angle);
        Self {
            linear: [[1.0, 0.0, 0.0], [0.0, cos, -sin], [0.0, sin, cos]],
            translation: [0.0; 3],
        }
    }

    /// Creates a rotation around the y-axis by an angle in degrees.
    pub(crate) fn from_rotate_y(angle: f32) -> Self {
        let (sin, cos) = sin_cos(angle);
        Self {
            linear: [[cos, 0.0, sin], [0.0, 1.0, 0.0], [-sin, 0.0, cos]],
            translation: [0.0; 3],
        }
    }

    /// Maps a point through the transform.
    pub(crate) fn map_point(&self, point: [f32; 3]) -> [f32; 3] {
        let mut out = self.translation;

        for (row, value) in out.iter_mut().enumerate() {
            for (column, coord) in point.iter().enumerate() {
                *value += self.linear[row][column] * coord;
            }
        }

        out
    }

    /// Returns the transform that applies `self` and then `next`.
    pub(crate) fn then(&self, next: &Self) -> Self {
        let mut linear = [[0.0; 3]; 3];

        for (row, values) in linear.iter_mut().enumerate() {
            for (column, value) in values.iter_mut().enumerate() {
                for k in 0..3 {
                    *value += next.linear[row][k] * self.linear[k][column];
                }
            }
        }

        Self {
            linear,
            translation: next.map_point(self.translation),
        }
    }

    /// Projects the transform onto the xy-plane without the depth.
    pub(crate) fn to_2d(self) -> usvg::Transform {
        let [[sx, kx, _], [ky, sy, _], _] = self.linear;
        let [tx, ty, _] = self.translation;
        usvg::Transform::from_row(sx, ky, kx, sy, tx, ty)
    }
}

impl From<usvg::Transform> for Matrix3d {
    /// Embeds a 2D transform that keeps the depth.
    fn from(tf: usvg::Transform) -> Self {
        Self {
            linear: [[tf.sx, tf.kx, 0.0], [tf.ky, tf.sy, 0.0], [0.0, 0.0, 1.0]],
            translation: [tf.tx, tf.ty, 0.0],
        }
    }
}

/// Returns the sine and cosine of an angle in degrees.
fn sin_cos(angle: f32) -> (f32, f32) {
    match angle.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        _ => angle.to_radians().sin_cos(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeds_2d_transform() {
        let tf = usvg::Transform::from_row(1.0, 2.0, 3.0, 4.0, 5.0, 6.0);
        assert_eq!(Matrix3d::from(tf).to_2d(), tf);
    }

    #[test]
    fn maps_points() {
        let tf = Matrix3d::from_rotate_y(90.0).then(&Matrix3d::from_translate(1.0, 2.0, 3.0));
        assert_eq!(tf.map_point([1.0, 1.0, 0.0]), [1.0, 3.0, 2.0]);
    }

    #[test]
    fn composes_in_order() {
        let scale = Matrix3d::from(usvg::Transform::from_scale(2.0, 2.0));
        let shift = Matrix3d::from_translate(1.0, 0.0, 0.0);
        assert_eq!(
            scale.then(&shift).map_point([1.0, 0.0, 0.0]),
            [3.0, 0.0, 0.0]
        );
        assert_eq!(
            shift.then(&scale).map_point([1.0, 0.0, 0.0]),
            [4.0, 0.0, 0.0]
        );
    }

    #[test]
    fn rotates() {
        // top edge turns away from the viewer
        let [_, _, z] = Matrix3d::from_rotate_x(30.0).map_point([0.0, -1.0, 0.0]);
        assert!(z < 0.0);

        // right edge turns away from the viewer
        let [_, _, z] = Matrix3d::from_rotate_y(30.0).map_point([1.0, 0.0, 0.0]);
        assert!(z < 0.0);
    }

    #[test]
    fn quarter_turns_are_exact() {
        assert_eq!(sin_cos(90.0), (1.0, 0.0));
        assert_eq!(sin_cos(-90.0), (-1.0, 0.0));
        assert_eq!(sin_cos(540.0), (0.0, -1.0));
        assert_eq!(sin_cos(0.0), (0.0, 1.0));
        assert_eq!(sin_cos(360.0), (0.0, 1.0));
        assert_eq!(sin_cos(-720.0), (0.0, 1.0));
    }

    #[test]
    fn keeps_small_angles_precise() {
        // `rem_euclid` rounds a tiny negative angle up to a full turn
        let (sin, cos) = sin_cos(-1e-6);
        assert!(sin < 0.0);
        assert_eq!(cos, 1.0);
    }
}
