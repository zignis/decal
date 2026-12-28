use crate::{
    macros::ff32,
    primitives::{
        IntoFloatPair,
        skew_transform,
        write_matrix_attr,
    },
    utils::IsDefault,
};
use smart_default::SmartDefault;
use std::fmt::Write;
use strict_num::FiniteF32;
use usvg::Transform;

/// The gradient transformation.
pub type GradientTransform = PaintTransform;

/// The pattern transformation.
pub type PatternTransform = PaintTransform;

/// The 2D transformation.
#[derive(Debug, Hash, Eq, PartialEq, Clone, SmartDefault)]
pub struct PaintTransform {
    #[default(ff32!(1.0))]
    sx: FiniteF32,
    kx: FiniteF32,
    ky: FiniteF32,
    #[default(ff32!(1.0))]
    sy: FiniteF32,
    tx: FiniteF32,
    ty: FiniteF32,
}

impl From<Transform> for PaintTransform {
    fn from(value: Transform) -> Self {
        PaintTransform {
            sx: ff32!(value.sx, 1.0),
            kx: ff32!(value.kx),
            ky: ff32!(value.ky),
            sy: ff32!(value.sy, 1.0),
            tx: ff32!(value.tx),
            ty: ff32!(value.ty),
        }
    }
}

impl IsDefault for PaintTransform {}

impl PaintTransform {
    /// Creates a new identity [`PaintTransform`] instance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if the transform represents the identity transformation.
    pub fn is_identity(&self) -> bool {
        self.is_default()
    }

    /// Translates the paint along both axes.
    pub fn translate<T>(self, value: T) -> Self
    where
        T: IntoFloatPair,
    {
        let (x, y) = value.into_float_pair();
        self.transform().post_translate(x, y).into()
    }

    /// Translates the paint along the x-axis.
    pub fn translate_x(self, value: f32) -> Self {
        self.transform().post_translate(value, 0.0).into()
    }

    /// Translates the paint along the y-axis.
    pub fn translate_y(self, value: f32) -> Self {
        self.transform().post_translate(0.0, value).into()
    }

    /// Scales the paint along both axes.
    pub fn scale<T>(self, value: T) -> Self
    where
        T: IntoFloatPair,
    {
        let (x, y) = value.into_float_pair();
        self.transform().post_scale(x, y).into()
    }

    /// Scales the paint along the x-axis.
    pub fn scale_x(self, value: f32) -> Self {
        self.transform().post_scale(value, 1.0).into()
    }

    /// Scales the paint along the y-axis.
    pub fn scale_y(self, value: f32) -> Self {
        self.transform().post_scale(1.0, value).into()
    }

    /// Rotates the paint around the coordinate origin.
    ///
    /// The angle is in degrees.
    pub fn rotate(self, angle: f32) -> Self {
        self.transform().post_rotate(angle).into()
    }

    /// Rotates the paint around a specific point.
    ///
    /// The angle is in degrees.
    pub fn rotate_at(self, angle: f32, x: f32, y: f32) -> Self {
        self.transform().post_rotate_at(angle, x, y).into()
    }

    /// Skews the paint along both axes.
    ///
    /// The angles are in degrees.
    pub fn skew<T>(self, value: T) -> Self
    where
        T: IntoFloatPair,
    {
        let (x, y) = value.into_float_pair();
        self.transform().post_concat(skew_transform(x, y)).into()
    }

    /// Skews the paint along the x-axis.
    ///
    /// The angle is in degrees.
    pub fn skew_x(self, angle: f32) -> Self {
        self.transform()
            .post_concat(skew_transform(angle, 0.0))
            .into()
    }

    /// Skews the paint along the y-axis.
    ///
    /// The angle is in degrees.
    pub fn skew_y(self, angle: f32) -> Self {
        self.transform()
            .post_concat(skew_transform(0.0, angle))
            .into()
    }

    /// Writes the resolved transform as an SVG matrix attribute.
    pub(crate) fn write<T>(&self, out: &mut T, attr_name: &str) -> std::fmt::Result
    where
        T: Write,
    {
        write_matrix_attr(out, attr_name, self.transform())
    }

