use super::{
    ScriptResult,
    convert::{
        FloatPair,
        FromScript,
    },
    dynamic,
    functions,
    methods,
    mismatch,
};
use crate::translate::script_name;
use context::{
    Context,
    Input,
    Primitive,
};
use decal::{
    filters::filter_primitives::{
        Blend,
        ColorMatrix,
        ComponentTransfer,
        Composite,
        ConvolveMatrix,
        DiffuseLighting,
        DisplacementMap,
        DropShadow,
        Flood,
        GaussianBlur,
        Image,
        Merge,
        Morphology,
        Offset,
        Order,
        SpecularLighting,
        Tile,
        Turbulence,
    },
    prelude::*,
};
use rhai::{
    Dynamic,
    Engine,
    FnPtr,
    NativeCallContext,
};

mod context;

pub(super) fn register(engine: &mut Engine) {
    functions!(engine, Filter {
        default();
        blur(amount: f32);
        brightness(amount: f32);
        contrast(amount: f32);
        drop_shadow(dx: f32, dy: f32, blur: f32, color: Option<Color>);
        grayscale(amount: f32);
        hue_rotate(angle: f32);
        invert(amount: f32);
        opacity(amount: f32);
        posterize(levels: u8);
        saturate(amount: f32);
        sepia(amount: f32);
    });

    engine.register_fn(script_name("Filter::new"), custom_filter);

    methods!(engine, Filter {
        filter_units(value: Option<FilterUnits>);
        primitive_units(value: Option<PrimitiveUnits>);
        color_interpolation(value: ColorInterpolation);
        x(value: Option<LengthPercentage>);
        y(value: Option<LengthPercentage>);
        width(value: Option<LengthPercentage>);
        height(value: Option<LengthPercentage>);
    });

    functions!(engine, TransferFunction {
        identity();
        table(values: Vec<f32>);
        discrete(values: Vec<f32>);
        linear(slope: f32, intercept: f32);
        gamma(amplitude: f32, exponent: f32, offset: f32);
    });

    functions!(engine, LightSource {
        distant_light(azimuth: f32, elevation: f32);
        point_light(x: f32, y: f32, z: f32);
        spot_light(
            location: (f32, f32, f32),
            points_at: (f32, f32, f32),
            specular_exponent: Option<f32>,
            limiting_cone_angle: Option<f32>
        );
    });

    // used in error messages
    engine.register_type_with_name::<Context>("FilterContext");
    engine.register_type_with_name::<Input>("FilterInput");
    engine.register_fn("source_graphic", |_: Context| Input::SourceGraphic);
    engine.register_fn("source_alpha", |_: Context| Input::SourceAlpha);
    engine.register_fn(script_name("FilterInput::from"), Input::from_script);
    engine.register_fn(
        "image",
        |ctx: Context, href: Dynamic| -> ScriptResult<Primitive<Image>> {
            let href = String::from_script(href)?;
            Ok(ctx.add(move |replay| replay.ctx.image(&href)))
        },
    );
    engine.register_fn(
        "merge",
        |ctx: Context, inputs: Dynamic| -> ScriptResult<Primitive<Merge>> {
            let inputs = Vec::from_script(inputs)?;
            Ok(ctx.add(move |replay| replay.ctx.merge(replay.inputs(inputs))))
        },
    );
    register_constructors(engine);
    register_primitives(engine);
}

/// Runs the closure of `Filter::new`.
fn custom_filter(call: NativeCallContext, build: FnPtr) -> ScriptResult<Filter> {
    let ctx = Context::default();
    let _: Dynamic = build.call_within_context(&call, (ctx.clone(),))?;
    Ok(ctx.into_filter())
}

/// Registers the methods of the context that add primitives.
macro_rules! constructors {
    ($($name:ident($($input:ident),* $(; $arg:ident: $arg_ty:ty)?);)*) => {
        fn register_constructors(engine: &mut Engine) {
            $(engine.register_fn(
                stringify!($name),
                |ctx: Context $(, $input: Dynamic)* $(, $arg: Dynamic)?| -> ScriptResult<Primitive<_>> {
                    $(let $input = Option::from_script($input)?;)*
                    $(let $arg = <$arg_ty>::from_script($arg)?;)?
                    Ok(ctx.add(move |replay| {
                        replay.ctx.$name($(replay.input($input),)* $($arg)?)
                    }))
                },
            );)*
        }
    };
}

constructors! {
    blend(input, input2);
    color_matrix(input);
    component_transfer(input);
    composite(input, input2);
    convolve_matrix(input; kernel: Vec<f32>);
    diffuse_lighting(input; light: LightSource);
    displacement_map(input, map);
    drop_shadow(input);
    flood();
    gaussian_blur(input);
    morphology(input);
    offset(input);
    specular_lighting(input; light: LightSource);
    tile(input);
    turbulence();
}

