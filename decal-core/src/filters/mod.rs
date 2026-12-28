//! Filters and filter primitives applied to nodes.

mod context;
mod filter;
mod presets;
mod primitives;
mod region;
//

pub use context::*;
pub use filter::*;
#[cfg(feature = "serde")]
pub(crate) use presets::Preset;
pub use region::*;

// export primitive properties in prelude
pub use primitives::{
    ChannelSelector,
    CompositeOperator,
    MorphologyOperator,
    TransferFunction,
    TurbulenceType,
};

/// Collection of filter primitive nodes
pub mod filter_primitives {
    pub use super::primitives::*;
}
