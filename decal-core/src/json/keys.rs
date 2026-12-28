use super::{
    Strict,
    TYPE,
    duplicate,
};
use serde::{
    Deserialize,
    de::{
        Error,
        MapAccess,
    },
};
use smallvec::SmallVec;
use std::{
    borrow::Cow,
    fmt::Display,
};

/// The number of keys that are kept without an allocation.
const INLINE_KEYS: usize = 16;

/// A key of an object.
#[derive(Deserialize)]
#[serde(transparent)]
pub(crate) struct Key<'a>(#[serde(borrow)] pub(crate) Cow<'a, str>);

/// A field that is set by a key.
pub(crate) struct SetField {
    pub(crate) name: &'static str,
    pub(crate) key: &'static str,
    /// The number of fields that the key sets.
    pub(crate) reach: usize,
}

impl SetField {
    /// Returns `true` if the two keys cannot be in the same object.
    pub(crate) fn conflicts_with(&self, other: &Self) -> bool {
        self.name == other.name && self.reach == other.reach
    }
}

/// The keys of an object that were read so far.
#[derive(Default)]
pub(crate) struct Keys {
    names: SmallVec<[&'static str; INLINE_KEYS]>,
    fields: SmallVec<[SetField; INLINE_KEYS]>,
}

impl Keys {
    /// Returns the keys in the order in which they were read.
    pub(crate) fn names(&self) -> &[&'static str] {
        &self.names
    }

    /// Adds a key. Returns an error if the object already has it.
    pub(crate) fn add<E>(&mut self, key: &'static str) -> Result<(), E>
    where
        E: Error,
    {
        if self.names.contains(&key) {
            return Err(E::duplicate_field(key));
        }

        self.names.push(key);
        Ok(())
    }

    /// Reads the value of a key into its fields.
    ///
    /// `null` is the same as no key and an error if the key is required. The
    /// key that sets fewer fields wins if two keys set the same field.
    pub(crate) fn read<'de, A, J, T, const N: usize>(
        &mut self,
        object: &mut A,
        key: &'static str,
        required: &[&str],
        fields: [(&'static str, &mut T); N],
        convert: impl FnOnce(J) -> [T; N],
    ) -> Result<(), A::Error>
    where
        A: MapAccess<'de>,
        J: Deserialize<'de>,
    {
        self.add(key)?;

        let value = if required.contains(&key) {
            Some(object.next_value()?)
        } else {
            object.next_value()?
        };

        let Some(Strict(value)) = value else {
            return Ok(());
        };

        for ((name, field), value) in fields.into_iter().zip(convert(value)) {
            let new = SetField {
                name,
                key,
                reach: N,
            };

            if self.set(new)? {
                *field = value;
            }
        }

        Ok(())
    }

    /// Returns `true` if a field gets its value from the new key.
    fn set<E>(&mut self, new: SetField) -> Result<bool, E>
    where
        E: Error,
    {
        let mut is_set = true;

        for field in &self.fields {
            if field.conflicts_with(&new) {
                return Err(conflict(field.key, new.key));
            }

            if field.name == new.name && field.reach < new.reach {
                is_set = false;
            }
        }

        self.fields.push(new);
        Ok(is_set)
    }

    /// Returns an error if a required key is missing.
    pub(crate) fn check_required<E>(&self, required: &[&'static str]) -> Result<(), E>
    where
        E: Error,
    {
        for key in required {
            if !self.names.contains(key) {
                return Err(E::missing_field(key));
            }
        }

        Ok(())
    }

    /// Returns the error for a key that an object does not have.
    pub(crate) fn unknown<N, E>(&self, object: N, key: &str) -> E
    where
        N: Display,
        E: Error,
    {
        // type is read before the properties
        if key == TYPE && self.names.contains(&TYPE) {
            E::duplicate_field(TYPE)
        } else {
            E::custom(format_args!("`{object}` has no property `{key}`"))
        }
    }
}

/// Returns the error for two keys that cannot be in the same object.
pub(crate) fn conflict<E>(key: &str, other: &str) -> E
where
    E: Error,
{
    if key == other {
        duplicate(key)
    } else {
        E::custom(format_args!(
            "`{key}` and `{other}` cannot be in the same object"
        ))
    }
}