/// Registers methods of a primitive.
macro_rules! primitive_methods {
    ($engine:ident, $ty:ident { $($name:ident($($arg:ident: $arg_ty:ty)?);)* }) => {$(
        $engine.register_fn(
            stringify!($name),
            (|this $(, $arg)?| {
                $(let $arg = <$arg_ty>::from_script($arg)?;)?
                Ok(this.set(move |builder| builder.$name($($arg)?)))
            }) as fn(Primitive<$ty> $(, dynamic!($arg))?) -> ScriptResult<Primitive<$ty>>,
        );
    )*};
}

/// Defines the methods of the primitives.
macro_rules! primitives {
    ($($ty:ident { $($methods:tt)* })*) => {
        fn register_primitives(engine: &mut Engine) {
            $(
                engine.register_type_with_name::<Primitive<$ty>>(stringify!($ty));
                primitive_methods!(engine, $ty {
                    x(value: Option<LengthPercentage>);
                    y(value: Option<LengthPercentage>);
                    width(value: Option<LengthPercentage>);
                    height(value: Option<LengthPercentage>);
                    $($methods)*
                });
            )*
        }

        impl FromScript for Input {
            fn from_script(value: Dynamic) -> ScriptResult<Self> {
                $(if value.is::<Primitive<$ty>>() {
                    return Ok(value.cast::<Primitive<$ty>>().result());
                })*

                value
                    .try_cast_result()
                    .map_err(|value| mismatch("a filter input", &value))
            }
        }
    };
}

primitives! {
    Blend {
        mode(value: BlendMode);
        color_interpolation(value: ColorInterpolation);
    }
    ColorMatrix {
        matrix(value: [[f32; 5]; 4]);
        saturate(value: f32);
        hue_rotate(value: f32);
        luminance_to_alpha();
        identity();
        color_interpolation(value: ColorInterpolation);
    }
    ComponentTransfer {
        func_r(value: TransferFunction);
        func_g(value: TransferFunction);
        func_b(value: TransferFunction);
        func_a(value: TransferFunction);
        color_interpolation(value: ColorInterpolation);
    }
    Composite {
        operator(value: CompositeOperator);
        color_interpolation(value: ColorInterpolation);
    }
    ConvolveMatrix {
        order(value: Order);
        divisor(value: Option<f32>);
        bias(value: f32);
        target_x(value: Option<u32>);
        target_y(value: Option<u32>);
        edge_mode(value: EdgeMode);
        preserve_alpha(value: bool);
        color_interpolation(value: ColorInterpolation);
    }
    DiffuseLighting {
        lighting_color(value: Option<Color>);
        surface_scale(value: f32);
        diffuse_constant(value: f32);
        kernel_unit_length(value: FloatPair);
        color_interpolation(value: ColorInterpolation);
    }
    DisplacementMap {
        scale(value: f32);
        x_channel(value: ChannelSelector);
        y_channel(value: ChannelSelector);
        color_interpolation(value: ColorInterpolation);
    }
    DropShadow {
        dx(value: f32);
        dy(value: f32);
        std_deviation(value: FloatPair);
        flood_color(value: Option<Color>);
        flood_opacity(value: Option<f32>);
        color_interpolation(value: ColorInterpolation);
    }
    Flood {
        color(value: Color);
        opacity(value: f32);
    }
    GaussianBlur {
        std_deviation(value: FloatPair);
        edge_mode(value: EdgeMode);
        color_interpolation(value: ColorInterpolation);
    }
    Image {
        cross_origin(value: Option<CrossOrigin>);
        preserve_aspect_ratio(value: Option<PreserveAspectRatio>);
    }
    Merge {
        color_interpolation(value: ColorInterpolation);
    }
    Morphology {
        operator(value: MorphologyOperator);
        radius(value: FloatPair);
        color_interpolation(value: ColorInterpolation);
    }
    Offset {
        dx(value: f32);
        dy(value: f32);
    }
    SpecularLighting {
        lighting_color(value: Option<Color>);
        surface_scale(value: f32);
        specular_constant(value: f32);
        specular_exponent(value: f32);
        kernel_unit_length(value: FloatPair);
        color_interpolation(value: ColorInterpolation);
    }
    Tile {}
    Turbulence {
        base_freq(value: FloatPair);
        num_octaves(value: u64);
        seed(value: u64);
        kind(value: TurbulenceType);
        fractal_noise();
        color_interpolation(value: ColorInterpolation);
    }
}

impl FromScript for Order {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if value.is_array() {
            return <(u32, u32)>::from_script(value).map(Into::into);
        }

        u32::from_script(value).map(Into::into)
    }
}
