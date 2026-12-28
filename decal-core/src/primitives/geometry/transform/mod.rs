#[cfg(feature = "serde")]
mod json;

#[cfg(feature = "serde")]
pub(crate) use json::{
    Axes,
    MATRIX_NOT_FIRST,
    Matrix,
    matrix,
};

use super::matrix3d::Matrix3d;
use crate::utils::write_floats;
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
enum RotationAnchor {
    Center,          // rotate around object's center
    Origin,          // rotate around origin of system coords
    Point(f32, f32), // rotate around a point
}

#[derive(Debug, Clone, PartialEq)]
enum TransformOperation {
    Translate(f32, f32),
    Scale(f32, f32),
    Rotate(f32, RotationAnchor),
    RotateX(f32),
    RotateY(f32),
    Skew(f32, f32),
}

/// The node transformation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Transform {
    initial_tf: Option<usvg::Transform>,
    operations: Vec<TransformOperation>,
}

impl Transform {
    /// Creates a new identity [`Transform`] instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new [`Transform`] from the provided matrix values.
    ///
    /// The values are in the same order as [`usvg::Transform::from_row`].
    pub fn matrix(sx: f32, ky: f32, kx: f32, sy: f32, tx: f32, ty: f32) -> Self {
        Transform {
            initial_tf: Some(usvg::Transform::from_row(sx, ky, kx, sy, tx, ty)),
            ..Default::default()
        }
    }

    /// Adds an operation that is applied after the current ones.
    fn with(mut self, operation: TransformOperation) -> Self {
        self.operations.push(operation);
        self
    }

    /// Translates the node along both axes.
    pub fn translate<T>(self, value: T) -> Self
    where
        T: IntoFloatPair,
    {
        let (x, y) = value.into_float_pair();
        self.with(TransformOperation::Translate(x, y))
    }

    /// Translates the node along the x-axis.
    pub fn translate_x(self, value: f32) -> Self {
        self.with(TransformOperation::Translate(value, 0.0))
    }

    /// Translates the node along the y-axis.
    pub fn translate_y(self, value: f32) -> Self {
        self.with(TransformOperation::Translate(0.0, value))
    }

    /// Scales the node along both axes.
    pub fn scale<T>(self, value: T) -> Self
    where
        T: IntoFloatPair,
    {
        let (x, y) = value.into_float_pair();
        self.with(TransformOperation::Scale(x, y))
    }

    /// Scales the node along the x-axis.
    pub fn scale_x(self, value: f32) -> Self {
        self.with(TransformOperation::Scale(value, 1.0))
    }

    /// Scales the node along the y-axis.
    pub fn scale_y(self, value: f32) -> Self {
        self.with(TransformOperation::Scale(1.0, value))
    }

    /// Rotates the node around its center.
    ///
    /// The angle is in degrees.
    pub fn rotate(self, angle: f32) -> Self {
        self.with(TransformOperation::Rotate(angle, RotationAnchor::Center))
    }

    /// Rotates the node around the coordinate origin.
    ///
    /// The angle is in degrees.
    pub fn rotate_origin(self, angle: f32) -> Self {
        self.with(TransformOperation::Rotate(angle, RotationAnchor::Origin))
    }

    /// Rotates the node around a specific point.
    ///
    /// The angle is in degrees.
    pub fn rotate_at(self, angle: f32, x: f32, y: f32) -> Self {
        self.with(TransformOperation::Rotate(
            angle,
            RotationAnchor::Point(x, y),
        ))
    }

    /// Rotates the node around the horizontal axis through its center without
    /// perspective.
    ///
    /// The angle is in degrees.
    pub fn rotate_x(self, angle: f32) -> Self {
        self.with(TransformOperation::RotateX(angle))
    }

    /// Rotates the node around the vertical axis through its center without
    /// perspective.
    ///
    /// The angle is in degrees.
    pub fn rotate_y(self, angle: f32) -> Self {
        self.with(TransformOperation::RotateY(angle))
    }

    /// Skews the node along both axes.
    ///
    /// The angles are in degrees.
    pub fn skew<T>(self, value: T) -> Self
    where
        T: IntoFloatPair,
    {
        let (x, y) = value.into_float_pair();
        self.with(TransformOperation::Skew(x, y))
    }

    /// Skews the node along the x-axis.
    ///
    /// The angle is in degrees.
    pub fn skew_x(self, angle: f32) -> Self {
        self.with(TransformOperation::Skew(angle, 0.0))
    }

    /// Skews the node along the y-axis.
    ///
    /// The angle is in degrees.
    pub fn skew_y(self, angle: f32) -> Self {
        self.with(TransformOperation::Skew(0.0, angle))
    }

