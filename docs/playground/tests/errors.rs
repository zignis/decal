use decal_playground::{
    Options,
    Playground,
};

/// (scene src, its error, code that the error poitns to)
const CASES: &[(&str, &str, &str)] = &[
    // syntax
    (r#"Row { Text("a")"#, "this bracket is not closed", "{"),
    (
        r#"Row { Text("a" }"#,
        "this bracket does not match an open bracket",
        "}",
    ),
    (r#"Row { Text("a) }"#, "this string is not closed", r#"""#),
    ("let x = 5\nx", "expected `;`", "x"),
    (
        "let x = ",
        "unexpected end of input, expected an expression",
        "",
    ),
    (
        "unsafe {}",
        "this syntax is not supported in the playground",
        "unsafe {}",
    ),
    (
        r#"println!("a");"#,
        "this macro is not supported in the playground",
        "println",
    ),
    // names
    ("Row { Text(label) }", "cannot find `label`", "label"),
    (
        "Row { Text(label(1)) }",
        "cannot find `label` with 1 argument",
        "label",
    ),
    (
        r#"Row { Text("a").font_weight(FontWeight::Big) }"#,
        "cannot find `FontWeight::Big`",
        "FontWeight::Big",
    ),
    (
        r#"Row { Text("a").padding(1) }"#,
        "`Text` has no method `padding` with 1 argument",
        "padding",
    ),
    ("fn a() {} fn a() {}", "`a` is defined twice", "a"),
    ("let a = A { b: 1 }; a.c", "cannot find field `c`", "c"),
    // values
    (
        r#"Row { Text("a").font_size("big") }"#,
        "expected a number, found a string",
        "font_size",
    ),
    (
        r#"Row { Text("a").color(5) }"#,
        "expected a color or another paint, found an integer",
        "color",
    ),
    (
        "Color::rgb(300, 0, 0)",
        "300 is out of range for `u8`",
        "Color::rgb",
    ),
    (
        r#"FontFeature::on(b"ss1")"#,
        "expected 4 values, found 3",
        "FontFeature::on",
    ),
    (
        r#""a" + Filter::blur(1.0)"#,
        "cannot use `+` with a string and `Filter`",
        "+",
    ),
    ("1 / 0", "Division by zero: 1 / 0", "/"),
    // limits
    ("fn a() { a() } a()", "functions are nested too deeply", "a"),
    ("loop {}", "the scene takes too long to run", ""),
    ("let x = 5;", "the code must end with a scene", ""),
    ("Block {}", "scene does not have a valid size", ""),
    // JSON
    (
        r#"{ "type": "row", "gpa": 4 }"#,
        "`row` has no property `gpa`",
        r#""gpa""#,
    ),
    (
        r##"{ "type": "text", "content": "a", "color": "#ggg" }"##,
        r##"color: expected a CSS color or a paint object, found "#ggg""##,
        r##""#ggg""##,
    ),
    (
        r#"{ "type": "row", "opacity": -1.5, "gap": 4 }"#,
        "opacity: expected a number from 0 to 1, found -1.5",
        "-1.5",
    ),
    (
        r#"{ "type": "row", "opacity": -1.5 }"#,
        "opacity: expected a number from 0 to 1, found -1.5",
        "-1.5",
    ),
    (
        r#"{ "type": "row", "background": { "cx": 1, "type": "linear_gradient" } }"#,
        "background: `linear_gradient` has no property `cx`",
        r#""background""#,
    ),
    (
        r#"{ "type": "row", "visible": maybe }"#,
        "visible: expected value",
        "m",
    ),
    (r#"{ "type": "text" }"#, "missing field `content`", "}"),
    (r#"{ "type": "row", }"#, "trailing comma", "}"),
    ("{ é }", "key must be a string", "é"),
    ("{\n", "EOF while parsing an object", "\n"),
    (
        r#"{ "type": "row" }"#,
        "scene does not have a valid size",
        "",
    ),
];

#[test]
fn describes_errors() {
    let mut playground = Playground::new("IBM Plex Sans");

    for (source, message, code) in CASES {
        let error = playground.render(source, &Options::new()).unwrap_err();
        let units = source.encode_utf16().collect::<Vec<_>>();
        let range = error.from.unwrap_or(0)..error.to.unwrap_or(0);

        assert_eq!(error.message, *message, "{source}");
        assert_eq!(String::from_utf16_lossy(&units[range]), *code, "{source}");
    }
}
