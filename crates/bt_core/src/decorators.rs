//! Decorator nodes — wrap a single child to modify its behavior.

use crate::context::Context;
use crate::node::BtNode;
use crate::status::Status;

/// Inverts the child's terminal status: `Success` ↔ `Failure`.
///
/// **`Running` passes through unchanged** — running is not a terminal status,
/// it means "the child is still working". Inverting it would mean "I claim the
/// child is done with the opposite outcome, even though it isn't done yet",
/// which is a lie that breaks the parent's tree-memory contract.
pub struct Inverter {
    child: Box<dyn BtNode>,
}

impl Inverter {
    pub fn new(child: Box<dyn BtNode>) -> Self {
        Self { child }
    }
}

impl BtNode for Inverter {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        match self.child.tick(ctx) {
            Status::Success => Status::Failure,
            Status::Failure => Status::Success,
            Status::Running => Status::Running,
        }
    }

    fn reset(&mut self) {
        self.child.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{Blackboard, Vec2};
    use crate::leaves::{AlwaysFailure, AlwaysSuccess, CountToN};

    fn ctx() -> Context {
        Context::new(Blackboard::new(Vec2::ZERO, vec![]), 0.1)
    }

    #[test]
    fn inverter_flips_success_to_failure() {
        let mut node = Inverter::new(Box::new(AlwaysSuccess));
        assert_eq!(node.tick(&mut ctx()), Status::Failure);
    }

    #[test]
    fn inverter_flips_failure_to_success() {
        let mut node = Inverter::new(Box::new(AlwaysFailure));
        assert_eq!(node.tick(&mut ctx()), Status::Success);
    }

    #[test]
    fn inverter_passes_running_through() {
        // The child takes 3 ticks: R, R, S. The Inverter must pass Running
        // through (the child is still working) and only flip the final S to F.
        // Expected: Running, Running, Failure.
        let mut node = Inverter::new(Box::new(CountToN::new(3)));
        let mut c = ctx();
        assert_eq!(node.tick(&mut c), Status::Running);
        assert_eq!(node.tick(&mut c), Status::Running);
        assert_eq!(node.tick(&mut c), Status::Failure);
    }

    #[test]
    fn inverter_resets_child() {
        let mut node = Inverter::new(Box::new(CountToN::new(3)));
        let mut c = ctx();
        node.tick(&mut c); // Running (CountToN 3→2)
        node.tick(&mut c); // Running (CountToN 2→1)
        node.reset();
        // Should restart from scratch.
        assert_eq!(node.tick(&mut c), Status::Running);
        assert_eq!(node.tick(&mut c), Status::Running);
        assert_eq!(node.tick(&mut c), Status::Failure);
    }
}
