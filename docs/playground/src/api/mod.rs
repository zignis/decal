use rhai::{
    Dynamic,
    Engine,
    EvalAltResult,
    packages::{
        BasicArrayPackage,
        BasicMathPackage,
        CorePackage,
        LogicPackage,
        Package,
    },
};

mod convert;
mod enums;
mod filters;
mod grid;
mod nodes;
mod paint;
mod std_lib;

/// Operations a script can run before it is stopped.
const MAX_OPERATIONS: u64 = 5_000_000;
const MAX_CALL_LEVELS: usize = 64;
const MAX_EXPR_DEPTH: usize = 512;

type ScriptResult<T> = Result<T, Box<EvalAltResult>>;

/// Type of an argument in the macros.
macro_rules! dynamic {
    ($arg:ident) => {
        rhai::Dynamic
    };
}

/// Registers associated functions.
macro_rules! functions {
    ($engine:expr, $ty:ident { $($name:ident($($arg:ident: $arg_ty:ty),*);)* }) => {$(
        $engine.register_fn(
            $crate::translate::script_name(
                concat!(stringify!($ty), "::", stringify!($name)),
            ),
            // functions with the same signature share their wrapper code
            (|$($arg),*| Ok($ty::$name($(<$arg_ty as $crate::api::convert::FromScript>::from_script($arg)?),*)))
                as fn($($crate::api::dynamic!($arg)),*) -> $crate::api::ScriptResult<_>,
        );
    )*};
}

/// Registers methods that return the changed value.
macro_rules! methods {
    ($engine:expr, $ty:ty { $($name:ident($($arg:ident: $arg_ty:ty),*);)* }) => {$(
        $engine.register_fn(
            stringify!($name),
            (|this, $($arg),*| Ok(this.$name($(<$arg_ty as $crate::api::convert::FromScript>::from_script($arg)?),*)))
                as fn($ty, $($crate::api::dynamic!($arg)),*) -> $crate::api::ScriptResult<$ty>,
        );
    )*};
}

use dynamic;
use functions;
use methods;

/// Creates an engine that runs translated scripts.
pub fn engine() -> Engine {
    let mut engine = Engine::new_raw();
    engine.set_max_operations(MAX_OPERATIONS);
    engine.set_max_call_levels(MAX_CALL_LEVELS);
    engine.set_max_expr_depths(MAX_EXPR_DEPTH, MAX_EXPR_DEPTH);
    engine.set_strict_variables(true);
    engine.set_fail_on_invalid_map_property(true);

    CorePackage::new().register_into_engine(&mut engine);
    LogicPackage::new().register_into_engine(&mut engine);
    BasicMathPackage::new().register_into_engine(&mut engine);
    BasicArrayPackage::new().register_into_engine(&mut engine);

    std_lib::register(&mut engine);
    enums::register(&mut engine);
    paint::register(&mut engine);
    filters::register(&mut engine);
    grid::register(&mut engine);
    nodes::register(&mut engine);
    engine
}

/// Returns the name of a type for error messages.
pub fn type_label(name: &str) -> String {
    let label = match name {
        "()" => "`None`",
        "i64" => "an integer",
        "f32" => "a float",
        "bool" => "a bool",
        "string" | "&str | ImmutableString | String" => "a string",
        "array" => "a list",
        "map" => "a struct",
        "Fn" => "a closure",
        "range" | "range=" => "a range",
        _ => {
            // drop the mod and the generics
            let name = name.split('<').next().unwrap_or(name);
            let name = name.rsplit("::").next().unwrap_or(name);
            return format!("`{name}`");
        }
    };

    label.to_string()
}

/// Error for a value of the wrong type.
fn mismatch(expected: &str, value: &Dynamic) -> Box<EvalAltResult> {
    let found = type_label(value.type_name());
    format!("expected {expected}, found {found}").into()
}