    /// Resolves the operations into a single matrix.
    ///
    /// `translate` is applied before the local transforms, and `size` is used
    /// for transforms around the center of the node.
    pub(crate) fn resolve(
        &self,
        pos: (f32, f32),
        translate: (f32, f32),
        size: (f32, f32),
    ) -> usvg::Transform {
        let initial = self
            .initial_tf
            .unwrap_or_default()
            .post_translate(translate.0, translate.1);
        let mut tf = Matrix3d::from(initial);
        let center = [pos.0 + size.0 / 2.0, pos.1 + size.1 / 2.0, 0.0];

        for op in &self.operations {
            // center of obj before ops
            let before = tf.map_point(center);

            let (step, recenter) = match *op {
                TransformOperation::Translate(x, y) => (Matrix3d::from_translate(x, y, 0.0), false),
                TransformOperation::Scale(x, y) => (usvg::Transform::from_scale(x, y).into(), true),
                TransformOperation::Rotate(angle, RotationAnchor::Center) => {
                    (usvg::Transform::from_rotate(angle).into(), true)
                }
                TransformOperation::Rotate(angle, RotationAnchor::Origin) => {
                    (usvg::Transform::from_rotate(angle).into(), false)
                }
                TransformOperation::Rotate(angle, RotationAnchor::Point(x, y)) => {
                    (usvg::Transform::from_rotate_at(angle, x, y).into(), false)
                }
                TransformOperation::RotateX(angle) => (Matrix3d::from_rotate_x(angle), true),
                TransformOperation::RotateY(angle) => (Matrix3d::from_rotate_y(angle), true),
                TransformOperation::Skew(x, y) => (skew_transform(x, y).into(), true),
            };

            tf = tf.then(&step);

            if recenter {
                // center of obj after ops
                let after = tf.map_point(center);
                let shift = Matrix3d::from_translate(
                    before[0] - after[0],
                    before[1] - after[1],
                    before[2] - after[2],
                );
                tf = tf.then(&shift);
            }
        }

        tf.to_2d()
    }
}

/// Returns `true` if shapes drawn with the transform can be seen. Transforms
/// that are not valid count as having no area.
pub(crate) fn has_area(tf: usvg::Transform) -> bool {
    let determinant = tf.sx * tf.sy - tf.kx * tf.ky;
    tf.is_valid() && determinant != 0.0
}

/// Creates a skew transform from angles in degrees.
pub(crate) fn skew_transform(x: f32, y: f32) -> usvg::Transform {
    usvg::Transform::from_skew(x.to_radians().tan(), y.to_radians().tan())
}

/// Writes a transform as an SVG `transform` attribute.
///
/// # Note
/// Identity and invalid transforms are omitted.
pub(crate) fn write_matrix<T>(out: &mut T, tf: usvg::Transform) -> std::fmt::Result
where
    T: Write,
{
    write_matrix_attr(out, "transform", tf)
}

