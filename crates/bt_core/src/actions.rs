//! Action and Condition leaves that read and write the Blackboard.
//!
//! Unlike the test fixtures in `leaves.rs` (`AlwaysSuccess`, `CountToN`, …),
//! these nodes have **side effects on the world**: they move the agent,
//! check the world state, advance waypoints, etc.

use crate::context::{Context, Vec2};
use crate::node::BtNode;
use crate::status::Status;

/// Condition: succeeds if the blackboard has an enemy position set.
pub struct EnemyVisible;

impl BtNode for EnemyVisible {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        if ctx.blackboard.enemy_pos.is_some() {
            Status::Success
        } else {
            Status::Failure
        }
    }
}

/// Action: moves `self_pos` toward `enemy_pos` at `speed` units per second.
/// Returns:
/// - `Failure` if there's no enemy on the blackboard
/// - `Success` if already within `arrive_distance` of the enemy
/// - `Running` while moving
pub struct ChaseEnemy {
    pub speed: f32,
    pub arrive_distance: f32,
}

impl BtNode for ChaseEnemy {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        let Some(target) = ctx.blackboard.enemy_pos else {
            return Status::Failure;
        };
        let diff = target - ctx.blackboard.self_pos;
        let dist = diff.length();
        if dist <= self.arrive_distance {
            return Status::Success;
        }
        let direction = diff.normalize();
        let step = self.speed * ctx.dt;
        let move_amount = if dist < step { diff } else { direction * step };
        ctx.blackboard.self_pos = ctx.blackboard.self_pos + move_amount;
        Status::Running
    }
}

/// Action: instantaneous "attack" — clears the enemy from the blackboard
/// so the agent returns to its default behavior (e.g. patrol).
pub struct Attack;

impl BtNode for Attack {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        ctx.blackboard.enemy_pos = None;
        Status::Success
    }
}

/// Action: cycles through the blackboard's waypoints, moving `self_pos`
/// toward the current one. When the agent arrives, `waypoint_idx` advances
/// (wrapping). Returns:
/// - `Failure` if the waypoint list is empty
/// - `Running` otherwise — patrol never "completes"
pub struct Patrol {
    pub speed: f32,
    pub arrive_distance: f32,
}

impl BtNode for Patrol {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        if ctx.blackboard.waypoints.is_empty() {
            return Status::Failure;
        }
        let len = ctx.blackboard.waypoints.len();
        let idx = ctx.blackboard.waypoint_idx % len;
        let target = ctx.blackboard.waypoints[idx];
        let diff = target - ctx.blackboard.self_pos;
        let dist = diff.length();
        if dist <= self.arrive_distance {
            ctx.blackboard.waypoint_idx = (idx + 1) % len;
            return Status::Running;
        }
        let direction = diff.normalize();
        let step = self.speed * ctx.dt;
        let move_amount = if dist < step { diff } else { direction * step };
        ctx.blackboard.self_pos = ctx.blackboard.self_pos + move_amount;
        Status::Running
    }
}

// ---------------------------------------------------------------------------
// Zombie-specific nodes (velocity-based, for ECS integration)
// ---------------------------------------------------------------------------

/// Action: sets `desired_velocity` toward `enemy_pos` at `speed`.
/// Unlike `ChaseEnemy` (which moves `self_pos` directly), this node only
/// declares movement intent — the ECS `apply_velocity` system does the
/// actual moving. Returns `Running` while chasing, `Failure` if no enemy.
pub struct ChaseTarget {
    pub speed: f32,
}

impl BtNode for ChaseTarget {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        let Some(target) = ctx.blackboard.enemy_pos else {
            ctx.blackboard.desired_velocity = Vec2::ZERO;
            return Status::Failure;
        };
        let diff = target - ctx.blackboard.self_pos;
        let dist = diff.length();
        if dist < 1.0 {
            ctx.blackboard.desired_velocity = Vec2::ZERO;
            return Status::Success;
        }
        ctx.blackboard.desired_velocity = diff.normalize() * self.speed;
        Status::Running
    }
}

/// Action: sets `desired_velocity` to zero. Always succeeds.
pub struct StopMoving;

