#![cfg(all(feature = "helpers", feature = "serde"))]

#[macro_use]
mod case;
#[cfg(all(feature = "grid", feature = "schemars"))]
mod coverage;
mod errors;
mod filters;
#[cfg(feature = "grid")]
mod grid;
mod nodes;
mod paints;
#[cfg(all(feature = "grid", feature = "schemars"))]
mod properties;
mod scenes;
#[cfg(feature = "schemars")]
mod schema;
mod transforms;
mod values;

/// Returns the cases of the entire public API.
#[cfg(all(feature = "grid", feature = "schemars"))]
fn all_cases() -> Vec<case::Case> {
    [
        nodes::cases(),
        paints::cases(),
        transforms::cases(),
        filters::cases(),
        grid::cases(),
        values::cases(),
        scenes::cases(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