/// Writes a transform as an SVG matrix attribute with the given name.
///
/// # Note
/// Identity and invalid transforms are omitted.
pub(crate) fn write_matrix_attr<T>(out: &mut T, name: &str, tf: usvg::Transform) -> std::fmt::Result
where
    T: Write,
{
    if tf.is_identity() || !tf.is_valid() {
        return Ok(());
    }

    write!(out, r#" {name}="matrix("#)?;
    write_floats(out, [tf.sx, tf.ky, tf.kx, tf.sy, tf.tx, tf.ty])?;
    out.write_str(r#")""#)
}

/// Conversion trait for values that can be interpreted as an `(x, y)` float
/// pair.
pub trait IntoFloatPair {
    /// Converts the value into a pair of floats.
    fn into_float_pair(self) -> (f32, f32);
}

impl IntoFloatPair for f32 {
    fn into_float_pair(self) -> (f32, f32) {
        (self, self)
    }
}

impl IntoFloatPair for (f32, f32) {
    fn into_float_pair(self) -> (f32, f32) {
        (self.0, self.1)
    }
}

impl IntoFloatPair for [f32; 2] {
    fn into_float_pair(self) -> (f32, f32) {
        IntoFloatPair::into_float_pair((self[0], self[1]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::str_sink;

    fn transform_sink(
        tf: Transform,
        pos: (f32, f32),
        translate: (f32, f32),
        size: (f32, f32),
    ) -> String {
        str_sink(|out| write_matrix(out, tf.resolve(pos, translate, size)))
    }

    #[test]
    fn defaults_to_identity() {
        assert!(transform_sink(Transform::new(), (0.0, 0.0), (0.0, 0.0), (10.0, 10.0)).is_empty());
    }

    #[test]
    fn explicit_matrix() {
        assert_eq!(
            transform_sink(
                Transform::matrix(0.4, 0.3, 0.2, 0.5, 10.0, 15.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(0.4 0.3 0.2 0.5 10 15)""#
        );
    }

    //

    #[test]
    fn translates_xy() {
        assert_eq!(
            transform_sink(
                Transform::new().translate((1.0, 2.0)),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0),
            ),
            r#" transform="matrix(1 0 0 1 1 2)""#
        );
    }

    #[test]
    fn translates_x() {
        assert_eq!(
            transform_sink(
                Transform::new().translate_x(5.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 0 0 1 5 0)""#
        );
    }

    #[test]
    fn translates_y() {
        assert_eq!(
            transform_sink(
                Transform::new().translate_y(5.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 0 0 1 0 5)""#
        );
    }

    //

    #[test]
    fn scales_uniformly() {
        assert_eq!(
            transform_sink(
                Transform::new().scale(2.5),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(2.5 0 0 2.5 -7.5 -7.5)""#
        );
    }

    #[test]
    fn scales_xy() {
        assert_eq!(
            transform_sink(
                Transform::new().scale((2.5, 4.5)),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(2.5 0 0 4.5 -7.5 -17.5)""#
        );
    }

    #[test]
    fn scales_x() {
        assert_eq!(
            transform_sink(
                Transform::new().scale_x(2.5),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(2.5 0 0 1 -7.5 0)""#
        );
    }

    #[test]
    fn scales_y() {
        assert_eq!(
            transform_sink(
                Transform::new().scale_y(2.5),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 0 0 2.5 0 -7.5)""#
        );
    }

    //

    #[test]
    fn rotates_about_center() {
        assert_eq!(
            transform_sink(
                Transform::new().rotate(45.0),
                (10.0, 10.0),
                (0.0, 0.0),
                (50.0, 50.0)
            ),
            r#" transform="matrix(0.7071 0.7071 -0.7071 0.7071 35 -14.4975)""#
        );
    }

    #[test]
    fn rotates_about_origin() {
        assert_eq!(
            transform_sink(
                Transform::new().rotate_origin(45.0),
                (10.0, 10.0),
                (0.0, 0.0),
                (50.0, 50.0)
            ),
            r#" transform="matrix(0.7071 0.7071 -0.7071 0.7071 0 0)""#
        );
    }

    #[test]
    fn rotates_at_point() {
        assert_eq!(
            transform_sink(
                Transform::new().rotate_at(45.0, 3.0, 5.0),
                (10.0, 10.0),
                (0.0, 0.0),
                (50.0, 50.0)
            ),
            r#" transform="matrix(0.7071 0.7071 -0.7071 0.7071 4.4142 -0.6569)""#
        );
    }

    //

    #[test]
    fn skews_uniformly() {
        assert_eq!(
            transform_sink(
                Transform::new().skew(30.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 0.5774 0.5774 1 -2.8868 -2.8868)""#
        );
    }

    #[test]
    fn skews_xy() {
        assert_eq!(
            transform_sink(
                Transform::new().skew((30.0, 45.0)),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 1 0.5774 1 -2.8868 -5)""#
        );
    }

    #[test]
    fn skews_x() {
        assert_eq!(
            transform_sink(
                Transform::new().skew_x(45.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 0 1 1 -5 0)""#
        );
    }

    #[test]
    fn skews_y() {
        assert_eq!(
            transform_sink(
                Transform::new().skew_y(45.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 1 0 1 0 -5)""#
        );
    }

    //

    #[test]
    fn rotates_about_x_axis() {
        assert_eq!(
            transform_sink(
                Transform::new().rotate_x(60.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(1 0 0 0.5 0 2.5)""#
        );
    }

    #[test]
    fn rotates_about_y_axis() {
        assert_eq!(
            transform_sink(
                Transform::new().rotate_y(60.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(0.5 0 0 1 2.5 0)""#
        );
    }

    #[test]
    fn shows_back_face_mirrored() {
        assert_eq!(
            transform_sink(
                Transform::new().rotate_y(180.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(-1 0 0 1 10 0)""#
        );
    }

    #[test]
    fn composes_rotations_in_3d() {
        // depth of the first rotation becomes a skew after the second
        assert_eq!(
            transform_sink(
                Transform::new().rotate_y(60.0).rotate_x(-45.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(0.5 -0.6124 0 0.7071 2.5 4.5263)""#
        );
    }

    #[test]
    fn rotates_after_other_operations() {
        assert_eq!(
            transform_sink(
                Transform::new().translate_x(5.0).rotate_y(60.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (10.0, 10.0)
            ),
            r#" transform="matrix(0.5 0 0 1 7.5 0)""#
        );
    }

    #[test]
    fn collapses_edge_on_nodes() {
        let resolve = |tf: Transform| tf.resolve((0.0, 0.0), (0.0, 0.0), (10.0, 10.0));

        assert!(!has_area(resolve(Transform::new().rotate_y(90.0))));
        assert!(!has_area(resolve(Transform::new().rotate_x(-90.0))));
        assert!(!has_area(resolve(
            Transform::new().rotate(30.0).rotate_x(270.0)
        )));
        assert!(!has_area(resolve(Transform::new().scale(0.0))));
        assert!(!has_area(resolve(Transform::new().scale_y(1e-8))));
        assert!(!has_area(resolve(Transform::new().rotate_x(f32::NAN))));

        assert!(has_area(resolve(Transform::new())));
        assert!(has_area(resolve(Transform::new().rotate_y(89.0))));
        assert!(has_area(resolve(Transform::new().rotate_y(180.0))));
    }

    //

    #[test]
    fn into_float_pair() {
        assert_eq!(1.5_f32.into_float_pair(), (1.5, 1.5));
        assert_eq!((1.0, 2.0).into_float_pair(), (1.0, 2.0));
        assert_eq!([1.0, 2.0].into_float_pair(), (1.0, 2.0));
    }
}
