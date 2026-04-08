use bevy::prelude::*;

use crate::components::*;
use crate::resources::AppState;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_player)
            .add_systems(
                Update,
                (
                    player_movement,
                    player_shooting,
                    player_invincibility,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

const PLAYER_SIZE: f32 = 32.0;
const PLAYER_SPEED: f32 = 300.0;
const PLAYER_HEALTH: f32 = 100.0;
const BULLET_SPEED: f32 = 600.0;
const BULLET_SIZE: f32 = 8.0;

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Health::new(PLAYER_HEALTH),
        Velocity(Vec2::ZERO),
        MovementSpeed(PLAYER_SPEED),
        FireRate::from_seconds(0.15),
        Collider {
            radius: PLAYER_SIZE / 2.0,
        },
        // Hero: golden/white color
        Sprite::from_color(Color::srgb(1.0, 0.85, 0.3), Vec2::splat(PLAYER_SIZE)),
        Transform::from_translation(Vec3::ZERO),
    ));

    // Direction indicator — small rectangle pointing toward cursor
    commands.spawn((
        DirectionIndicator,
        Sprite::from_color(Color::srgb(1.0, 1.0, 1.0), Vec2::new(12.0, 4.0)),
        Transform::from_xyz(24.0, 0.0, 1.0),
    ));
}

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Velocity, &MovementSpeed), With<Player>>,
) {
    let Ok((mut velocity, speed)) = query.get_single_mut() else {
        return;
    };

    let mut direction = Vec2::ZERO;

    if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }

    velocity.0 = direction.normalize_or_zero() * speed.0;
}

/// Shoot toward the mouse cursor position
fn player_shooting(
    mut commands: Commands,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Transform, &mut FireRate), With<Player>>,
    window: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform)>,
) {
    let Ok((player_transform, mut fire_rate)) = query.get_single_mut() else {
        return;
    };

    fire_rate.cooldown.tick(time.delta());

    let wants_to_fire = mouse.pressed(MouseButton::Left) || keyboard.pressed(KeyCode::Space);

    if wants_to_fire && fire_rate.cooldown.finished() {
        fire_rate.cooldown.reset();

        let player_pos = player_transform.translation.truncate();

        // Calculate shoot direction toward mouse cursor
        let shoot_dir = get_cursor_world_position(&window, &camera)
            .map(|cursor_pos| (cursor_pos - player_pos).normalize_or_zero())
            .unwrap_or(Vec2::Y); // Default: shoot upward if no cursor

        commands.spawn((
            Projectile,
            FromPlayer,
            Damage(10.0),
            Velocity(shoot_dir * BULLET_SPEED),
            Lifetime::from_seconds(2.0),
            Collider {
                radius: BULLET_SIZE / 2.0,
            },
            Trail {
                interval: Timer::from_seconds(0.03, TimerMode::Repeating),
                color: Color::srgb(1.0, 1.0, 0.2).with_alpha(0.3),
                size: BULLET_SIZE * 0.6,
            },
            Sprite::from_color(Color::srgb(1.0, 1.0, 0.2), Vec2::splat(BULLET_SIZE)),
            Transform::from_translation(player_pos.extend(0.0)),
        ));
    }
}

/// Convert mouse cursor screen position to world coordinates
fn get_cursor_world_position(
    window: &Query<&Window>,
    camera: &Query<(&Camera, &GlobalTransform)>,
) -> Option<Vec2> {
    let window = window.get_single().ok()?;
    let cursor_pos = window.cursor_position()?;
    let (camera, camera_transform) = camera.get_single().ok()?;
    camera.viewport_to_world_2d(camera_transform, cursor_pos).ok()
}

/// Tick invincibility timer and flash the sprite
fn player_invincibility(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Invincible, &mut Sprite), With<Player>>,
) {
    for (entity, mut invincible, mut sprite) in &mut query {
        invincible.timer.tick(time.delta());

        // Flash effect: toggle alpha
        let elapsed = invincible.timer.elapsed_secs();
        let alpha = if (elapsed * 10.0) as u32 % 2 == 0 {
            0.3
        } else {
            1.0
        };
        sprite.color = sprite.color.with_alpha(alpha);

        if invincible.timer.finished() {
            sprite.color = sprite.color.with_alpha(1.0);
            commands.entity(entity).remove::<Invincible>();
        }
    }
}
