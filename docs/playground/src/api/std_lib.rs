use super::{
    ScriptResult,
    convert::FromScript,
    mismatch,
};
use crate::translate::script_name;
use rhai::{
    Array,
    Dynamic,
    Engine,
    FnPtr,
    NativeCallContext,
};
use std::ops::{
    Range,
    RangeInclusive,
};

pub(super) fn register(engine: &mut Engine) {
    engine.register_fn(script_name("Some"), |value: Dynamic| value);
    engine.register_fn(script_name("None"), || ());

    for name in [
        "as_str", "clone", "cloned", "copied", "into", "to_owned", "to_vec", "unwrap",
    ] {
        engine.register_fn(name, |value: Dynamic| value);
    }

    numbers(engine);
    strings(engine);
    lists(engine);
}

fn numbers(engine: &mut Engine) {
    engine.register_fn(script_name("PI"), || std::f32::consts::PI);
    engine.register_fn(script_name("TAU"), || std::f32::consts::TAU);
    engine.register_fn("atan2", |y: f32, x: f32| y.atan2(x));
    engine.register_fn("ceil", |value: f32| value.ceil());
    engine.register_fn("clamp", |value: f32, min: f32, max: f32| {
        value.max(min).min(max)
    });
    engine.register_fn("clamp", |value: i64, min: i64, max: i64| {
        value.max(min).min(max)
    });
    engine.register_fn("powf", |value: f32, power: f32| value.powf(power));
    engine.register_fn("powi", |value: f32, power: i64| value.powi(power as i32));
}

fn strings(engine: &mut Engine) {
    engine.register_fn(script_name("String::new"), String::new);
    engine.register_fn(script_name("String::from"), |value: Dynamic| {
        String::from_script(value)
    });
    engine.register_fn("to_string", |value: f32| value.to_string());
    engine.register_fn("to_lowercase", |value: &str| value.to_lowercase());
    engine.register_fn("to_uppercase", |value: &str| value.to_uppercase());
    engine.register_fn("format", format);
}

fn lists(engine: &mut Engine) {
    engine.register_fn(script_name("Vec::new"), Array::new);
    engine.register_fn(
        "repeat",
        |value: Dynamic, len: Dynamic| -> ScriptResult<Array> {
            Ok(vec![value; usize::from_script(len)?])
        },
    );

    for name in ["collect", "into_iter", "iter"] {
        engine.register_fn(name, list);
    }

    engine.register_fn("rev", |values: Dynamic| -> ScriptResult<Array> {
        Ok(list(values)?.into_iter().rev().collect())
    });
    engine.register_fn("enumerate", |values: Dynamic| -> ScriptResult<Array> {
        let values = (0_i64..).zip(list(values)?);
        Ok(values.map(|(i, value)| pair(i.into(), value)).collect())
    });
    engine.register_fn("zip", |a: Dynamic, b: Dynamic| -> ScriptResult<Array> {
        let values = list(a)?.into_iter().zip(list(b)?);
        Ok(values.map(|(a, b)| pair(a, b)).collect())
    });
    engine.register_fn(
        "map",
        |call: NativeCallContext, values: Dynamic, f: FnPtr| -> ScriptResult<Array> {
            let values = list(values)?.into_iter();
            values
                .map(|value| f.call_within_context(&call, (value,)))
                .collect()
        },
    );
}

fn pair(a: Dynamic, b: Dynamic) -> Dynamic {
    vec![a, b].into()
}

/// Reads the values of a list or a range.
fn list(values: Dynamic) -> ScriptResult<Array> {
    if values.is::<Range<i64>>() {
        Ok(values.cast::<Range<i64>>().map(Into::into).collect())
    } else if values.is::<RangeInclusive<i64>>() {
        Ok(values
            .cast::<RangeInclusive<i64>>()
            .map(Into::into)
            .collect())
    } else {
        values
            .try_cast_result()
            .map_err(|values| mismatch("a list", &values))
    }
}

/// Formats a value like `format!`.
fn format(value: Dynamic, format: &str) -> String {
    let (width, precision) = format.split_once('.').unwrap_or((format, ""));
    let zeros = width.starts_with('0');
    let width = width.parse().unwrap_or(0);

    let text = match (value.as_float(), precision.parse::<usize>()) {
        (Ok(number), Ok(precision)) => format!("{number:.precision$}"),
        (Ok(number), _) => number.to_string(),
        _ => value.to_string(),
    };

    if zeros {
        format!("{text:0>width$}")
    } else if value.is_string() {
        format!("{text:width$}")
    } else {
        format!("{text:>width$}")
    }
}
