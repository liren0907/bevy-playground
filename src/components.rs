use bevy::prelude::*;

// === Marker Components ===

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Projectile;

/// Marker: projectile fired by the player
#[derive(Component)]
pub struct FromPlayer;

/// Marker: projectile fired by a zombie
#[derive(Component)]
pub struct FromEnemy;

// === Data Components ===

#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }
}

#[derive(Component)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct MovementSpeed(pub f32);

#[derive(Component)]
pub struct FireRate {
    pub cooldown: Timer,
}

impl FireRate {
    pub fn from_seconds(secs: f32) -> Self {
        Self {
            cooldown: Timer::from_seconds(secs, TimerMode::Once),
        }
    }
}

#[derive(Component)]
pub struct Damage(pub f32);

#[derive(Component)]
pub struct ScoreValue(pub u32);

#[derive(Component)]
pub struct Lifetime {
    pub timer: Timer,
}

impl Lifetime {
    pub fn from_seconds(secs: f32) -> Self {
        Self {
            timer: Timer::from_seconds(secs, TimerMode::Once),
        }
    }
}

#[derive(Component)]
pub struct Collider {
    pub radius: f32,
}

#[derive(Component)]
pub struct Invincible {
    pub timer: Timer,
}

impl Invincible {
    pub fn from_seconds(secs: f32) -> Self {
        Self {
            timer: Timer::from_seconds(secs, TimerMode::Once),
        }
    }
}

// === Zombie Types ===

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZombieKind {
    Walker,
    Runner,
    Spitter,
}

#[derive(Component)]
pub struct ZombieType(pub ZombieKind);

// === Power-up Types ===

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerUpKind {
    HealthRestore,
    SpeedBoost,
    RapidFire,
}

#[derive(Component)]
pub struct PowerUp(pub PowerUpKind);

// === Animation Components ===

#[derive(Component)]
pub struct WobbleAnimation {
    pub speed: f32,
    pub amplitude: f32,
    pub offset: f32,
}

#[derive(Component)]
pub struct Trail {
    pub interval: Timer,
    pub color: Color,
    pub size: f32,
}

#[derive(Component)]
pub struct TrailParticle;

#[derive(Component)]
pub struct FadeOut {
    pub rate: f32,
}

#[derive(Component)]
pub struct FloatingAnimation {
    pub speed: f32,
    pub amplitude: f32,
    pub base_y: f32,
}

#[derive(Component)]
pub struct DirectionIndicator;

#[derive(Component)]
pub struct Background;
