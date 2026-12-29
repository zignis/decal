use super::check_errors;

#[test]
fn errors_of_filters() {
    check_errors(
        "row",
        &[
            (
                r#""fx": "blur""#,
                r#"fx: expected a filter object like { "blur": 4 }, found "blur""#,
            ),
            (
                r#""fx": { "blurr": 4 }"#,
                "fx: `filter` has no property `blurr`",
            ),
            (
                r#""fx": {}"#,
                "fx: expected a preset like `blur` or `primitives`",
            ),
            (
                r#""fx": [{ "blur": 4 }, { "x": 4 }]"#,
                "fx[1]: expected a preset like `blur` or `primitives`",
            ),
            (
                r#""fx": { "blur": "4px" }"#,
                r#"fx.blur: expected a number, found "4px""#,
            ),
            (
                r#""fx": { "posterize": 256 }"#,
                "fx.posterize: expected a whole number from 0 to 255, found 256",
            ),
            (
                r#""fx": { "drop_shadow": { "blur": 4 } }"#,
                "fx.drop_shadow: `drop_shadow` has no property `blur`",
            ),
            (
                r#""fx": { "drop_shadow": 4 }"#,
                "fx.drop_shadow: expected a drop_shadow object, found 4",
            ),
            (
                r#""fx": { "primitives": { "type": "tile" } }"#,
                "fx.primitives: invalid type: map, expected a list of filter primitives",
            ),
            (
                r#""fx": { "primitives": [{ "type": "blur" }] }"#,
                "fx.primitives[0]: unknown variant `blur`, expected one of `flood`, `image`, \
                 `gaussian_blur`, `turbulence`, `color_matrix`, `component_transfer`, \
                 `displacement_map`, `composite`, `blend`, `merge`, `specular_lighting`, \
                 `diffuse_lighting`, `convolve_matrix`, `drop_shadow`, `morphology`, `offset`, \
                 `tile`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "offset", "std_deviation": 4 }] }"#,
                "fx.primitives[0]: `offset` has no property `std_deviation`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "flood", "input": "source_alpha" }] }"#,
                "fx.primitives[0]: `flood` has no property `input`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "offset", "input": "shadow" }] }"#,
                "fx.primitives[0]: no earlier primitive has the result `shadow`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "merge", "inputs": ["shadow"] }] }"#,
                "fx.primitives[0]: no earlier primitive has the result `shadow`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "tile", "result": "source_graphic" }] }"#,
                "fx.primitives[0]: `source_graphic` is already the name of an input",
            ),
            (
                r#""fx": { "primitives": [{ "type": "convolve_matrix" }] }"#,
                "fx.primitives[0]: missing field `kernel_matrix`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "image" }] }"#,
                "fx.primitives[0]: missing field `href`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "diffuse_lighting" }] }"#,
                "fx.primitives[0]: missing field `light_source`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "gaussian_blur", "std_deviation": -1 }] }"#,
                "fx.primitives[0].std_deviation: expected a number of at least 0, found -1",
            ),
            (
                r#""fx": { "primitives": [{ "type": "color_matrix", "matrix": "none" }] }"#,
                r#"fx.primitives[0].matrix: expected 4 rows with 5 numbers, "identity" or "luminance_to_alpha", found "none""#,
            ),
            (
                r#""fx": { "primitives": [{ "type": "color_matrix", "matrix": [[1]] }] }"#,
                "fx.primitives[0].matrix[0]: expected 5 values, found 1",
            ),
            (
                r#""fx": { "primitives": [{ "type": "color_matrix", "matrix": [[1, 0, 0, 0, 0]] }] }"#,
                "fx.primitives[0].matrix: expected 4 values, found 1",
            ),
            (
                r#""fx": { "primitives": [{ "type": "composite", "operator": "plus" }] }"#,
                "fx.primitives[0].operator: unknown variant `plus`, expected one of `over`, \
                 `in`, `out`, `atop`, `xor`, `lighter`, `arithmetic`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "composite", "operator": { "arithmetic": { "k1": 1 } } }] }"#,
                "fx.primitives[0].operator.arithmetic: missing field `k2`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "component_transfer", "func_r": { "table": [2] } }] }"#,
                "fx.primitives[0].func_r.table[0]: expected a number from 0 to 1, found 2",
            ),
            (
                r#""fx": { "primitives": [{ "type": "composite", "operator": { "arithmetic": [1, 0, 0, 0] } }] }"#,
                "fx.primitives[0].operator.arithmetic: invalid type: sequence, expected an object",
            ),
            (
                r#""fx": { "primitives": [{ "type": "composite", "operator": "arithmetic" }] }"#,
                "fx.primitives[0].operator: `arithmetic` needs a value",
            ),
            (
                r#""fx": { "primitives": [{ "type": "composite", "operator": { "over": null } }] }"#,
                "fx.primitives[0].operator: `over` has no value",
            ),
            (
                r#""fx": { "primitives": [{ "type": "component_transfer", "func_g": { "linear": { "slope": 1, "offset": 1 } } }] }"#,
                "fx.primitives[0].func_g.linear.offset: unknown field `offset`, expected `slope` or \
                 `intercept`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "diffuse_lighting", "light_source": { "sun": {} } }] }"#,
                "fx.primitives[0].light_source: unknown variant `sun`, expected one of \
                 `distant_light`, `point_light`, `spot_light`",
            ),
            (
                r#""fx": { "primitives": [{ "type": "diffuse_lighting", "light_source": { "point_light": { "x": 1 } } }] }"#,
                "fx.primitives[0].light_source.point_light: missing field `y`",
            ),
        ],
    );
}
