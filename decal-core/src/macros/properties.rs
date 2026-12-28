/// Maps the JSON keys of a type to its fields.
///
/// - `as` reads and writes the values of the fields as a type that wraps them
/// - `with` is a function that converts the value of a key into a list with the
///   values of the fields
/// - `input` has the keys that are only read; the others are also written
///   unless the value is the default
/// - `requires` has the keys without a default
macro_rules! properties {
    (
        $ty:ident $(requires [$($required:literal),+])? {
            $(
                $(#[doc = $doc:literal])*
                $(#[cfg($cfg:meta)])?
                $key:literal => $fields:tt $(as $wrapper:ident)?,
            )*
            $(input {
                $(
                    $(#[doc = $input_doc:literal])*
                    $(#[cfg($input_cfg:meta)])?
                    $input_key:literal => $input_fields:tt
                        $(as $input_wrapper:ident)?
                        $(with $input_convert:expr)?,
                )*
            })?
        }
    ) => {
        #[cfg(feature = "serde")]
        const _: () = {
            #[allow(unused_imports)]
            use crate::json::*;

            #[allow(unused_variables)]
            impl Properties for $ty {
                const REQUIRED: &'static [&'static str] = &[$($($required),+)?];

                fn read<'de, A>(
                    &mut self,
                    key: &str,
                    object: &mut A,
                    keys: &mut Keys,
                ) -> Result<bool, A::Error>
                where
                    A: serde::de::MapAccess<'de>,
                {
                    match key {
                        $(
                            $(#[cfg($cfg)])?
                            $key => keys.read(
                                object,
                                $key,
                                Self::REQUIRED,
                                $crate::macros::properties!(@fields $ty, &mut self, $fields),
                                $crate::macros::properties!(@convert $fields $(as $wrapper)?),
                            )?,
                        )*
                        $($(
                            $(#[cfg($input_cfg)])?
                            $input_key => keys.read(
                                object,
                                $input_key,
                                Self::REQUIRED,
                                $crate::macros::properties!(@fields $ty, &mut self, $input_fields),
                                $crate::macros::properties!(@convert $input_fields $(as $input_wrapper)? $(with $input_convert)?),
                            )?,
                        )*)?
                        _ => return Ok(false),
                    }

                    #[allow(unreachable_code)]
                    Ok(true)
                }

                fn write<M>(&self, default: &Self, object: &mut M) -> Result<(), M::Error>
                where
                    M: serde::ser::SerializeMap,
                {
                    $(
                        $(#[cfg($cfg)])?
                        if $crate::macros::properties!(@differs self, default, $fields)
                            || Self::REQUIRED.contains(&$key)
                        {
                            object.serialize_entry(
                                $key,
                                $crate::macros::properties!(@value self, $fields $(as $wrapper)?),
                            )?;
                        }
                    )*

                    Ok(())
                }

                #[cfg(feature = "schemars")]
                fn schema(&self, object: &mut ObjectSchema) {
                    $(
                        $(#[cfg($cfg)])?
                        object.property(
                            $key,
                            concat!($($doc),*),
                            Self::REQUIRED,
                            $crate::macros::properties!(@fields $ty, &self, $fields),
                            $crate::macros::properties!(@convert $fields $(as $wrapper)?),
                        );
                    )*
                    $($(
                        $(#[cfg($input_cfg)])?
                        object.property(
                            $input_key,
                            concat!($($input_doc),*),
                            Self::REQUIRED,
                            $crate::macros::properties!(@fields $ty, &self, $input_fields),
                            $crate::macros::properties!(@convert $input_fields $(as $input_wrapper)? $(with $input_convert)?),
                        );
                    )*)?
                }
            }
        };
    };

    // The fields of a key with their names.
    (@fields $ty:ident, &mut $this:ident, [$($($field:ident).+),+]) => {
        [$((concat!(stringify!($ty), ".", stringify!($($field).+)), &mut $this.$($field).+)),+]
    };

    (@fields $ty:ident, &$this:ident, [$($($field:ident).+),+]) => {
        [$((concat!(stringify!($ty), ".", stringify!($($field).+)), &$this.$($field).+)),+]
    };

    // Converts the value of a key into the values of its fields.
    (@convert $fields:tt with $convert:expr) => {
        $convert
    };

    (@convert [$($field:ident).+]) => {
        |value| [value]
    };

    (@convert [$($field:ident).+] as $wrapper:ident) => {
        |$wrapper(value)| [value]
    };

    (@convert $fields:tt) => {
        |Shorthand(values)| values
    };

    (@convert $fields:tt as $wrapper:ident) => {
        |Shorthand(values)| values.map(|$wrapper(value)| value)
    };

    // Whether a field of a key has another value than the default.
    (@differs $this:ident, $default:ident, [$($($field:ident).+),+]) => {
        $($this.$($field).+ != $default.$($field).+)||+
    };

    // The value of a key.
    (@value $this:ident, [$($field:ident).+]) => {
        &$this.$($field).+
    };

    (@value $this:ident, [$($field:ident).+] as $wrapper:ident) => {
        &$wrapper($this.$($field).+.clone())
    };

    (@value $this:ident, [$($($field:ident).+),+]) => {
        &Shorthand([$(&$this.$($field).+),+])
    };

    (@value $this:ident, [$($($field:ident).+),+] as $wrapper:ident) => {
        &Shorthand([$($wrapper($this.$($field).+.clone())),+])
    };
}

pub(crate) use properties;

#[cfg(test)]
#[cfg(feature = "serde")]
mod tests {
    use crate::json::{
        FromJson,
        Keys,
        Properties,
        impl_deserialize,
        read_object,
        write_object,
        write_typed_object,
    };
    use serde::{
        Serialize,
        Serializer,
        de::MapAccess,
    };

    #[derive(Debug, Clone, PartialEq, Default)]
    struct Edges {
        top: f32,
        right: f32,
        bottom: f32,
        left: f32,
    }

    #[derive(Debug, Clone, PartialEq, Default)]
    struct Sample {
        name: String,
        count: u32,
        ratio: f32,
        edges: Edges,
        step: u32,
        /// This field has no key.
        internal: u32,
    }

    properties!(Sample requires ["name"] {
        /// The name.
        "name" => [name],
        /// The count.
        "count" => [count],
        /// The ratio.
        "ratio" => [ratio] as Number,
        /// All
        /// edges (intentional line break).
        "edges" => [edges.top, edges.right, edges.bottom, edges.left] as Number,
        /// Never exists.
        #[cfg(any())]
        "removed" => [missing],
        input {
            /// Another name for the count.
            "amount" => [count],
            /// The left and right edge.
            "edges_x" => [edges.left, edges.right] as Number,
            /// The left edge.
            "edge_left" => [edges.left] as Number,
            /// Half of the count with a step of 2.
            "half" => [count, step] with |half: u32| [2 * half, 2],
            /// Never exists.
            #[cfg(any())]
            "removed_input" => [missing],
        }
    });

    #[derive(Debug, Clone, PartialEq, Default)]
    struct Empty;

    properties!(Empty {});

    /// Implements the traits of a type that uses the macro.
    macro_rules! impl_json {
        ($ty:ident, $name:literal) => {
            impl_deserialize!([] $ty);

            impl FromJson for $ty {
                const EXPECTED: &'static str = concat!("a ", $name);

                fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
                where
                    A: MapAccess<'de>,
                {
                    read_object($name, Self::default(), object, Keys::default())
                }
            }

            impl Serialize for $ty {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: Serializer,
                {
                    write_object(self, &Self::default(), serializer)
                }
            }
        };
    }

    impl_json!(Sample, "sample");
    impl_json!(Empty, "empty");

    fn sample() -> Sample {
        Sample {
            name: "a".to_string(),
            ..Sample::default()
        }
    }

    fn edges(top: f32, right: f32, bottom: f32, left: f32) -> Sample {
        Sample {
            edges: Edges {
                top,
                right,
                bottom,
                left,
            },
            ..sample()
        }
    }

    fn read(json: &str) -> Result<Sample, String> {
        serde_json::from_str(json).map_err(|error| {
            let error = error.to_string();
            error.split(" at line ").next().unwrap().to_string()
        })
    }

    fn write(value: &impl Serialize) -> String {
        serde_json::to_string(value).unwrap()
    }

    #[test]
    fn keys_set_only_their_fields() {
        let count = Sample {
            count: 3,
            ..sample()
        };
        let ratio = Sample {
            ratio: 0.5,
            ..sample()
        };
        let half = Sample {
            count: 6,
            step: 2,
            ..sample()
        };

        for (json, expected) in [
            (r#"{"name":"a"}"#, sample()),
            (r#"{"name":"a","count":3}"#, count.clone()),
            (r#"{"name":"a","amount":3}"#, count),
            (r#"{"name":"a","ratio":0.5}"#, ratio),
            (r#"{"name":"a","half":3}"#, half),
            (r#"{"name":"a","edges":1}"#, edges(1.0, 1.0, 1.0, 1.0)),
            (r#"{"name":"a","edges":[1]}"#, edges(1.0, 1.0, 1.0, 1.0)),
            (r#"{"name":"a","edges":[1,2]}"#, edges(1.0, 2.0, 1.0, 2.0)),
            (r#"{"name":"a","edges":[1,2,3]}"#, edges(1.0, 2.0, 3.0, 2.0)),
            (
                r#"{"name":"a","edges":[1,2,3,4]}"#,
                edges(1.0, 2.0, 3.0, 4.0),
            ),
            (r#"{"name":"a","edges_x":5}"#, edges(0.0, 5.0, 0.0, 5.0)),
            (r#"{"name":"a","edges_x":[5,6]}"#, edges(0.0, 6.0, 0.0, 5.0)),
            (r#"{"name":"a","edge_left":7}"#, edges(0.0, 0.0, 0.0, 7.0)),
        ] {
            assert_eq!(read(json), Ok(expected), "{json}");
        }
    }

    /// Four fields lose against two and two lose against one.
    #[test]
    fn the_key_with_fewer_fields_wins_in_any_order() {
        let entries = [
            r#""edges":[1,2,3,4]"#,
            r#""edges_x":[5,6]"#,
            r#""edge_left":7"#,
        ];

        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let json = format!(
                r#"{{"name":"a",{}}}"#,
                order.map(|idx| entries[idx]).join(",")
            );
            assert_eq!(read(&json), Ok(edges(1.0, 6.0, 3.0, 7.0)), "{json}");
        }

        // fields that are not shared are still set
        for json in [
            r#"{"name":"a","half":3,"count":5}"#,
            r#"{"name":"a","count":5,"half":3}"#,
        ] {
            let expected = Sample {
                count: 5,
                step: 2,
                ..sample()
            };
            assert_eq!(read(json), Ok(expected), "{json}");
        }
    }

    #[test]
    fn null_is_the_same_as_no_key() {
        for key in [
            "count",
            "ratio",
            "edges",
            "amount",
            "edges_x",
            "edge_left",
            "half",
        ] {
            let json = format!(r#"{{"{key}":null,"name":"a"}}"#);
            assert_eq!(read(&json), Ok(sample()), "{json}");
        }

        // a key without a value does not win & contradicts no other key
        assert_eq!(
            read(r#"{"name":"a","edges":1,"edge_left":null}"#),
            Ok(edges(1.0, 1.0, 1.0, 1.0))
        );
        assert!(read(r#"{"name":"a","count":3,"amount":null}"#).is_ok());
    }

    #[test]
    fn errors_name_the_key() {
        for (json, expected) in [
            ("{}", "missing field `name`"),
            (r#"{"count":1}"#, "missing field `name`"),
            (r#"{"name":null}"#, "invalid type: null, expected a string"),
            (r#"{"name":"a","name":"a"}"#, "duplicate field `name`"),
            (
                r#"{"name":"a","count":null,"count":1}"#,
                "duplicate field `count`",
            ),
            (
                r#"{"name":"a","count":1,"amount":1}"#,
                "`count` and `amount` cannot be in the same object",
            ),
            (
                r#"{"name":"a","amount":1,"count":1}"#,
                "`amount` and `count` cannot be in the same object",
            ),
            (
                r#"{"name":"a","Count":1}"#,
                "`sample` has no property `Count`",
            ),
            (
                r#"{"name":"a","internal":1}"#,
                "`sample` has no property `internal`",
            ),
            (
                r#"{"name":"a","step":2}"#,
                "`sample` has no property `step`",
            ),
            (
                r#"{"name":"a","removed":1}"#,
                "`sample` has no property `removed`",
            ),
            (
                r#"{"name":"a","removed_input":1}"#,
                "`sample` has no property `removed_input`",
            ),
            (
                r#"{"name":"a","edges":[]}"#,
                "expected 1 to 4 values, found 0",
            ),
            (
                r#"{"name":"a","edges_x":[1,2,3]}"#,
                "expected 1 to 2 values, found 3",
            ),
            (
                r#"{"name":"a","ratio":"1"}"#,
                r#"expected a number, found "1""#,
            ),
            (
                r#"{"name":"a","count":1.5}"#,
                "expected a whole number from 0 to 4294967295, found 1.5",
            ),
            ("[]", "invalid type: sequence, expected a sample"),
            ("1", "expected a sample, found 1"),
        ] {
            assert_eq!(read(json), Err(expected.to_string()), "{json}");
        }
    }

    #[test]
    fn writes_required_keys_and_changed_fields() {
        let full = Sample {
            count: 3,
            ratio: 0.5,
            step: 2,
            internal: 1,
            ..edges(1.0, 2.0, 3.0, 4.0)
        };

        for (value, expected) in [
            (Sample::default(), r#"{"name":""}"#),
            (sample(), r#"{"name":"a"}"#),
            (
                full,
                r#"{"name":"a","count":3,"ratio":0.5,"edges":[1,2,3,4]}"#,
            ),
            // one changed field writes all fields of the key
            (
                edges(0.0, 0.0, 0.0, 7.0),
                r#"{"name":"a","edges":[0,0,0,7]}"#,
            ),
            (edges(1.0, 1.0, 1.0, 1.0), r#"{"name":"a","edges":1}"#),
            (edges(1.0, 2.0, 1.0, 2.0), r#"{"name":"a","edges":[1,2]}"#),
            (edges(1.0, 2.0, 3.0, 2.0), r#"{"name":"a","edges":[1,2,3]}"#),
            // fields without an output key are not written
            (
                Sample {
                    step: 2,
                    ..sample()
                },
                r#"{"name":"a"}"#,
            ),
        ] {
            assert_eq!(write(&value), expected);
        }
    }

    #[test]
    fn compares_with_the_given_default() {
        struct Changed(Sample, Sample);

        impl Serialize for Changed {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                write_object(&self.0, &self.1, serializer)
            }
        }

        let default = Sample {
            count: 3,
            ..edges(1.0, 1.0, 1.0, 1.0)
        };

        assert_eq!(
            write(&Changed(default.clone(), default.clone())),
            r#"{"name":"a"}"#
        );
        assert_eq!(
            write(&Changed(sample(), default)),
            r#"{"name":"a","count":0,"edges":0}"#
        );
    }

    #[test]
    fn type_is_the_first_key() {
        struct Typed(Sample);

        impl Serialize for Typed {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                write_typed_object("sample", &self.0, serializer)
            }
        }

        assert_eq!(write(&Typed(sample())), r#"{"type":"sample","name":"a"}"#);
    }

    #[test]
    fn empty_tables() {
        assert_eq!(serde_json::from_str::<Empty>("{}").unwrap(), Empty);
        assert_eq!(write(&Empty), "{}");
        assert!(Empty::REQUIRED.is_empty());

        let error = serde_json::from_str::<Empty>(r#"{"a":1}"#).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("`empty` has no property `a` at line 1")
        );
    }

    #[cfg(feature = "schemars")]
    #[test]
    fn schema_has_all_keys() {
        use crate::json::object_schema;
        use schemars::SchemaGenerator;
        use serde_json::json;

        let mut generator = SchemaGenerator::default();
        let schema = object_schema("Sample", &Sample::default(), &mut generator).to_value();
        let keys = schema["properties"].as_object().unwrap();

        let mut names: Vec<_> = keys.keys().map(String::as_str).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "amount",
                "count",
                "edge_left",
                "edges",
                "edges_x",
                "half",
                "name",
                "ratio",
            ]
        );

        assert_eq!(schema["title"], "Sample");
        assert_eq!(schema["required"], json!(["name"]));
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["properties"]["name"]["description"], "The name.");
        assert_eq!(
            schema["properties"]["edges"]["description"],
            "All edges (intentional line break)."
        );
        assert_eq!(
            schema["not"]["anyOf"].as_array().unwrap().len(),
            1,
            "only `count` and `amount` contradict each other"
        );
        assert_eq!(
            schema["not"]["anyOf"][0]["required"],
            json!(["count", "amount"])
        );
    }
}
