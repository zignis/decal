/// Maps the JSON keys of a node to the fields of a struct that it is made of.
///
/// # Note
/// The syntax is that of [`properties`] with the keys grouped by
/// [`Capability`].
///
/// [`Capability`]: crate::layout::Capability
/// [`properties`]: crate::macros::properties
macro_rules! node_properties {
    ($ty:ident $(requires $required:tt)? {
        $($capability:ident {
            $(
                $(#[doc = $doc:literal])*
                $(#[cfg($cfg:meta)])?
                $key:literal => $fields:tt $(as $wrapper:ident)?,
            )*
            $(input {
                $(
                    $(#[doc = $input_doc:literal])*
                    $(#[cfg($input_cfg:meta)])?
                    $input_key:literal => $input_fields:tt $(as $input_wrapper:ident)?,
                )*
            })?
        })*
    }) => {
        $crate::macros::properties!($ty $(requires $required)? {
            $($(
                $(#[doc = $doc])*
                $(#[cfg($cfg)])?
                $key => $fields $(as $wrapper)?,
            )*)*
            input {
                $($($(
                    $(#[doc = $input_doc])*
                    $(#[cfg($input_cfg)])?
                    $input_key => $input_fields $(as $input_wrapper)?,
                )*)?)*
            }
        });

        #[cfg(feature = "serde")]
        impl $ty {
            /// Returns the capability with a key or [`None`] if the type does
            /// not have it.
            pub(crate) fn capability(key: &str) -> Option<$crate::layout::Capability> {
                match key {
                    $($(
                        $(#[cfg($cfg)])?
                        $key => Some($crate::layout::Capability::$capability),
                    )*
                    $($(
                        $(#[cfg($input_cfg)])?
                        $input_key => Some($crate::layout::Capability::$capability),
                    )*)?)*
                    _ => None,
                }
            }
        }
    };
}

pub(crate) use node_properties;
