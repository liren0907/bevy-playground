//! `bt_core` — minimal Behavior Tree primitives in pure Rust.
//!
//! Zero external dependencies by design. See `docs-bt/` for the learning plan.

pub mod actions;
pub mod composites;
pub mod context;
pub mod decorators;
pub mod leaves;
pub mod node;
pub mod status;

pub use actions::{Attack, ChaseEnemy, ChaseTarget, EnemyVisible, FireIntent, InFiringRange, Patrol, StopMoving};
pub use composites::{ReactiveSelector, Selector, Sequence};
pub use context::{Blackboard, Context, Vec2};
pub use decorators::Inverter;
pub use leaves::{AlwaysFailure, AlwaysSuccess, CountToN};
pub use node::BtNode;
pub use status::Status;
