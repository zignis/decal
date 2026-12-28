use super::{
    RotationAnchor,
    Transform,
    TransformOperation,
};
use crate::json::{
    List,
    Number,
    Shorthand,
    Values,
    schema::impl_schema,
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::Error,
};

pub(crate) const MATRIX_NOT_FIRST: &str = "`matrix` must be the first transform";

/// The values of a matrix in the order of [`Transform::matrix`].
pub(crate) type Matrix = Values<Number<f32>, 6>;
/// The values of both axes or a single value for both.
pub(crate) type Axes = Shorthand<Number<f32>, 2>;

/// A step of a transform with the name of a method.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(
    feature = "schemars",
    derive(schemars::JsonSchema),
    schemars(rename = "Transform")
)]
enum TransformStep {
    /// A transform matrix.
    Matrix(Matrix),
    /// Moves the node along both axes.
    Translate(Axes),
    /// Moves the node along the x-axis.
    TranslateX(Number<f32>),
    /// Moves the node along the y-axis.
    TranslateY(Number<f32>),
    /// Scales the node along both axes.
    Scale(Axes),
    /// Scales the node along the x-axis.
    ScaleX(Number<f32>),
    /// Scales the node along the y-axis.
    ScaleY(Number<f32>),
    /// Rotates the node around its center by an angle in degrees.
    Rotate(Number<f32>),
    /// Rotates the node around the top left corner of its parent by an angle in
    /// degrees.
    RotateOrigin(Number<f32>),
    /// Rotates the node by an angle in degrees around a point. The values are
    /// the angle and the x and y coordinate of the point.
    RotateAt(Values<Number<f32>, 3>),
    /// Rotates the node in 3D around the horizontal axis by an angle in
    /// degrees.
    RotateX(Number<f32>),
    /// Rotates the node in 3D around the vertical axis by an angle in degrees.
    RotateY(Number<f32>),
    /// Skews the node along both axes by angles in degrees.
    Skew(Axes),
    /// Skews the node along the x-axis by an angle in degrees.
    SkewX(Number<f32>),
    /// Skews the node along the y-axis by an angle in degrees.
    SkewY(Number<f32>),
}

impl From<&TransformOperation> for TransformStep {
    fn from(operation: &TransformOperation) -> Self {
        let pair = |x, y| Shorthand([Number(x), Number(y)]);

        match *operation {
            TransformOperation::Translate(x, y) => Self::Translate(pair(x, y)),
            TransformOperation::Scale(x, y) => Self::Scale(pair(x, y)),
            TransformOperation::Rotate(angle, RotationAnchor::Center) => {
                Self::Rotate(Number(angle))
            }
            TransformOperation::Rotate(angle, RotationAnchor::Origin) => {
                Self::RotateOrigin(Number(angle))
            }
            TransformOperation::Rotate(angle, RotationAnchor::Point(x, y)) => {
                Self::RotateAt(Values([angle, x, y].map(Number)))
            }
            TransformOperation::RotateX(angle) => Self::RotateX(Number(angle)),
            TransformOperation::RotateY(angle) => Self::RotateY(Number(angle)),
            TransformOperation::Skew(x, y) => Self::Skew(pair(x, y)),
        }
    }
}

/// Returns the matrix in the order of [`Transform::matrix`].
pub(crate) fn matrix(tf: usvg::Transform) -> Matrix {
    Values([tf.sx, tf.ky, tf.kx, tf.sy, tf.tx, tf.ty].map(Number))
}

impl Serialize for Transform {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let initial = self.initial_tf.map(|tf| TransformStep::Matrix(matrix(tf)));
        let operations = self.operations.iter().map(TransformStep::from);
        List(initial.into_iter().chain(operations).collect()).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Transform {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let List(steps) = List::<TransformStep>::deserialize(deserializer)?;
        let mut tf = Self::new();

        for (idx, step) in steps.into_iter().enumerate() {
            tf = match step {
                TransformStep::Matrix(Values(matrix)) if idx == 0 => {
                    let [sx, ky, kx, sy, tx, ty] = matrix.map(|Number(value)| value);
                    Self::matrix(sx, ky, kx, sy, tx, ty)
                }
                TransformStep::Matrix(_) => return Err(D::Error::custom(MATRIX_NOT_FIRST)),
                TransformStep::Translate(Shorthand([x, y])) => tf.translate((x.0, y.0)),
                TransformStep::TranslateX(x) => tf.translate_x(x.0),
                TransformStep::TranslateY(y) => tf.translate_y(y.0),
                TransformStep::Scale(Shorthand([x, y])) => tf.scale((x.0, y.0)),
                TransformStep::ScaleX(x) => tf.scale_x(x.0),
                TransformStep::ScaleY(y) => tf.scale_y(y.0),
                TransformStep::Rotate(angle) => tf.rotate(angle.0),
                TransformStep::RotateOrigin(angle) => tf.rotate_origin(angle.0),
                TransformStep::RotateAt(Values([angle, x, y])) => tf.rotate_at(angle.0, x.0, y.0),
                TransformStep::RotateX(angle) => tf.rotate_x(angle.0),
                TransformStep::RotateY(angle) => tf.rotate_y(angle.0),
                TransformStep::Skew(Shorthand([x, y])) => tf.skew((x.0, y.0)),
                TransformStep::SkewX(angle) => tf.skew_x(angle.0),
                TransformStep::SkewY(angle) => tf.skew_y(angle.0),
            };
        }

        Ok(tf)
    }
}

impl_schema!(inline [] Transform, |generator| {
    generator.subschema_for::<List<TransformStep>>()
});
