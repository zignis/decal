use crate::case::{
    Case,
    check,
};

mod conversions;
mod filters;
mod layout;
mod lengths;
mod nodes;
mod paints;
mod paths;
mod text;

pub fn cases() -> Vec<Case> {
    [
        lengths::cases(),
        conversions::cases(),
        layout::cases(),
        text::cases(),
        paths::cases(),
        nodes::cases(),
        paints::cases(),
        filters::cases(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[test]
fn values_match_json_output() {
    check(cases());
}
