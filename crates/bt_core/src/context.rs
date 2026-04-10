//! Context, Blackboard, and Vec2 — the "world state" passed to every node tick.

use std::ops::{Add, Mul, Sub};

/// A minimal 2D vector. Defined here (not imported from Bevy) so that
/// `bt_core` stays zero-dependency.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    pub fn normalize(self) -> Self {
        let len = self.length();
        if len == 0.0 {
            Self::ZERO
        } else {
            Self {
                x: self.x / len,
                y: self.y / len,
            }
        }
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

/// Shared state used by Action and Condition leaves to read and write
/// information about the world.
///
/// This is a **concrete struct** rather than a generic key-value store.
/// Trade-off: maximally type-safe and zero ceremony at the call site, but
/// switching to a different scenario means editing this struct.
#[derive(Debug, Clone)]
pub struct Blackboard {
    // --- shared ---
    pub self_pos: Vec2,
    pub enemy_pos: Option<Vec2>,
    // --- patrol ---
    pub waypoints: Vec<Vec2>,
    pub waypoint_idx: usize,
    // --- zombie ---
    pub desired_velocity: Vec2,
    pub fire_cooldown_ready: bool,
    pub wants_to_fire: bool,
}

impl Blackboard {
    pub fn new(self_pos: Vec2, waypoints: Vec<Vec2>) -> Self {
        Self {
            self_pos,
            enemy_pos: None,
            waypoints,
            waypoint_idx: 0,
            desired_velocity: Vec2::ZERO,
            fire_cooldown_ready: false,
            wants_to_fire: false,
        }
    }
}

/// Wraps the blackboard plus per-tick metadata that doesn't belong on the
/// tree itself (e.g. the time delta since the previous tick).
pub struct Context {
    pub blackboard: Blackboard,
    /// Time delta since the last tick, in seconds.
    pub dt: f32,
}

impl Context {
    pub fn new(blackboard: Blackboard, dt: f32) -> Self {
        Self { blackboard, dt }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec2_length() {
        let v = Vec2::new(3.0, 4.0);
        assert!((v.length() - 5.0).abs() < f32::EPSILON);
    }

    #[test]
    fn vec2_normalize() {
        let v = Vec2::new(3.0, 4.0).normalize();
        assert!((v.x - 0.6).abs() < 1e-6);
        assert!((v.y - 0.8).abs() < 1e-6);
    }

    #[test]
    fn vec2_zero_normalize() {
        let v = Vec2::ZERO.normalize();
        assert_eq!(v, Vec2::ZERO);
    }

    #[test]
    fn vec2_arithmetic() {
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(3.0, 4.0);
        assert_eq!(a + b, Vec2::new(4.0, 6.0));
        assert_eq!(b - a, Vec2::new(2.0, 2.0));
        assert_eq!(a * 3.0, Vec2::new(3.0, 6.0));
    }

    #[test]
    fn vec2_distance() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(3.0, 4.0);
        assert!((a.distance(b) - 5.0).abs() < f32::EPSILON);
    }

    #[test]
    fn blackboard_starts_without_enemy() {
        let bb = Blackboard::new(Vec2::ZERO, vec![]);
        assert!(bb.enemy_pos.is_none());
        assert_eq!(bb.self_pos, Vec2::ZERO);
        assert_eq!(bb.waypoint_idx, 0);
    }

    #[test]
    fn blackboard_waypoints_round_trip() {
        let wps = vec![Vec2::new(1.0, 2.0), Vec2::new(5.0, 6.0)];
        let bb = Blackboard::new(Vec2::new(3.0, 4.0), wps.clone());
        assert_eq!(bb.waypoints, wps);
        assert_eq!(bb.self_pos, Vec2::new(3.0, 4.0));
    }
}
