use bevy::prelude::*;

use crate::components::PowerUpKind;

#[derive(Event)]
pub struct CollisionEvent {
    pub entity_a: Entity,
    pub entity_b: Entity,
}

#[derive(Event)]
pub struct ScoreEvent {
    pub points: u32,
}

#[derive(Event)]
pub struct PlayerHitEvent {
    pub damage: f32,
}

#[derive(Event)]
pub struct ZombieKilledEvent {
    pub position: Vec2,
    pub score_value: u32,
}

#[derive(Event)]
pub struct SpawnExplosionEvent {
    pub position: Vec2,
    pub scale: f32,
}

#[derive(Event)]
pub struct WaveCompleteEvent {
    pub wave_number: u32,
}

#[derive(Event)]
pub struct PowerUpCollectedEvent {
    pub kind: PowerUpKind,
}
