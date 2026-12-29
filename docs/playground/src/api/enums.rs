use super::{
    convert::opaque,
    functions,
};
use crate::translate::script_name;
use decal::{
    grid::{
        GridAutoFlow,
        RepetitionCount,
    },
    prelude::*,
};
use rhai::Engine;
use std::mem::discriminant;

/// Registers the variants of an enum.
macro_rules! variants {
    ($engine:expr, $ty:ident { $($variant:ident)* }) => {
        $($engine.register_fn(
            script_name(concat!(stringify!($ty), "::", stringify!($variant))),
            (|| $ty::$variant) as fn() -> $ty,
        );)*
    };
}

macro_rules! enums {
    ($($ty:ident { $($variant:ident)* })*) => {
        $(opaque!($ty);)*

        fn register_enums(engine: &mut Engine) {
            $(
                variants!(engine, $ty { $($variant)* });
                // used by `match`
                engine.register_fn("==", |a: $ty, b: $ty| discriminant(&a) == discriminant(&b));
            )*
        }
    };
}

enums! {
    AlignContent {
        Start End FlexStart FlexEnd Center Stretch SpaceBetween SpaceEvenly SpaceAround
    }
    AlignItems { Start End FlexStart FlexEnd Center Baseline Stretch }
    BlendMode {
        Normal Darken Multiply ColorBurn Lighten Screen ColorDodge Overlay
        SoftLight HardLight Difference Exclusion Hue Saturation Color Luminosity
    }
    BorderStyle { Solid Dashed Dotted Double }
    ChannelSelector { R G B A }
    ColorInterpolation { SRgb LinearRgb }
    CompositeOperator { Over In Out Atop Xor Lighter }
    CrossOrigin { Anonymous UseCredentials }
    Display { Block Flex Grid None }
    EdgeMode { Duplicate Wrap None }
    Ellipsize { None }
    FillRule { NonZero EvenOdd }
    FilterUnits { ObjectBoundingBox UserSpaceOnUse }
    FlexDirection { Row Column RowReverse ColumnReverse }
    FlexWrap { NoWrap Wrap WrapReverse }
    FontStyle { Normal Italic Oblique }
    FontWeight { Thin ExtraLight Light Normal Medium SemiBold Bold ExtraBold Black }
    GradientUnits { ObjectBoundingBox UserSpaceOnUse }
    GridAutoFlow { Row Column RowDense ColumnDense }
    MorphologyOperator { Erode Dilate }
    Overflow { Visible Hidden }
    PatternContentUnits { ObjectBoundingBox UserSpaceOnUse }
    PatternUnits { ObjectBoundingBox UserSpaceOnUse }
    Position { Relative Absolute }
    PrimitiveUnits { ObjectBoundingBox UserSpaceOnUse }
    RepetitionCount { AutoFill AutoFit }
    SpreadMethod { Pad Reflect Repeat }
    StencilScope { VectorGlyphs AllGlyphs }
    StencilType { Alpha Luminance }
    StrokeCap { Butt Round Square }
    StrokeJoin { Miter Round Bevel }
    TextAlign { Left Right Center Justified End }
    TextWrap { None Glyph Word WordOrGlyph }
    TurbulenceType { Turbulence FractalNoise }
}

pub(super) fn register(engine: &mut Engine) {
    register_enums(engine);

    // aliases
    variants!(engine, AlignSelf { Start End FlexStart FlexEnd Center Baseline Stretch });
    variants!(engine, JustifyItems { Start End FlexStart FlexEnd Center Baseline Stretch });
    variants!(engine, JustifySelf { Start End FlexStart FlexEnd Center Baseline Stretch });
    variants!(engine, JustifyContent {
        Start End FlexStart FlexEnd Center Stretch SpaceBetween SpaceEvenly SpaceAround
    });

    // variants with a value
    functions!(engine, CompositeOperator {
        arithmetic(k1: f32, k2: f32, k3: f32, k4: f32);
    });
    functions!(engine, Ellipsize {
        Start(lines: usize);
        Middle(lines: usize);
        End(lines: usize);
    });
    functions!(engine, FontWeight { Value(weight: u16); });
    functions!(engine, RepetitionCount { Count(count: u16); });
}
