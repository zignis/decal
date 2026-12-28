/// The CORS mode used when loading external images.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, strum::Display)]
#[strum(serialize_all = "kebab-case")]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum CrossOrigin {
    /// Requests the resource without credentials.
    Anonymous,
    /// Requests the resource with credentials included.
    UseCredentials,
}
