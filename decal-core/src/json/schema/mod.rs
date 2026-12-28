#[cfg(feature = "schemars")]
mod object;

#[cfg(feature = "schemars")]
pub(crate) use object::*;

/// Implements [`JsonSchema`] for a type from its schema.
///
/// [`JsonSchema`]: schemars::JsonSchema
macro_rules! impl_schema {
    (inline [$($generic:tt)*] $ty:ty, |$generator:pat_param| $schema:expr) => {
        impl_schema!(@impl true, stringify!($ty), [$($generic)*] $ty, $generator, $schema);
    };

    ($name:literal [$($generic:tt)*] $ty:ty, |$generator:pat_param| $schema:expr) => {
        impl_schema!(@impl false, $name, [$($generic)*] $ty, $generator, $schema);
    };

    (@impl $is_inline:literal, $name:expr, [$($generic:tt)*] $ty:ty, $generator:pat_param, $schema:expr) => {
        #[cfg(feature = "schemars")]
        const _: () = {
            #[allow(unused_imports)]
            use schemars::{
                JsonSchema,
                Schema,
                SchemaGenerator,
                json_schema,
            };
            #[allow(unused_imports)]
            use $crate::json::schema::*;

            impl<$($generic)*> JsonSchema for $ty {
                fn inline_schema() -> bool {
                    $is_inline
                }

                fn schema_name() -> std::borrow::Cow<'static, str> {
                    $name.into()
                }

                fn schema_id() -> std::borrow::Cow<'static, str> {
                    std::any::type_name::<Self>().into()
                }

                fn json_schema($generator: &mut SchemaGenerator) -> Schema {
                    $schema
                }
            }
        };
    };
}

pub(crate) use impl_schema;
