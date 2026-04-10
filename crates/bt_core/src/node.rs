//! The `BtNode` trait — the contract every BT node implements.

use crate::context::Context;
use crate::status::Status;

/// A behavior tree node. `tick` advances the node by one step and returns
/// its current status. `ctx` carries world state (Blackboard) and per-tick
/// metadata (dt) that nodes may read or mutate.
///
/// `reset` clears any internal state so the node can be ticked again from
/// scratch (default no-op for stateless nodes).
///
/// The `Send + Sync` supertrait is required so that BT trees can be stored
/// as Bevy Components (which must be Send + Sync). All concrete node types
/// in this crate already satisfy this.
pub trait BtNode: Send + Sync {
    fn tick(&mut self, ctx: &mut Context) -> Status;

    fn reset(&mut self) {}
}
