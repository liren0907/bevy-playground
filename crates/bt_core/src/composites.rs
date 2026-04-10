//! Composite nodes — nodes that own children and orchestrate their execution.

use crate::context::Context;
use crate::node::BtNode;
use crate::status::Status;

/// A `Sequence` ticks its children left-to-right. It returns:
/// - `Running` as soon as a child returns `Running` (cursor stays put so the
///   next tick resumes from the same child)
/// - `Failure` as soon as a child returns `Failure`
/// - `Success` only when *every* child has returned `Success`
///
/// On either `Success` or `Failure`, the cursor and all children are reset so
/// the next tick starts a fresh run from the beginning.
pub struct Sequence {
    children: Vec<Box<dyn BtNode>>,
    current: usize,
}

impl Sequence {
    pub fn new(children: Vec<Box<dyn BtNode>>) -> Self {
        Self {
            children,
            current: 0,
        }
    }
}

impl BtNode for Sequence {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        while self.current < self.children.len() {
            match self.children[self.current].tick(ctx) {
                Status::Running => return Status::Running,
                Status::Failure => {
                    self.reset();
                    return Status::Failure;
                }
                Status::Success => {
                    self.current += 1;
                }
            }
        }
        // All children succeeded — reset for the next run.
        self.reset();
        Status::Success
    }

    fn reset(&mut self) {
        self.current = 0;
        for child in &mut self.children {
            child.reset();
        }
    }
}

/// A `Selector` ticks its children left-to-right looking for the first one
/// that doesn't fail. It returns:
/// - `Running` as soon as a child returns `Running` (cursor stays put)
/// - `Success` as soon as a child returns `Success`
/// - `Failure` only when *every* child has returned `Failure`
///
/// The cursor and child state are reset on completion (Success or Failure).
pub struct Selector {
    children: Vec<Box<dyn BtNode>>,
    current: usize,
}

impl Selector {
    pub fn new(children: Vec<Box<dyn BtNode>>) -> Self {
        Self {
            children,
            current: 0,
        }
    }
}

impl BtNode for Selector {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        while self.current < self.children.len() {
            match self.children[self.current].tick(ctx) {
                Status::Running => return Status::Running,
                Status::Success => {
                    self.reset();
                    return Status::Success;
                }
                Status::Failure => {
                    self.current += 1;
                }
            }
        }
        // All children failed — reset for the next run.
        self.reset();
        Status::Failure
    }

    fn reset(&mut self) {
        self.current = 0;
        for child in &mut self.children {
            child.reset();
        }
    }
}

/// A reactive (priority) selector. Unlike [`Selector`] which remembers its
/// cursor, `ReactiveSelector` **re-evaluates from child 0 every tick**.
///
/// If a higher-priority child starts Running or succeeds, the previously
/// Running lower-priority child is automatically reset. This allows the tree
/// to respond to condition changes (e.g. "enemy appeared") even while a
/// lower-priority action (e.g. patrol) is in progress.
pub struct ReactiveSelector {
    children: Vec<Box<dyn BtNode>>,
    last_running: Option<usize>,
}

impl ReactiveSelector {
    pub fn new(children: Vec<Box<dyn BtNode>>) -> Self {
        Self {
            children,
            last_running: None,
        }
    }
}

impl BtNode for ReactiveSelector {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        let mut new_running = None;
        let mut result = Status::Failure;

        for (i, child) in self.children.iter_mut().enumerate() {
            match child.tick(ctx) {
                Status::Running => {
                    new_running = Some(i);
                    result = Status::Running;
                    break;
                }
                Status::Success => {
                    result = Status::Success;
                    break;
                }
                Status::Failure => continue,
            }
        }

        // If the running child changed, reset the old one.
        if let Some(prev) = self.last_running {
            if Some(prev) != new_running {
                self.children[prev].reset();
            }
        }
        self.last_running = new_running;