impl BtNode for StopMoving {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        ctx.blackboard.desired_velocity = Vec2::ZERO;
        Status::Success
    }
}

/// Condition: succeeds if distance to `enemy_pos` is within `range`.
pub struct InFiringRange {
    pub range: f32,
}

impl BtNode for InFiringRange {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        let Some(target) = ctx.blackboard.enemy_pos else {
            return Status::Failure;
        };
        if ctx.blackboard.self_pos.distance(target) <= self.range {
            Status::Success
        } else {
            Status::Failure
        }
    }
}

/// Action: if `fire_cooldown_ready` is true, sets `wants_to_fire` and
/// returns Success. Otherwise returns Failure. The actual projectile
/// spawning is handled by the ECS sync system.
pub struct FireIntent;

impl BtNode for FireIntent {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        if ctx.blackboard.fire_cooldown_ready {
            ctx.blackboard.wants_to_fire = true;
            Status::Success
        } else {
            Status::Failure
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{Blackboard, Vec2};

    fn ctx_with(
        self_pos: Vec2,
        enemy_pos: Option<Vec2>,
        waypoints: Vec<Vec2>,
        dt: f32,
    ) -> Context {
        let mut bb = Blackboard::new(self_pos, waypoints);
        bb.enemy_pos = enemy_pos;
        Context::new(bb, dt)
    }

    #[test]
    fn enemy_visible_succeeds_when_enemy_set() {
        let mut node = EnemyVisible;
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(5.0, 0.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Success);
    }

    #[test]
    fn enemy_visible_fails_when_no_enemy() {
        let mut node = EnemyVisible;
        let mut c = ctx_with(Vec2::ZERO, None, vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Failure);
    }

    #[test]
    fn chase_enemy_fails_when_no_enemy() {
        let mut node = ChaseEnemy {
            speed: 1.0,
            arrive_distance: 0.1,
        };
        let mut c = ctx_with(Vec2::ZERO, None, vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Failure);
    }

    #[test]
    fn chase_enemy_moves_toward_target_2d() {
        // self=(0,0), enemy=(3,4), speed=5, dt=1 → step=5=distance, should arrive
        let mut node = ChaseEnemy {
            speed: 5.0,
            arrive_distance: 0.1,
        };
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(3.0, 4.0)), vec![], 1.0);
        // distance is exactly 5, step is 5, so move_amount = diff (clamped)
        assert_eq!(node.tick(&mut c), Status::Running);
        // Should have moved exactly to (3,4)
        assert!((c.blackboard.self_pos.x - 3.0).abs() < 1e-5);
        assert!((c.blackboard.self_pos.y - 4.0).abs() < 1e-5);
    }

    #[test]
    fn chase_enemy_partial_move() {
        // self=(0,0), enemy=(10,0), speed=3, dt=1 → step=3, move (3,0)
        let mut node = ChaseEnemy {
            speed: 3.0,
            arrive_distance: 0.5,
        };
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(10.0, 0.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Running);
        assert!((c.blackboard.self_pos.x - 3.0).abs() < 1e-5);
        assert!((c.blackboard.self_pos.y).abs() < 1e-5);
    }

    #[test]
    fn chase_enemy_arrives_within_threshold() {
        let mut node = ChaseEnemy {
            speed: 3.0,
            arrive_distance: 1.0,
        };
        let mut c = ctx_with(Vec2::new(9.5, 0.0), Some(Vec2::new(10.0, 0.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Success);
        // self_pos unchanged on arrival
        assert_eq!(c.blackboard.self_pos, Vec2::new(9.5, 0.0));
    }

    #[test]
    fn chase_enemy_does_not_overshoot() {
        // distance=2, speed=10 → step=10 > dist, so clamp to diff
        let mut node = ChaseEnemy {
            speed: 10.0,
            arrive_distance: 0.1,
        };
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(2.0, 0.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Running);
        assert!((c.blackboard.self_pos.x - 2.0).abs() < 1e-5);
    }

    #[test]
    fn attack_clears_enemy_and_returns_success() {
        let mut node = Attack;
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(5.0, 5.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Success);
        assert!(c.blackboard.enemy_pos.is_none());
    }

    #[test]
    fn patrol_fails_with_empty_waypoints() {
        let mut node = Patrol {
            speed: 1.0,
            arrive_distance: 0.1,
        };
        let mut c = ctx_with(Vec2::ZERO, None, vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Failure);
    }

    #[test]
    fn patrol_advances_through_waypoints() {
        let wps = vec![Vec2::ZERO, Vec2::new(5.0, 0.0), Vec2::new(5.0, 5.0)];
        let mut node = Patrol {
            speed: 5.0,
            arrive_distance: 0.5,
        };
        let mut c = ctx_with(Vec2::ZERO, None, wps, 1.0);

        // Tick 1: at waypoint 0, advance to idx 1.
        assert_eq!(node.tick(&mut c), Status::Running);
        assert_eq!(c.blackboard.waypoint_idx, 1);

        // Tick 2: move toward (5,0), step=5 = distance, arrive.
        assert_eq!(node.tick(&mut c), Status::Running);
        assert!((c.blackboard.self_pos.x - 5.0).abs() < 1e-5);

        // Tick 3: at waypoint 1, advance to idx 2.
        assert_eq!(node.tick(&mut c), Status::Running);
        assert_eq!(c.blackboard.waypoint_idx, 2);

        // Tick 4: move toward (5,5), step=5 = distance, arrive.
        assert_eq!(node.tick(&mut c), Status::Running);
        assert!((c.blackboard.self_pos.y - 5.0).abs() < 1e-5);

        // Tick 5: at waypoint 2, wrap to idx 0.
        assert_eq!(node.tick(&mut c), Status::Running);
        assert_eq!(c.blackboard.waypoint_idx, 0);
    }

    // ----- Zombie-specific nodes -------------------------------------------

    #[test]
    fn chase_target_sets_velocity_toward_enemy() {
        let mut node = ChaseTarget { speed: 100.0 };
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(3.0, 4.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Running);
        // direction = (3,4).normalize() = (0.6, 0.8), velocity = dir * 100
        assert!((c.blackboard.desired_velocity.x - 60.0).abs() < 1e-3);
        assert!((c.blackboard.desired_velocity.y - 80.0).abs() < 1e-3);
    }

    #[test]
    fn chase_target_fails_without_enemy() {
        let mut node = ChaseTarget { speed: 100.0 };
        let mut c = ctx_with(Vec2::ZERO, None, vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Failure);
        assert_eq!(c.blackboard.desired_velocity, Vec2::ZERO);
    }

    #[test]
    fn stop_moving_zeroes_velocity() {
        let mut node = StopMoving;
        let mut c = ctx_with(Vec2::ZERO, None, vec![], 1.0);
        c.blackboard.desired_velocity = Vec2::new(50.0, 50.0);
        assert_eq!(node.tick(&mut c), Status::Success);
        assert_eq!(c.blackboard.desired_velocity, Vec2::ZERO);
    }

    #[test]
    fn in_firing_range_succeeds_when_close() {
        let mut node = InFiringRange { range: 250.0 };
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(200.0, 0.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Success);
    }

    #[test]
    fn in_firing_range_fails_when_far() {
        let mut node = InFiringRange { range: 250.0 };
        let mut c = ctx_with(Vec2::ZERO, Some(Vec2::new(300.0, 0.0)), vec![], 1.0);
        assert_eq!(node.tick(&mut c), Status::Failure);
    }

    #[test]
    fn fire_intent_succeeds_when_cooldown_ready() {
        let mut node = FireIntent;
        let mut c = ctx_with(Vec2::ZERO, None, vec![], 1.0);
        c.blackboard.fire_cooldown_ready = true;
        assert_eq!(node.tick(&mut c), Status::Success);
        assert!(c.blackboard.wants_to_fire);
    }

    #[test]
    fn fire_intent_fails_when_cooldown_not_ready() {
        let mut node = FireIntent;
        let mut c = ctx_with(Vec2::ZERO, None, vec![], 1.0);
        c.blackboard.fire_cooldown_ready = false;
        assert_eq!(node.tick(&mut c), Status::Failure);
        assert!(!c.blackboard.wants_to_fire);
    }
}
