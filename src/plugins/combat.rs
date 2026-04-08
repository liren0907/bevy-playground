use bevy::prelude::*;
use rand::Rng;

use crate::components::*;
use crate::events::*;
use crate::resources::{AppState, GameScore, WaveState};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                check_collisions,
                handle_projectile_enemy_collision,
                handle_projectile_player_collision,
                handle_player_enemy_collision,
                handle_power_up_collision,
                despawn_dead_enemies,
                despawn_dead_player,
                tick_lifetimes,
                spawn_explosion_effect,
                apply_score_events,
                spawn_power_ups_on_kill,
            )
                .run_if(in_state(AppState::Playing)),
        );
    }
}


/// Broad phase: check all pairs with Collider for overlaps
fn check_collisions(
    query: Query<(Entity, &Transform, &Collider)>,
    mut ev_collision: EventWriter<CollisionEvent>,
) {
    let mut combinations = query.iter_combinations();
    while let Some([(e_a, t_a, c_a), (e_b, t_b, c_b)]) = combinations.fetch_next() {
        let distance = t_a.translation.truncate().distance(t_b.translation.truncate());
        if distance < c_a.radius + c_b.radius {
            ev_collision.send(CollisionEvent {
                entity_a: e_a,
                entity_b: e_b,
            });
        }
    }
}

/// Player bullets hitting enemies
fn handle_projectile_enemy_collision(
    mut commands: Commands,
    mut ev_collision: EventReader<CollisionEvent>,
    mut ev_destroyed: EventWriter<ZombieKilledEvent>,
    projectiles: Query<(Entity, &Damage), (With<Projectile>, With<FromPlayer>)>,
    mut enemies: Query<(Entity, &mut Health, &ScoreValue, &Transform), With<Enemy>>,
) {
    for event in ev_collision.read() {
        // Check both orderings (a, b) and (b, a)
        for (proj_entity, enemy_entity) in [
            (event.entity_a, event.entity_b),
            (event.entity_b, event.entity_a),
        ] {
            let Ok((proj_e, damage)) = projectiles.get(proj_entity) else {
                continue;
            };
            let Ok((enemy_e, mut health, score_val, transform)) =
                enemies.get_mut(enemy_entity)
            else {
                continue;
            };

            health.current -= damage.0;
            commands.entity(proj_e).despawn();

            if health.current <= 0.0 {
                let pos = transform.translation.truncate();
                commands.entity(enemy_e).despawn();
                ev_destroyed.send(ZombieKilledEvent {
                    position: pos,
                    score_value: score_val.0,
                });
            }
        }
    }
}

/// Enemy bullets hitting player
fn handle_projectile_player_collision(
    mut commands: Commands,
    mut ev_collision: EventReader<CollisionEvent>,
    mut ev_hit: EventWriter<PlayerHitEvent>,
    projectiles: Query<(Entity, &Damage), (With<Projectile>, With<FromEnemy>)>,
    player: Query<Entity, (With<Player>, Without<Invincible>)>,
) {
    for event in ev_collision.read() {
        for (proj_entity, player_entity) in [
            (event.entity_a, event.entity_b),
            (event.entity_b, event.entity_a),
        ] {
            let Ok((proj_e, damage)) = projectiles.get(proj_entity) else {
                continue;
            };
            if player.get(player_entity).is_err() {
                continue;
            }

            commands.entity(proj_e).despawn();
            ev_hit.send(PlayerHitEvent { damage: damage.0 });
        }
    }
}

/// Enemy touching player (contact damage)
fn handle_player_enemy_collision(
    mut commands: Commands,
    mut ev_collision: EventReader<CollisionEvent>,
    mut ev_hit: EventWriter<PlayerHitEvent>,
    mut ev_destroyed: EventWriter<ZombieKilledEvent>,
    player: Query<Entity, (With<Player>, Without<Invincible>)>,
    enemies: Query<(Entity, &Damage, &ScoreValue, &Transform), With<Enemy>>,
) {
    for event in ev_collision.read() {
        for (player_entity, enemy_entity) in [
            (event.entity_a, event.entity_b),
            (event.entity_b, event.entity_a),
        ] {
            if player.get(player_entity).is_err() {
                continue;
            }
            let Ok((enemy_e, damage, score_val, transform)) =
                enemies.get(enemy_entity)
            else {
                continue;
            };

            ev_hit.send(PlayerHitEvent { damage: damage.0 });
            let pos = transform.translation.truncate();
            commands.entity(enemy_e).despawn();
            ev_destroyed.send(ZombieKilledEvent {
                position: pos,
                score_value: score_val.0,
            });
        }
    }
}

/// Handle player picking up power-ups
fn handle_power_up_collision(
    mut commands: Commands,
    mut ev_collision: EventReader<CollisionEvent>,
    mut ev_power: EventWriter<PowerUpCollectedEvent>,
    player: Query<Entity, With<Player>>,
    power_ups: Query<(Entity, &PowerUp)>,
) {
    for event in ev_collision.read() {
        for (player_entity, power_entity) in [
            (event.entity_a, event.entity_b),
            (event.entity_b, event.entity_a),
        ] {
            if player.get(player_entity).is_err() {
                continue;
            }
            let Ok((pu_e, power_up)) = power_ups.get(power_entity) else {
                continue;
            };

            ev_power.send(PowerUpCollectedEvent { kind: power_up.0 });
            commands.entity(pu_e).despawn();
        }
    }
}