    /// Converts the current [`PaintTransform`] into [`tiny_skia::Transform`].
    fn transform(&self) -> Transform {
        Transform {
            sx: self.sx.get(),
            kx: self.kx.get(),
            ky: self.ky.get(),
            sy: self.sy.get(),
            tx: self.tx.get(),
            ty: self.ty.get(),
        }
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::PaintTransform;
    use crate::{
        json::{
            List,
            Number,
            Shorthand,
            Values,
            schema::impl_schema,
        },
        primitives::{
            Axes,
            MATRIX_NOT_FIRST,
            Matrix,
            matrix,
        },
    };
    use serde::{
        Deserialize,
        Deserializer,
        Serialize,
        Serializer,
        de::Error,
    };

    /// A step of the transform of a paint with the name of a method.
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    #[cfg_attr(
        feature = "schemars",
        derive(schemars::JsonSchema),
        schemars(rename = "PaintTransform")
    )]
    enum PaintTransformStep {
        /// A transform matrix.
        Matrix(Matrix),
        /// Moves the paint along both axes.
        Translate(Axes),
        /// Moves the paint along the x-axis.
        TranslateX(Number<f32>),
        /// Moves the paint along the y-axis.
        TranslateY(Number<f32>),
        /// Scales the paint along both axes.
        Scale(Axes),
        /// Scales the paint along the x-axis.
        ScaleX(Number<f32>),
        /// Scales the paint along the y-axis.
        ScaleY(Number<f32>),
        /// Rotates the paint around the origin by an angle in degrees.
        Rotate(Number<f32>),
        /// Rotates the paint by an angle in degrees around a point. The values
        /// are the angle and the x and y coordinate of the point.
        RotateAt(Values<Number<f32>, 3>),
        /// Skews the paint along both axes by angles in degrees.
        Skew(Axes),
        /// Skews the paint along the x-axis by an angle in degrees.
        SkewX(Number<f32>),
        /// Skews the paint along the y-axis by an angle in degrees.
        SkewY(Number<f32>),
    }

    /// The steps of a paint transform are merged into one matrix.
    impl Serialize for PaintTransform {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            PaintTransformStep::Matrix(matrix(self.transform())).serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for PaintTransform {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let List(steps) = List::<PaintTransformStep>::deserialize(deserializer)?;
            let mut tf = Self::new();

            for (idx, step) in steps.into_iter().enumerate() {
                tf = match step {
                    PaintTransformStep::Matrix(Values(matrix)) if idx == 0 => {
                        let [sx, ky, kx, sy, tx, ty] = matrix.map(|Number(value)| value);
                        usvg::Transform::from_row(sx, ky, kx, sy, tx, ty).into()
                    }
                    PaintTransformStep::Matrix(_) => {
                        return Err(D::Error::custom(MATRIX_NOT_FIRST));
                    }
                    PaintTransformStep::Translate(Shorthand([x, y])) => tf.translate((x.0, y.0)),
                    PaintTransformStep::TranslateX(x) => tf.translate_x(x.0),
                    PaintTransformStep::TranslateY(y) => tf.translate_y(y.0),
                    PaintTransformStep::Scale(Shorthand([x, y])) => tf.scale((x.0, y.0)),
                    PaintTransformStep::ScaleX(x) => tf.scale_x(x.0),
                    PaintTransformStep::ScaleY(y) => tf.scale_y(y.0),
                    PaintTransformStep::Rotate(angle) => tf.rotate(angle.0),
                    PaintTransformStep::RotateAt(Values([angle, x, y])) => {
                        tf.rotate_at(angle.0, x.0, y.0)
                    }
                    PaintTransformStep::Skew(Shorthand([x, y])) => tf.skew((x.0, y.0)),
                    PaintTransformStep::SkewX(angle) => tf.skew_x(angle.0),
                    PaintTransformStep::SkewY(angle) => tf.skew_y(angle.0),
                };
            }

            Ok(tf)
        }
    }

    impl_schema!(inline [] PaintTransform, |generator| {
        generator.subschema_for::<List<PaintTransformStep>>()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::str_sink;

    fn transform_sink(tf: PaintTransform) -> String {
        str_sink(|out| tf.write(out, "key"))
    }

    #[test]
    fn defaults_to_identity() {
        let tf = PaintTransform::new();
        assert!(tf.is_identity());
        assert!(tf.is_default());
        assert!(transform_sink(tf).is_empty());
    }

    //

    #[test]
    fn translates_xy() {
        let tf = PaintTransform::new().translate((1.0, 2.0)).transform();
        assert_eq!(tf.tx, 1.0);
        assert_eq!(tf.ty, 2.0);
    }

    #[test]
    fn translates_x() {
        let tf = PaintTransform::new().translate_x(1.0).transform();
        assert_eq!(tf.tx, 1.0);
        assert_eq!(tf.ty, 0.0);
    }

    #[test]
    fn translates_y() {
        let tf = PaintTransform::new().translate_y(1.0).transform();
        assert_eq!(tf.ty, 1.0);
        assert_eq!(tf.tx, 0.0);
    }

    //

    #[test]
    fn scales_uniformly() {
        let tf = PaintTransform::new().scale(2.0).transform();
        assert_eq!(tf.sx, 2.0);
        assert_eq!(tf.sy, 2.0);
    }

    #[test]
    fn scales_xy() {
        let tf = PaintTransform::new().scale((2.0, 2.5)).transform();
        assert_eq!(tf.sx, 2.0);
        assert_eq!(tf.sy, 2.5);
    }

    #[test]
    fn scales_x() {
        let tf = PaintTransform::new().scale_x(2.0).transform();
        assert_eq!(tf.sx, 2.0);
        assert_eq!(tf.sy, 1.0);
    }

    #[test]
    fn scales_y() {
        let tf = PaintTransform::new().scale_y(2.0).transform();
        assert_eq!(tf.sy, 2.0);
        assert_eq!(tf.sx, 1.0);
    }

    //

    fn assert_approx(left: f32, right: f32) {
        assert!((left - right).abs() < 1e-5, "{left} != {right}");
    }

    #[test]
    fn skews_uniformly() {
        let tf = PaintTransform::new().skew(45.0).transform();
        assert_approx(tf.kx, 1.0);
        assert_approx(tf.ky, 1.0);
    }

    #[test]
    fn skews_xy() {
        let tf = PaintTransform::new().skew((45.0, 30.0)).transform();
        assert_approx(tf.kx, 1.0);
        assert_approx(tf.ky, 30f32.to_radians().tan());
    }

    #[test]
    fn skews_x() {
        let tf = PaintTransform::new().skew_x(45.0).transform();
        assert_approx(tf.kx, 1.0);
        assert_eq!(tf.ky, 0.0);
    }

    #[test]
    fn skews_y() {
        let tf = PaintTransform::new().skew_y(45.0).transform();
        assert_approx(tf.ky, 1.0);
        assert_eq!(tf.kx, 0.0);
    }

    //

    #[test]
    fn does_not_render_identity_matrix() {
        assert!(transform_sink(PaintTransform::default()).is_empty());
    }

    #[test]
    fn renders_matrix() {
        assert_eq!(
            transform_sink(PaintTransform::new().scale(2.5).translate((10.0, 5.0))),
            r#" key="matrix(2.5 0 0 2.5 10 5)""#
        );
    }
}
