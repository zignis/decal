//! # Decal Syntax
//!
//! Syntax tree and parser for the DSL accepted by the `decal!`
//! and `text!` macros from [`decal`](https://docs.rs/decal).

#![forbid(unsafe_code)]
#![warn(clippy::expect_used, clippy::unwrap_used)]

pub use child::{
    Children,
    NodeChild,
};
pub use ctrl_expr::{
    CtrlExpr,
    CtrlExprBreak,
    CtrlExprForLoop,
    CtrlExprIf,
    CtrlExprLoop,
    CtrlExprMatch,
    CtrlExprWhile,
    ElseBranch,
    MatchArm,
};
pub use method_call::MethodCall;
pub use node::{
    Node,
    NodeBody,
};
pub use tree::SceneTree;

mod child;
mod constants;
mod ctrl_expr;
mod method_call;
mod node;
pub mod text;
mod tree;
