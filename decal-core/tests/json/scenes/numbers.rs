use crate::case::compare;
use decal::prelude::*;
use serde_json::Value;

/// Returns numbers from the whole range of `f32`.
fn numbers() -> Vec<f32> {
    let mut numbers = vec![
        0.0,
        0.1,
        1.0 / 3.0,
        16_777_216.0,
        16_777_218.0,
        f32::MIN,
        f32::MAX,
        f32::MIN_POSITIVE,
        f32::EPSILON,
        f32::from_bits(1),
    ];

    // bits are spread over all exponents
    let mut bits = 1_u32;

    for _ in 0..2000 {
        bits = bits.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        numbers.push(f32::from_bits(bits));
    }

    numbers.retain(|number| number.is_finite());
    numbers
}

#[test]
fn numbers_keep_their_digits() {
    for number in numbers() {
        let text = |scene: &Scene| serde_json::to_string(scene).unwrap();
        let is_kept = |scene: Scene| {
            let json = text(&scene);
            let read: Scene = serde_json::from_str(&json).unwrap();
            assert_eq!(compare(&read, &scene), Ok(()), "{json}");

            // js has the same numbers with more digits
            let value: Value = serde_json::from_str(&json).unwrap();
            let read: Scene = serde_json::from_value(value).unwrap();
            assert_eq!(compare(&read, &scene), Ok(()), "{json}");
        };

        is_kept(Scene::new(Row::new().flex_grow(number).finish()));
        is_kept(Scene::new(Row::new().width(number).finish()));
        is_kept(Scene::new(
            Row::new()
                .width(Length::percent_normalized(number))
                .finish(),
        ));
        is_kept(Scene::new(
            Row::new()
                .transform(Transform::new().translate((number, 1.0)))
                .finish(),
        ));
        #[cfg(feature = "grid")]
        is_kept(Scene::new(
            Grid::new()
                .grid_auto_rows(vec![decal::grid::fr(number), decal::grid::percent(number)])
                .finish(),
        ));
    }
}

#[test]
fn whole_numbers_have_no_fraction() {
    let json = |size: f32| {
        let scene = Scene::new(Row::new().font_size(size).finish());
        serde_json::to_string(&scene).unwrap()
    };

    assert_eq!(json(16.0), r#"{"type":"row","font_size":16}"#);
    assert_eq!(json(-16.0), r#"{"type":"row","font_size":-16}"#);
    assert_eq!(json(16.5), r#"{"type":"row","font_size":16.5}"#);
    assert_eq!(json(-0.0), r#"{"type":"row","font_size":-0.0}"#);
}

#[test]
fn numbers_that_are_not_finite_are_an_error() {
    for (node, number) in [
        (Row::new().flex_grow(f32::NAN), "NaN"),
        (Row::new().flex_shrink(f32::INFINITY), "inf"),
        (Row::new().aspect_ratio(f32::NEG_INFINITY), "-inf"),
        (Row::new().font_size(f32::NAN), "NaN"),
        (Row::new().line_height(f32::NAN), "NaN"),
        (Row::new().letter_spacing(f32::NAN), "NaN"),
    ] {
        let error = serde_json::to_string(&Scene::new(node.finish())).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("JSON cannot have the number {number}")
        );
    }
}
