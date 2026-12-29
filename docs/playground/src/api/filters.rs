use super::{
    ScriptResult,
    convert::{
        FloatPair,
        FromScript,
    },
    dynamic,
    functions,
    methods,
};
use crate::translate::script_name;
use decal::{
    filters::filter_primitives::{
        self,
        Order,
        PrimitiveBuilder,
    },
    prelude::*,
};
use rhai::{
    Dynamic,
    Engine,
    FnPtr,
    NativeCallContext,
};
use std::rc::Rc;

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

    functions!(engine, FilterInput {
        source_graphic();
        source_alpha();
    });

    functions!(engine, CompositeOperator {
        over();
        out();
        atop();
        xor();
        lighter();
        arithmetic(k1: f32, k2: f32, k3: f32, k4: f32);
    });

    engine.register_fn(
        script_name("CompositeOperator::in"),
        CompositeOperator::r#in,
    );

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
    engine.register_type_with_name::<Rc<FilterContext>>("FilterContext");
    register_primitives(engine);
    engine.register_fn(
        "image",
        |ctx: Rc<FilterContext>, href: Dynamic| -> ScriptResult<Image> {
            let href = String::from_script(href)?;
            Ok(Image {
                ctx,
                build: Rc::new(move |ctx| ctx.image(&href)),
            })
        },
    );
}

/// Runs the closure of `Filter::new`.
fn custom_filter(call: NativeCallContext, build: FnPtr) -> ScriptResult<Filter> {
    let ctx = Rc::new(FilterContext::default());
    let _: Dynamic = build.call_within_context(&call, (ctx.clone(),))?;
    let ctx = Rc::into_inner(ctx).ok_or("the context can only be used inside of `Filter::new`")?;

    Ok(Filter::new(|filter_ctx| *filter_ctx = ctx))
}

/// Registers methods of a primitive.
macro_rules! primitive_methods {
    ($engine:ident, $ty:ident { $($name:ident($($arg:ident: $arg_ty:ty)?);)* }) => {$(
        $engine.register_fn(
            stringify!($name),
            (|$ty { ctx, build } $(, $arg)?| {
                $(let $arg = <$arg_ty>::from_script($arg)?;)?
                Ok($ty { ctx, build: Rc::new(move |ctx| build(ctx).$name($($arg.clone())?)) })
            }) as fn($ty $(, dynamic!($arg))?) -> ScriptResult<$ty>,
        );
    )*};
}

/// Defines the primitives of a filter.
macro_rules! primitives {
    ($($ty:ident { $($methods:tt)* })*) => {
        $(#[derive(Clone)]
        struct $ty {
            ctx: Rc<FilterContext>,
            build: Rc<dyn Fn(&FilterContext) -> PrimitiveBuilder<'_, filter_primitives::$ty>>,
        })*

        fn register_primitives(engine: &mut Engine) {
            $(
                engine.register_fn("finish", |this: $ty| (this.build)(&this.ctx).finish());
                primitive_methods!(engine, $ty {
                    x(value: Option<LengthPercentage>);
                    y(value: Option<LengthPercentage>);
                    width(value: Option<LengthPercentage>);
                    height(value: Option<LengthPercentage>);
                    $($methods)*
                });
            )*

            register_constructors(engine);
        }
    };
}

primitives! {
    Blend {
        input(value: FilterInput);
        input2(value: FilterInput);
        mode(value: BlendMode);
        color_interpolation(value: ColorInterpolation);
    }
    ColorMatrix {
        input(value: FilterInput);
        matrix(value: [[f32; 5]; 4]);
        saturate(value: f32);
        hue_rotate(value: f32);
        luminance_to_alpha();
        identity();
        color_interpolation(value: ColorInterpolation);
    }
    ComponentTransfer {
        input(value: FilterInput);
        func_r(value: TransferFunction);
        func_g(value: TransferFunction);
        func_b(value: TransferFunction);
        func_a(value: TransferFunction);
        color_interpolation(value: ColorInterpolation);
    }
    Composite {
        input(value: FilterInput);
        input2(value: FilterInput);
        operator(value: CompositeOperator);
        color_interpolation(value: ColorInterpolation);
    }
    ConvolveMatrix {
        input(value: FilterInput);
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
        input(value: FilterInput);
        lighting_color(value: Option<Color>);
        surface_scale(value: f32);
        diffuse_constant(value: f32);
        kernel_unit_length(value: FloatPair);
        color_interpolation(value: ColorInterpolation);
    }
    DisplacementMap {
        input(value: FilterInput);
        map(value: FilterInput);
        scale(value: f32);
        x_channel(value: ChannelSelector);
        y_channel(value: ChannelSelector);
        color_interpolation(value: ColorInterpolation);
    }
    DropShadow {
        input(value: FilterInput);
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
        input(value: FilterInput);
        std_deviation(value: FloatPair);
        edge_mode(value: EdgeMode);
        color_interpolation(value: ColorInterpolation);
    }
    Image {
        cross_origin(value: Option<CrossOrigin>);
        preserve_aspect_ratio(value: Option<PreserveAspectRatio>);
    }
    Merge {
        input(value: FilterInput);
        inputs(value: Vec<FilterInput>);
        color_interpolation(value: ColorInterpolation);
    }
    Morphology {
        input(value: FilterInput);
        operator(value: MorphologyOperator);
        radius(value: FloatPair);
        color_interpolation(value: ColorInterpolation);
    }
    Offset {
        input(value: FilterInput);
        dx(value: f32);
        dy(value: f32);
    }
    SpecularLighting {
        input(value: FilterInput);
        lighting_color(value: Option<Color>);
        surface_scale(value: f32);
        specular_constant(value: f32);
        specular_exponent(value: f32);
        kernel_unit_length(value: FloatPair);
        color_interpolation(value: ColorInterpolation);
    }
    Tile {
        input(value: FilterInput);
    }
    Turbulence {
        base_freq(value: FloatPair);
        num_octaves(value: u64);
        seed(value: u64);
        kind(value: TurbulenceType);
        fractal_noise();
        color_interpolation(value: ColorInterpolation);
    }
}

/// Defines the methods of the context that create primitives.
macro_rules! constructors {
    ($($name:ident($($arg:ident: $arg_ty:ty)?) -> $ty:ident;)*) => {
        fn register_constructors(engine: &mut Engine) {
            $(engine.register_fn(
                stringify!($name),
                |ctx: Rc<FilterContext> $(, $arg: Dynamic)?| -> ScriptResult<$ty> {
                    $(let $arg = <$arg_ty>::from_script($arg)?;)?
                    Ok($ty { ctx, build: Rc::new(move |ctx| ctx.$name($($arg.clone())?)) })
                },
            );)*
        }
    };
}

constructors! {
    blend() -> Blend;
    color_matrix() -> ColorMatrix;
    component_transfer() -> ComponentTransfer;
    composite() -> Composite;
    convolve_matrix(kernel: Vec<f32>) -> ConvolveMatrix;
    diffuse_lighting(light: LightSource) -> DiffuseLighting;
    displacement_map() -> DisplacementMap;
    drop_shadow() -> DropShadow;
    flood() -> Flood;
    gaussian_blur() -> GaussianBlur;
    merge() -> Merge;
    morphology() -> Morphology;
    offset() -> Offset;
    specular_lighting(light: LightSource) -> SpecularLighting;
    tile() -> Tile;
    turbulence() -> Turbulence;
}

impl FromScript for Order {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if value.is_array() {
            return <(u32, u32)>::from_script(value).map(Into::into);
        }

        u32::from_script(value).map(Into::into)
    }
}