        result
    }

    fn reset(&mut self) {
        self.last_running = None;
        for child in &mut self.children {
            child.reset();
        }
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
    fn empty_sequence_returns_success() {
        // Vacuous truth: zero children all "succeed".
        let mut seq = Sequence::new(vec![]);
        assert_eq!(seq.tick(&mut ctx()), Status::Success);
    }

    #[test]
    fn all_success_children_return_success() {
        let mut seq = Sequence::new(vec![Box::new(AlwaysSuccess), Box::new(AlwaysSuccess)]);
        assert_eq!(seq.tick(&mut ctx()), Status::Success);
    }

    #[test]
    fn first_failure_short_circuits() {
        let mut seq = Sequence::new(vec![Box::new(AlwaysFailure), Box::new(AlwaysSuccess)]);
        assert_eq!(seq.tick(&mut ctx()), Status::Failure);
    }

    #[test]
    fn success_then_failure_returns_failure() {
        let mut seq = Sequence::new(vec![Box::new(AlwaysSuccess), Box::new(AlwaysFailure)]);
        assert_eq!(seq.tick(&mut ctx()), Status::Failure);
    }

    #[test]
    fn running_child_pauses_sequence() {
        // CountToN(3): Running, Running, Success — three ticks total.
        // On the third tick, the Sequence advances past CountToN and ticks
        // AlwaysSuccess in the *same* tick (standard BT semantics).
        // Expected: Running, Running, Success.
        let mut seq = Sequence::new(vec![Box::new(CountToN::new(3)), Box::new(AlwaysSuccess)]);
        let mut c = ctx();
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Success);
    }

    #[test]
    fn two_running_children_chain_correctly() {
        // CountToN(3): R, R, S    (3 ticks)
        // CountToN(2): R, S       (2 ticks)
        // tick 1: child 0 → R
        // tick 2: child 0 → R
        // tick 3: child 0 → S, advance, child 1 → R
        // tick 4: child 1 → S, sequence done
        let mut seq = Sequence::new(vec![Box::new(CountToN::new(3)), Box::new(CountToN::new(2))]);
        let mut c = ctx();
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Success);
    }

    #[test]
    fn sequence_resets_after_success() {
        // After completing, the next tick must restart from child 0 with
        // fresh internal state.
        let mut seq = Sequence::new(vec![Box::new(CountToN::new(2)), Box::new(AlwaysSuccess)]);
        let mut c = ctx();
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Success);
        // Second run: CountToN must have been reset and need 2 ticks again.
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Success);
    }

    #[test]
    fn sequence_resets_after_failure() {
        // After failure, cursor returns to 0 and children are reset.
        let mut seq = Sequence::new(vec![Box::new(CountToN::new(2)), Box::new(AlwaysFailure)]);
        let mut c = ctx();
        assert_eq!(seq.tick(&mut c), Status::Running); // CountToN: R
        assert_eq!(seq.tick(&mut c), Status::Failure); // CountToN: S → AlwaysFailure: F
        // Next run: starts over, CountToN should need 2 ticks again.
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Failure);
    }

    #[test]
    fn explicit_reset_returns_to_start() {
        let mut seq = Sequence::new(vec![Box::new(CountToN::new(3)), Box::new(AlwaysSuccess)]);
        let mut c = ctx();
        seq.tick(&mut c); // Running (CountToN: 3 → 2)
        seq.tick(&mut c); // Running (CountToN: 2 → 1)
        seq.reset();
        // Should restart from scratch — same shape as a fresh sequence.
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Running);
        assert_eq!(seq.tick(&mut c), Status::Success);
    }

    #[test]
    fn sequence_remembers_cursor_across_ticks() {
        // The whole point of "tree memory": after a Running child, we must
        // come back to *the same child*, not restart from child 0.
        // If memory were broken, CountToN would be ticked from scratch on
        // every parent tick and never finish.
        let mut seq = Sequence::new(vec![Box::new(CountToN::new(5))]);
        let mut c = ctx();
        for _ in 0..4 {
            assert_eq!(seq.tick(&mut c), Status::Running);
        }
        assert_eq!(seq.tick(&mut c), Status::Success);
    }

    // ----- Selector tests ---------------------------------------------------

    #[test]
    fn empty_selector_returns_failure() {
        // Vacuous OR: zero children means nothing succeeded.
        let mut sel = Selector::new(vec![]);
        assert_eq!(sel.tick(&mut ctx()), Status::Failure);
    }

    #[test]
    fn first_success_short_circuits() {
        let mut sel = Selector::new(vec![Box::new(AlwaysSuccess), Box::new(AlwaysFailure)]);
        assert_eq!(sel.tick(&mut ctx()), Status::Success);
    }

    #[test]
    fn failure_then_success_returns_success() {
        let mut sel = Selector::new(vec![Box::new(AlwaysFailure), Box::new(AlwaysSuccess)]);
        assert_eq!(sel.tick(&mut ctx()), Status::Success);
    }

    #[test]
    fn all_failure_children_return_failure() {
        let mut sel = Selector::new(vec![Box::new(AlwaysFailure), Box::new(AlwaysFailure)]);
        assert_eq!(sel.tick(&mut ctx()), Status::Failure);
    }

    #[test]
    fn running_child_pauses_selector() {
        // CountToN(3) returns Running, Running, Success.
        // After it succeeds, the Selector short-circuits and AlwaysFailure
        // never runs.
        // Expected: Running, Running, Success.
        let mut sel = Selector::new(vec![Box::new(CountToN::new(3)), Box::new(AlwaysFailure)]);
        let mut c = ctx();
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Success);
    }

    #[test]
    fn selector_remembers_cursor_across_failure_then_running() {
        // The dual of Sequence's memory test. AlwaysFailure fails immediately
        // on tick 1, advancing the cursor to CountToN(3). On subsequent ticks
        // we must NOT re-run AlwaysFailure — we must continue from CountToN.
        // Expected: Running, Running, Success (3 parent ticks).
        let mut sel = Selector::new(vec![Box::new(AlwaysFailure), Box::new(CountToN::new(3))]);
        let mut c = ctx();
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Success);
    }

    #[test]
    fn selector_resets_after_success() {
        // After completing, the next tick must restart from child 0 with
        // fresh internal state.
        let mut sel = Selector::new(vec![Box::new(AlwaysFailure), Box::new(CountToN::new(2))]);
        let mut c = ctx();
        assert_eq!(sel.tick(&mut c), Status::Running); // F → CountToN: R
        assert_eq!(sel.tick(&mut c), Status::Success); // CountToN: S
        // Second run: cursor and CountToN must both be reset.
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Success);
    }

    #[test]
    fn selector_resets_after_failure() {
        let mut sel = Selector::new(vec![Box::new(AlwaysFailure), Box::new(AlwaysFailure)]);
        let mut c = ctx();
        assert_eq!(sel.tick(&mut c), Status::Failure);
        // Should still fail on next run, with cursor restarted from 0.
        assert_eq!(sel.tick(&mut c), Status::Failure);
    }

    #[test]
    fn selector_explicit_reset_returns_to_start() {
        let mut sel = Selector::new(vec![Box::new(AlwaysFailure), Box::new(CountToN::new(3))]);
        let mut c = ctx();
        sel.tick(&mut c); // Running (F → CountToN: 3→2)
        sel.tick(&mut c); // Running (CountToN: 2→1)
        sel.reset();
        // From scratch: AlwaysFailure fails again, then CountToN takes 3 ticks.
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Success);
    }

    // ----- ReactiveSelector tests -------------------------------------------

    #[test]
    fn reactive_empty_returns_failure() {
        let mut sel = ReactiveSelector::new(vec![]);
        assert_eq!(sel.tick(&mut ctx()), Status::Failure);
    }

    #[test]
    fn reactive_first_success_short_circuits() {
        let mut sel =
            ReactiveSelector::new(vec![Box::new(AlwaysSuccess), Box::new(AlwaysFailure)]);
        assert_eq!(sel.tick(&mut ctx()), Status::Success);
    }

    #[test]
    fn reactive_all_failure_returns_failure() {
        let mut sel =
            ReactiveSelector::new(vec![Box::new(AlwaysFailure), Box::new(AlwaysFailure)]);
        assert_eq!(sel.tick(&mut ctx()), Status::Failure);
    }

    #[test]
    fn reactive_keeps_running_child_when_higher_fails() {
        // child 0 always fails, child 1 is CountToN(3) → R, R, S.
        // Each tick, child 0 is re-checked (fails), then child 1 continues.
        // Unlike with-memory Selector, child 0 IS re-checked every tick.
        let mut sel = ReactiveSelector::new(vec![
            Box::new(AlwaysFailure),
            Box::new(CountToN::new(3)),
        ]);
        let mut c = ctx();
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Success);
    }

    #[test]
    fn reactive_preempts_lower_priority() {
        // This is the key difference from with-memory Selector.
        // child 0 = CountToN(1) — first tick Running, second tick Success.
        // Wait, CountToN(1) first tick is Success actually. Let me use a
        // different approach.
        //
        // child 0 = AlwaysFailure → will change to AlwaysSuccess mid-run
        // But we can't mutate a child mid-run with Box<dyn BtNode>...
        //
        // Instead: demonstrate with a Sequence. child 0 is a Sequence that
        // checks a condition (via CountToN completing). child 1 is CountToN(5).
        //
        // Simpler: use two CountToN nodes. child 0 = CountToN(3), child 1 = CountToN(10).
        // tick 1: child 0 → R. last_running = 0.
        // tick 2: child 0 → R. last_running = 0.
        // tick 3: child 0 → S. Result = Success. last_running = None. child 1 never ran.
        //
        // That tests basic priority but not preemption. For preemption:
        // child 0 = CountToN(3), child 1 = CountToN(5).
        // But CountToN(3) returns Running on ticks 1-2, Success on tick 3.
        // child 1 is never reached because child 0 has higher priority and
        // is Running.
        //
        // To really test preemption, we need child 0 to FAIL first
        // (letting child 1 run) then SUCCEED later (preempting child 1).
        // We need a leaf that changes behavior. CountToN does this: it
        // fails... no, CountToN returns Running then Success. It never fails.
        //
        // Let's just test the preemption reset logic directly:
        // child 0 = CountToN(2) (R, S), child 1 = CountToN(5) (R, R, R, R, S).
        // tick 1: child 0 R → last_running=0
        // tick 2: child 0 S → result=Success, last_running=None
        //
        // child 1 was never Running so nothing to preempt. Not useful.
        //
        // The real preemption test needs a node that goes F → F → S.
        // AlwaysFailure then later becomes success — but our leaves are static.
        //
        // Actually the simplest approach: test with a hand-crafted leaf
        // that switches behavior based on tick count. But that's adding
        // test infrastructure.
        //
        // Let's use Inverter(CountToN(3)) = R, R, F.
        // And the other child is CountToN(10).
        //
        // child 0 = Inverter(CountToN(3)) → R, R, F
        // child 1 = CountToN(10) → R*9, S
        //
        // tick 1: child 0 = R. last_running=0. Result=Running.
        // tick 2: child 0 = R. last_running=0. Result=Running.
        // tick 3: child 0 = F (CountToN(3) succeeded → Inverter flips to F).
        //         child 1 = R. last_running=1 (was 0 → changed → reset child 0).
        //         Result=Running.
        // tick 4: child 0 = ? (was reset in tick 3 → CountToN back to 3).
        //         child 0 = R (CountToN(3) fresh: R). last_running=0 (was 1 →
        //         changed → reset child 1). Result=Running.
        //
        // This demonstrates bidirectional preemption! child 0 preempts child 1,
        // then child 1 preempts child 0 when child 0 eventually fails.
        // Actually wait — tick 4: child 0 was reset at the END of tick 3 (after
        // the loop). So tick 4 re-evaluates from scratch. child 0 is now fresh
        // CountToN(3): R. That's Running, so we stop. But last_running was 1
        // (set in tick 3). Now new_running=0. prev=1 != new 0 → reset child 1.
        //
        // Perfect. This shows the preemption: child 1 ran for one tick, then
        // child 0 recovered priority and child 1 was reset.

        use crate::decorators::Inverter;

        let mut sel = ReactiveSelector::new(vec![
            Box::new(Inverter::new(Box::new(CountToN::new(3)))), // R, R, F
            Box::new(CountToN::new(10)),                          // R * 9, S
        ]);
        let mut c = ctx();

        // ticks 1-2: child 0 (Inverter) Running, child 1 not reached.
        assert_eq!(sel.tick(&mut c), Status::Running);
        assert_eq!(sel.tick(&mut c), Status::Running);

        // tick 3: child 0 → F (CountToN(3) S → Inverter F). Falls to child 1 → R.
        assert_eq!(sel.tick(&mut c), Status::Running);

        // tick 4: child 0 was reset after tick 3 (preemption). Fresh CountToN(3)
        // → R. Child 1 gets reset (preempted back).
        assert_eq!(sel.tick(&mut c), Status::Running);

        // tick 5: child 0 still R (CountToN: 2→1).
        assert_eq!(sel.tick(&mut c), Status::Running);

        // tick 6: child 0 → F again. Child 1 was reset → starts over → R.
        assert_eq!(sel.tick(&mut c), Status::Running);
    }

    #[test]
    fn reactive_resets_interrupted_child() {
        // Verify that when a higher-priority child preempts, the lower one
        // actually gets reset (not just abandoned).
        // child 0 = Inverter(CountToN(2)) → R, F
        // child 1 = CountToN(3) → R, R, S
        //
        // tick 1: child 0 R. last=0.
        // tick 2: child 0 F. child 1 R (first tick). last=1.
        // tick 3: child 0 (reset → fresh Inverter(CountToN(2))): R. last=0.
        //         child 1 was at index 1, now preempted → reset.
        // tick 4: child 0: F (second tick of fresh run). child 1: R (first tick
        //         AGAIN because it was reset). last=1.
        //
        // If child 1 were NOT reset, tick 4 would see child 1 at its 2nd tick
        // (R) and tick 5 at its 3rd tick (S). But with reset, tick 5 sees
        // child 1 at 2nd tick (R), not S.

        use crate::decorators::Inverter;

        let mut sel = ReactiveSelector::new(vec![
            Box::new(Inverter::new(Box::new(CountToN::new(2)))), // R, F
            Box::new(CountToN::new(3)),                           // R, R, S
        ]);
        let mut c = ctx();

        assert_eq!(sel.tick(&mut c), Status::Running); // tick 1: child 0 R
        assert_eq!(sel.tick(&mut c), Status::Running); // tick 2: child 0 F → child 1 R (1st)
        assert_eq!(sel.tick(&mut c), Status::Running); // tick 3: child 0 (reset) R → child 1 preempted
        assert_eq!(sel.tick(&mut c), Status::Running); // tick 4: child 0 F → child 1 R (1st AGAIN, was reset)
        assert_eq!(sel.tick(&mut c), Status::Running); // tick 5: child 0 (reset) R
        assert_eq!(sel.tick(&mut c), Status::Running); // tick 6: child 0 F → child 1 R (1st AGAIN)
        // Pattern repeats: child 1 can never reach its 3rd tick because
        // child 0 keeps preempting. This demonstrates the reset is real.
    }
}
