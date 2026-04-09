//! Leaf nodes — the simplest BtNode implementations.

use crate::node::BtNode;
use crate::status::Status;

/// A leaf that always returns `Success`. Useful as a stand-in when testing
/// composite nodes.
pub struct AlwaysSuccess;

impl BtNode for AlwaysSuccess {
    fn tick(&mut self) -> Status {
        Status::Success
    }
}

/// A leaf that always returns `Failure`.
pub struct AlwaysFailure;

impl BtNode for AlwaysFailure {
    fn tick(&mut self) -> Status {
        Status::Failure
    }
}

/// A stateful leaf that returns `Running` for the first `n - 1` ticks and
/// `Success` on tick `n`. Subsequent ticks remain `Success` (idempotent).
///
/// Models "an action that takes multiple frames to complete" — the smallest
/// possible test fixture for the `Running` state machinery.
pub struct CountToN {
    remaining: u32,
    total: u32,
}

impl CountToN {
    pub fn new(n: u32) -> Self {
        Self {
            remaining: n,
            total: n,
        }
    }
}

impl BtNode for CountToN {
    fn tick(&mut self) -> Status {
        if self.remaining > 1 {
            self.remaining -= 1;
            Status::Running
        } else if self.remaining == 1 {
            self.remaining = 0;
            Status::Success
        } else {
            // Already finished — stay Success.
            Status::Success
        }
    }

    fn reset(&mut self) {
        self.remaining = self.total;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn always_success_returns_success() {
        let mut node = AlwaysSuccess;
        assert_eq!(node.tick(), Status::Success);
    }

    #[test]
    fn always_failure_returns_failure() {
        let mut node = AlwaysFailure;
        assert_eq!(node.tick(), Status::Failure);
    }

    #[test]
    fn count_to_three_runs_twice_then_succeeds() {
        let mut node = CountToN::new(3);
        assert_eq!(node.tick(), Status::Running);
        assert_eq!(node.tick(), Status::Running);
        assert_eq!(node.tick(), Status::Success);
    }

    #[test]
    fn count_to_n_is_idempotent_after_success() {
        let mut node = CountToN::new(2);
        assert_eq!(node.tick(), Status::Running);
        assert_eq!(node.tick(), Status::Success);
        // Ticking past completion stays Success.
        assert_eq!(node.tick(), Status::Success);
        assert_eq!(node.tick(), Status::Success);
    }

    #[test]
    fn count_to_n_reset_restores_initial_state() {
        let mut node = CountToN::new(3);
        node.tick(); // Running
        node.tick(); // Running
        node.reset();
        assert_eq!(node.tick(), Status::Running);
        assert_eq!(node.tick(), Status::Running);
        assert_eq!(node.tick(), Status::Success);
    }

    #[test]
    fn count_to_one_succeeds_on_first_tick() {
        let mut node = CountToN::new(1);
        assert_eq!(node.tick(), Status::Success);
    }
}
