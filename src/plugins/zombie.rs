use bevy::prelude::*;
use rand::Rng;

use crate::components::*;
use crate::events::WaveCompleteEvent;
use crate::resources::{AppState, EnemySpawnTimer, WaveState};

pub struct ZombiePlugin;

impl Plugin for ZombiePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                spawn_zombies,
                zombie_chase_ai,
                zombie_spitter_fire,
                check_wave_complete,
                increase_difficulty,
            )
                .run_if(in_state(AppState::Playing)),
        );
    }
}

const ZOMBIE_SIZE: f32 = 28.0;
const WALKER_SPEED: f32 = 100.0;
const RUNNER_SPEED: f32 = 200.0;
const SPITTER_SPEED: f32 = 60.0;
const SPIT_SPEED: f32 = 350.0;
const SPIT_SIZE: f32 = 6.0;

fn spawn_zombies(
    mut commands: Commands,
    time: Res<Time>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
    mut wave: ResMut<WaveState>,
    window: Query<&Window>,
) {
    spawn_timer.0.tick(time.delta());
    if !spawn_timer.0.just_finished() {
        return;
    }

    let Ok(window) = window.get_single() else {
        return;
    };

    let mut rng = rand::thread_rng();
    let half_w = window.width() / 2.0;
    let half_h = window.height() / 2.0;

    // Spawn position: random point on screen edge
    let (x, y) = match rng.r#gen_range(0..4) {
        0 => (rng.r#gen_range(-half_w..half_w), half_h + ZOMBIE_SIZE),
        1 => (rng.r#gen_range(-half_w..half_w), -half_h - ZOMBIE_SIZE),
        2 => (-half_w - ZOMBIE_SIZE, rng.r#gen_range(-half_h..half_h)),
        _ => (half_w + ZOMBIE_SIZE, rng.r#gen_range(-half_h..half_h)),
    };

    // Pick zombie type based on wave progression
    let roll: f32 = rng.r#gen();
    let (kind, speed, color, health, score, size) = if wave.number > 2 && roll < 0.2 {
        // Spitter: appears from wave 3, slow, ranged attack
        (
            ZombieKind::Spitter,
            SPITTER_SPEED,
            Color::srgb(0.5, 0.2, 0.6), // purple-green
            30.0,
            200,
            ZOMBIE_SIZE,
        )
    } else if wave.number > 1 && roll < 0.5 {
        // Runner: appears from wave 2, fast but fragile
        (
            ZombieKind::Runner,
            RUNNER_SPEED,
            Color::srgb(0.4, 0.9, 0.3), // bright green
            10.0,
            150,
            ZOMBIE_SIZE * 0.8,
        )
    } else {
        // Walker: the basic zombie, always present
        (
            ZombieKind::Walker,
            WALKER_SPEED,
            Color::srgb(0.2, 0.6, 0.2), // dark green
            20.0,
            100,
            ZOMBIE_SIZE,
        )
    };

    let mut zombie = commands.spawn((
        Enemy,
        ZombieType(kind),
        Health::new(health),
        Velocity(Vec2::ZERO),
        MovementSpeed(speed),
        Damage(15.0),
        ScoreValue(score),
        Collider {
            radius: size / 2.0,
        },
        FireRate::from_seconds(1.5),
        Sprite::from_color(color, Vec2::splat(size)),
        Transform::from_xyz(x, y, 0.0),
    ));

    // Attach visual animations based on zombie type
    match kind {
        ZombieKind::Walker | ZombieKind::Spitter => {
            zombie.insert(WobbleAnimation {
                speed: 5.0,
                amplitude: 0.15,
                offset: rng.r#gen::<f32>() * std::f32::consts::TAU,
            });
        }
        ZombieKind::Runner => {
            zombie.insert(Trail {
                interval: Timer::from_seconds(0.05, TimerMode::Repeating),
                color: Color::srgb(0.4, 0.9, 0.3).with_alpha(0.4),
                size: size * 0.6,
            });
        }
    }

    wave.enemies_remaining += 1;
}

/// Walker and Runner zombies chase the player
fn zombie_chase_ai(
    mut zombies: Query<
        (&Transform, &mut Velocity, &MovementSpeed, &ZombieType),
        With<Enemy>,
    >,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(player_transform) = player.get_single() else {
        return;
    };
    let player_pos = player_transform.translation.truncate();

    for (transform, mut velocity, speed, zombie_type) in &mut zombies {
        if zombie_type.0 == ZombieKind::Spitter {
            // Spitters don't chase, they keep distance
            let dir = (player_pos - transform.translation.truncate()).normalize_or_zero();
            let distance = player_pos.distance(transform.translation.truncate());
            if distance > 250.0 {
                velocity.0 = dir * speed.0;
            } else {
                velocity.0 = Vec2::ZERO;
            }
            continue;
        }
        let dir = (player_pos - transform.translation.truncate()).normalize_or_zero();
        velocity.0 = dir * speed.0;
    }
}

/// Spitter zombies fire projectiles toward the player
fn zombie_spitter_fire(
    mut commands: Commands,
    time: Res<Time>,
    mut zombies: Query<
        (&Transform, &ZombieType, &mut FireRate),
        With<Enemy>,
    >,
    player: Query<&Transform, With<Player>>,
) {
    let Ok(player_transform) = player.get_single() else {
        return;
    };
    let player_pos = player_transform.translation.truncate();

    for (transform, zombie_type, mut fire_rate) in &mut zombies {
        if zombie_type.0 != ZombieKind::Spitter {
            continue;
        }

        fire_rate.cooldown.tick(time.delta());
        if !fire_rate.cooldown.finished() {
            continue;
        }
        fire_rate.cooldown.reset();

        let dir =
            (player_pos - transform.translation.truncate()).normalize_or_zero();

        commands.spawn((
            Projectile,
            FromEnemy,
            Damage(10.0),
            Velocity(dir * SPIT_SPEED),
            Lifetime::from_seconds(3.0),
            Collider {
                radius: SPIT_SIZE / 2.0,
            },
            Sprite::from_color(
                Color::srgb(0.3, 0.8, 0.1), // green spit
                Vec2::splat(SPIT_SIZE),
            ),
            Transform::from_translation(transform.translation),
        ));
    }
}

fn check_wave_complete(
    wave: Res<WaveState>,
    enemies: Query<(), With<Enemy>>,
    mut ev_wave: EventWriter<WaveCompleteEvent>,
) {
    if wave.enemies_remaining > 0 && enemies.iter().count() == 0 {
        ev_wave.send(WaveCompleteEvent {
            wave_number: wave.number,
        });
    }
}

fn increase_difficulty(
    mut ev_wave: EventReader<WaveCompleteEvent>,
    mut wave: ResMut<WaveState>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
) {
    for event in ev_wave.read() {
        wave.number = event.wave_number + 1;
        wave.enemies_remaining = 0;

        // Speed up spawn rate each wave (minimum 0.5s)
        let current = spawn_timer.0.duration().as_secs_f32();
        let new_duration = (current * 0.85).max(0.5);
        spawn_timer
            .0
            .set_duration(std::time::Duration::from_secs_f32(new_duration));
    }
}