/// Apply PlayerHitEvent: reduce health, add invincibility
fn despawn_dead_player(
    mut commands: Commands,
    mut ev_hit: EventReader<PlayerHitEvent>,
    mut player: Query<(Entity, &mut Health), With<Player>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Ok((entity, mut health)) = player.get_single_mut() else {
        return;
    };

    for event in ev_hit.read() {
        health.current -= event.damage;
        // Grant invincibility frames
        commands.entity(entity).insert(Invincible::from_seconds(1.0));

        if health.current <= 0.0 {
            health.current = 0.0;
            next_state.set(AppState::GameOver);
            return;
        }
    }
}

/// Despawn enemies whose health dropped to 0 — uses Changed<Health> filter
fn despawn_dead_enemies(
    mut commands: Commands,
    mut ev_destroyed: EventWriter<ZombieKilledEvent>,
    query: Query<(Entity, &Health, &ScoreValue, &Transform), (With<Enemy>, Changed<Health>)>,
) {
    for (entity, health, score_val, transform) in &query {
        if health.current <= 0.0 {
            let pos = transform.translation.truncate();
            commands.entity(entity).despawn();
            ev_destroyed.send(ZombieKilledEvent {
                position: pos,
                score_value: score_val.0,
            });
        }
    }
}

/// Tick lifetime timers and despawn expired entities
fn tick_lifetimes(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Lifetime)>,
) {
    for (entity, mut lifetime) in &mut query {
        lifetime.timer.tick(time.delta());
        if lifetime.timer.finished() {
            commands.entity(entity).despawn();
        }
    }
}

/// Convert ZombieKilledEvent into ScoreEvent + SpawnExplosionEvent
fn apply_score_events(
    mut ev_destroyed: EventReader<ZombieKilledEvent>,
    mut ev_score: EventWriter<ScoreEvent>,
    mut ev_explosion: EventWriter<SpawnExplosionEvent>,
    mut wave: ResMut<WaveState>,
    mut score: ResMut<GameScore>,
) {
    for event in ev_destroyed.read() {
        score.kills += 1;
        ev_score.send(ScoreEvent {
            points: event.score_value,
        });
        ev_explosion.send(SpawnExplosionEvent {
            position: event.position,
            scale: 1.0,
        });
        wave.enemies_remaining = wave.enemies_remaining.saturating_sub(1);
    }
}

/// Spawn particle explosion: 6-8 small fragments flying outward
fn spawn_explosion_effect(
    mut commands: Commands,
    mut ev_explosion: EventReader<SpawnExplosionEvent>,
) {
    let mut rng = rand::thread_rng();
    let colors = [
        Color::srgb(1.0, 0.3, 0.1), // red
        Color::srgb(1.0, 0.6, 0.1), // orange
        Color::srgb(1.0, 0.9, 0.2), // yellow
    ];

    for event in ev_explosion.read() {
        let particle_count = rng.r#gen_range(6..=8);
        for i in 0..particle_count {
            let angle = (i as f32 / particle_count as f32) * std::f32::consts::TAU
                + rng.r#gen::<f32>() * 0.5;
            let speed = rng.r#gen_range(80.0..200.0) * event.scale;
            let dir = Vec2::new(angle.cos(), angle.sin());
            let color = colors[rng.r#gen_range(0..colors.len())];
            let size = rng.r#gen_range(3.0..8.0) * event.scale;

            commands.spawn((
                Velocity(dir * speed),
                Lifetime::from_seconds(0.4),
                FadeOut { rate: 2.5 },
                Sprite::from_color(color, Vec2::splat(size)),
                Transform::from_translation(event.position.extend(1.0)),
            ));
        }
    }
}

/// Chance to spawn a power-up when an enemy is destroyed
fn spawn_power_ups_on_kill(
    mut commands: Commands,
    mut ev_destroyed: EventReader<ZombieKilledEvent>,
) {
    let mut rng = rand::thread_rng();

    for event in ev_destroyed.read() {
        // 20% chance to drop a power-up
        if rng.r#gen_bool(0.2) {
            let kind = match rng.r#gen_range(0..3) {
                0 => PowerUpKind::HealthRestore,
                1 => PowerUpKind::SpeedBoost,
                _ => PowerUpKind::RapidFire,
            };

            let color = match kind {
                PowerUpKind::HealthRestore => Color::srgb(0.2, 1.0, 0.2),
                PowerUpKind::SpeedBoost => Color::srgb(0.2, 0.8, 1.0),
                PowerUpKind::RapidFire => Color::srgb(1.0, 1.0, 0.2),
            };

            commands.spawn((
                PowerUp(kind),
                Collider { radius: 10.0 },
                Lifetime::from_seconds(8.0),
                FloatingAnimation {
                    speed: 3.0,
                    amplitude: 5.0,
                    base_y: event.position.y,
                },
                Sprite::from_color(color, Vec2::splat(20.0)),
                Transform::from_translation(event.position.extend(0.0)),
            ));
        }
    }
}
