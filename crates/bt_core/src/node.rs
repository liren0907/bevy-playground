//! The `BtNode` trait — the contract every BT node implements.

use crate::status::Status;

/// A behavior tree node. Tick advances the node by one step and returns
/// its current status. `reset` clears any internal state so the node can
/// be ticked again from scratch (default no-op for stateless nodes).
pub trait BtNode {
    fn tick(&mut self) -> Status;

    fn reset(&mut self) {}
}
