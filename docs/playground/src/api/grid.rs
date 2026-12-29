use super::{
    ScriptResult,
    convert::{
        FromScript,
        opaque,
    },
    mismatch,
};
use crate::translate::script_name;
use decal::{
    grid::*,
    prelude::LengthPercentage,
};
use rhai::{
    Dynamic,
    Engine,
    Map,
};

opaque!(GridPlacement, TrackSize);

pub(super) fn register(engine: &mut Engine) {
    type SizeFn = fn(f32) -> TrackSize;

    let sizes: [(&str, SizeFn); 4] = [
        ("length", length),
        ("percent", percent),
        ("fr", fr),
        ("flex", flex),
    ];

    for (name, size) in sizes {
        engine.register_fn(script_name(name), move |value: Dynamic| {
            f32::from_script(value).map(size)
        });
    }

    engine.register_fn(
        script_name("fit_content"),
        |limit: Dynamic| -> ScriptResult<TrackSize> {
            LengthPercentage::from_script(limit).map(fit_content)
        },
    );
    engine.register_fn(script_name("min_content"), min_content::<TrackSize>);
    engine.register_fn(script_name("max_content"), max_content::<TrackSize>);
    engine.register_fn(script_name("minmax"), |min: TrackSize, max: TrackSize| {
        minmax::<TrackSize>(min.min, max.max)
    });

    for name in [
        "TrackSize::auto",
        "TemplateTrack::auto",
        "MinTrackSize::Auto",
        "MaxTrackSize::Auto",
    ] {
        engine.register_fn(script_name(name), TrackSize::auto);
    }

    engine.register_fn(
        script_name("repeat"),
        |count: Dynamic, tracks: Dynamic| -> ScriptResult<TemplateTrack> {
            let tracks = Vec::from_script(tracks)?;

            if count.is::<RepetitionCount>() {
                Ok(repeat(count.cast::<RepetitionCount>(), tracks))
            } else {
                Ok(repeat(u16::from_script(count)?, tracks))
            }
        },
    );

    engine.register_fn(
        script_name("evenly_sized_tracks"),
        |count: Dynamic| -> ScriptResult<Dynamic> {
            let tracks = evenly_sized_tracks(u16::from_script(count)?);
            Ok(tracks
                .into_iter()
                .map(Dynamic::from)
                .collect::<Vec<_>>()
                .into())
        },
    );

    engine.register_fn(
        script_name("line"),
        |idx: Dynamic| -> ScriptResult<GridPlacement> { i16::from_script(idx).map(line) },
    );
    engine.register_fn(
        script_name("span"),
        |tracks: Dynamic| -> ScriptResult<GridPlacement> { u16::from_script(tracks).map(span) },
    );
    engine.register_fn(script_name("GridPlacement::Auto"), || GridPlacement::Auto);
}

impl FromScript for TemplateTrack {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        match value.try_cast_result() {
            Ok(track) => Ok(track),
            Err(value) => TrackSize::from_script(value).map(Self::Single),
        }
    }
}

impl FromScript for Line {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let value = match value.try_cast_result::<GridPlacement>() {
            Ok(start) => return Ok(start.into()),
            Err(value) => value,
        };
        let mut fields = fields(value, "`Line`")?;

        Ok(Self {
            start: field(&mut fields, "start")?,
            end: field(&mut fields, "end")?,
        })
    }
}

impl FromScript for GridTemplateArea {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let mut fields = fields(value, "`GridTemplateArea`")?;

        Ok(Self {
            name: field(&mut fields, "name")?,
            row_start: field(&mut fields, "row_start")?,
            row_end: field(&mut fields, "row_end")?,
            column_start: field(&mut fields, "column_start")?,
            column_end: field(&mut fields, "column_end")?,
        })
    }
}

/// Reads the fields of a struct from a map.
fn fields(value: Dynamic, expected: &str) -> ScriptResult<Map> {
    value
        .try_cast_result()
        .map_err(|value| mismatch(expected, &value))
}

fn field<T: FromScript>(fields: &mut Map, name: &str) -> ScriptResult<T> {
    match fields.remove(name) {
        Some(value) => T::from_script(value),
        None => Err(format!("field `{name}` is missing").into()),
    }
}
