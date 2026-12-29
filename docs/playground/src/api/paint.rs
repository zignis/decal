use super::{
    ScriptResult,
    convert::{
        AnyLength,
        FloatPair,
        FromScript,
    },
    functions,
    methods,
};
use crate::translate::script_name;
use decal::prelude::*;
use rhai::{
    Dynamic,
    Engine,
};

pub(super) fn register(engine: &mut Engine) {
    lengths(engine);
    colors(engine);
    gradients(engine);
    patterns(engine);
    images(engine);
    transforms(engine);
    paths(engine);

    functions!(engine, Paint {
        none();
        color(value: Color);
        image(value: ImagePaint);
        linear_gradient(value: LinearGradient);
        radial_gradient(value: RadialGradient);
        pattern(value: Pattern);
    });

    engine.register_fn("into_layer", |paint: Dynamic| {
        PaintLayer::from_script(paint)
    });

    methods!(engine, PaintLayer {
        blend_mode(value: BlendMode);
        opacity(value: f32);
    });
}

fn lengths(engine: &mut Engine) {
    let zero = || AnyLength::Zero;
    let auto = || AnyLength::Auto;
    let units = |value| f32::from_script(value).map(AnyLength::Units);
    let percent = |value| f32::from_script(value).map(AnyLength::Percent);

    engine.register_fn(script_name("zero"), zero);
    engine.register_fn(script_name("auto"), auto);
    engine.register_fn(script_name("units"), units);
    engine.register_fn(script_name("pct"), percent);
    engine.register_fn("units", units);
    engine.register_fn("pct", percent);

    for ty in ["Length", "LengthPercentage"] {
        engine.register_fn(script_name(&format!("{ty}::zero")), zero);
        engine.register_fn(script_name(&format!("{ty}::auto")), auto);
        engine.register_fn(script_name(&format!("{ty}::units")), units);
        engine.register_fn(script_name(&format!("{ty}::percent")), percent);
    }
}

fn colors(engine: &mut Engine) {
    engine.register_fn(
        script_name("rgb"),
        |value: Dynamic| -> ScriptResult<Color> {
            if value.is_array() {
                return <(u8, u8, u8)>::from_script(value).map(rgb);
            }

            u32::from_script(value).map(rgb)
        },
    );

    engine.register_fn(
        script_name("rgba"),
        |value: Dynamic| -> ScriptResult<Color> {
            if value.is_array() {
                return <(u8, u8, u8, f32)>::from_script(value).map(rgba);
            }

            u32::from_script(value).map(rgba)
        },
    );

    functions!(engine, Color {
        rgb(r: u8, g: u8, b: u8);
        rgba(r: u8, g: u8, b: u8, a: f32);
    });

    // reads strings
    engine.register_fn(script_name("Color::parse"), Color::from_script);
}

fn gradients(engine: &mut Engine) {
    functions!(engine, LinearGradient {
        new();
        angle(angle: f32);
        top();
        top_right();
        right();
        bottom_right();
        bottom();
        bottom_left();
        left();
        top_left();
    });
    methods!(engine, LinearGradient {
        stop(value: Stop);
        stops(value: Vec<Stop>);
        units(value: Option<GradientUnits>);
        x1(value: Option<LengthPercentage>);
        y1(value: Option<LengthPercentage>);
        x2(value: Option<LengthPercentage>);
        y2(value: Option<LengthPercentage>);
        spread_method(value: Option<SpreadMethod>);
        transform(value: Option<GradientTransform>);
        color_interpolation(value: Option<ColorInterpolation>);
    });

    functions!(engine, RadialGradient { new(); });
    methods!(engine, RadialGradient {
        stop(value: Stop);
        stops(value: Vec<Stop>);
        units(value: Option<GradientUnits>);
        r(value: Option<LengthPercentage>);
        cx(value: Option<LengthPercentage>);
        cy(value: Option<LengthPercentage>);
        fx(value: Option<LengthPercentage>);
        fy(value: Option<LengthPercentage>);
        fr(value: Option<LengthPercentage>);
        spread_method(value: Option<SpreadMethod>);
        transform(value: Option<GradientTransform>);
        color_interpolation(value: Option<ColorInterpolation>);
    });

    functions!(engine, Stop { new(); });
    methods!(engine, Stop {
        offset(value: f32);
        offset_pct(value: f32);
        color(value: Color);
        opacity(value: f32);
    });
}

fn patterns(engine: &mut Engine) {
    functions!(engine, Pattern { new(content: String); });
    methods!(engine, Pattern {
        pattern_units(value: Option<PatternUnits>);
        pattern_content_units(value: Option<PatternContentUnits>);
        x(value: Option<LengthPercentage>);
        y(value: Option<LengthPercentage>);
        width(value: Option<LengthPercentage>);
        height(value: Option<LengthPercentage>);
        preserve_aspect_ratio(value: Option<PreserveAspectRatio>);
        view_box(value: Option<ViewBox>);
        transform(value: Option<PatternTransform>);
    });

    functions!(engine, ViewBox { new(min_x: f32, min_y: f32, width: f32, height: f32); });

    functions!(engine, PreserveAspectRatio { new(); });
    methods!(engine, PreserveAspectRatio {
        align_none();
        x_min_y_min();
        x_mid_y_min();
        x_max_y_min();
        x_min_y_mid();
        x_mid_y_mid();
        x_max_y_mid();
        x_min_y_max();
        x_mid_y_max();
        x_max_y_max();
        meet();
        slice();
    });
}

fn images(engine: &mut Engine) {
    functions!(engine, ImageSource {
        href(href: String);
        svg(markup: String);
    });

    functions!(engine, ImagePaint { new(source: ImageSource); });
    methods!(engine, ImagePaint {
        x(value: f32);
        y(value: f32);
        width(value: f32);
        height(value: f32);
        cross_origin(value: Option<CrossOrigin>);
        top_left();
        top_center();
        top_right();
        middle_left();
        center();
        middle_right();
        bottom_left();
        bottom_center();
        bottom_right();
    });
}

fn transforms(engine: &mut Engine) {
    functions!(engine, Transform {
        new();
        matrix(sx: f32, ky: f32, kx: f32, sy: f32, tx: f32, ty: f32);
    });
    functions!(engine, GradientTransform { new(); });
    functions!(engine, PatternTransform { new(); });

    /// methods shared by both transform types
    macro_rules! transform {
        ($ty:ty) => {
            methods!(engine, $ty {
                translate(value: FloatPair);
                translate_x(value: f32);
                translate_y(value: f32);
                scale(value: FloatPair);
                scale_x(value: f32);
                scale_y(value: f32);
                rotate(angle: f32);
                rotate_at(angle: f32, x: f32, y: f32);
                skew(value: FloatPair);
                skew_x(angle: f32);
                skew_y(angle: f32);
            });
        };
    }

    transform!(Transform);
    transform!(PatternTransform);

    methods!(engine, Transform {
        rotate_origin(angle: f32);
        rotate_x(angle: f32);
        rotate_y(angle: f32);
    });
}

fn paths(engine: &mut Engine) {
    functions!(engine, PathData {
        new();
        polyline(points: Vec<FloatPair>);
        polygon(points: Vec<FloatPair>);
    });
    methods!(engine, PathData {
        move_to(x: f32, y: f32);
        line_to(x: f32, y: f32);
        quad_to(x1: f32, y1: f32, x: f32, y: f32);
        cubic_to(x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32);
        close();
    });
}
