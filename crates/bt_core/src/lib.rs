//! `bt_core` — minimal Behavior Tree primitives in pure Rust.
//!
//! Zero external dependencies by design. See `docs-bt/` for the learning plan.

pub mod leaves;
pub mod node;
pub mod status;

pub use leaves::{AlwaysFailure, AlwaysSuccess, CountToN};
pub use node::BtNode;
pub use status::Status;
