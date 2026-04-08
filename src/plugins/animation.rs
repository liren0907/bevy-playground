use bevy::prelude::*;

use crate::components::*;
use crate::resources::AppState;

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                wobble_system,
                trail_system,
                fade_out_system,
                floating_system,
                direction_indicator_system,
            )
                .run_if(in_state(AppState::Playing)),
        );
    }
}

/// Rotate entities with WobbleAnimation using sin wave
fn wobble_system(time: Res<Time>, mut query: Query<(&mut Transform, &WobbleAnimation)>) {
    let elapsed = time.elapsed_secs();
    for (mut transform, wobble) in &mut query {
        let angle = (elapsed * wobble.speed + wobble.offset).sin() * wobble.amplitude;
        transform.rotation = Quat::from_rotation_z(angle);
    }
}

/// Spawn trail particles behind entities with Trail component
fn trail_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(&Transform, &mut Trail)>,
) {
    for (transform, mut trail) in &mut query {
        trail.interval.tick(time.delta());
        if trail.interval.just_finished() {
            commands.spawn((
                TrailParticle,
                FadeOut { rate: 3.0 },
                Lifetime::from_seconds(0.3),
                Sprite::from_color(
                    trail.color.with_alpha(0.5),
                    Vec2::splat(trail.size),
                ),
                Transform::from_translation(transform.translation),
            ));
        }
    }
}

/// Fade out entities with FadeOut component by reducing alpha each frame
fn fade_out_system(
    time: Res<Time>,
    mut query: Query<(&mut Sprite, &FadeOut)>,
) {
    for (mut sprite, fade) in &mut query {
        let current_alpha = sprite.color.alpha();
        let new_alpha = (current_alpha - fade.rate * time.delta_secs()).max(0.0);
        sprite.color = sprite.color.with_alpha(new_alpha);
    }
}

/// Float entities with FloatingAnimation up and down + pulse scale
fn floating_system(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &FloatingAnimation)>,
) {
    let elapsed = time.elapsed_secs();
    for (mut transform, float) in &mut query {
        transform.translation.y =
            float.base_y + (elapsed * float.speed).sin() * float.amplitude;

        // Pulse scale between 0.9 and 1.1
        let scale = 1.0 + (elapsed * float.speed * 1.5).sin() * 0.1;
        transform.scale = Vec3::splat(scale);
    }
}

/// Update direction indicator position to point toward mouse cursor
fn direction_indicator_system(
    window: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform)>,
    player: Query<&Transform, (With<Player>, Without<DirectionIndicator>)>,
    mut indicator: Query<&mut Transform, (With<DirectionIndicator>, Without<Player>)>,
) {
    let Ok(player_transform) = player.get_single() else {
        return;
    };
    let Ok(mut ind_transform) = indicator.get_single_mut() else {
        return;
    };

    let player_pos = player_transform.translation.truncate();

    // Get cursor world position
    let cursor_world = (|| {
        let window = window.get_single().ok()?;
        let cursor_pos = window.cursor_position()?;
        let (camera, camera_transform) = camera.get_single().ok()?;
        camera
            .viewport_to_world_2d(camera_transform, cursor_pos)
            .ok()
    })();

    if let Some(cursor_pos) = cursor_world {
        let dir = (cursor_pos - player_pos).normalize_or_zero();
        let indicator_distance = 24.0;
        let pos = player_pos + dir * indicator_distance;
        ind_transform.translation = pos.extend(1.0);

        // Rotate to face the direction
        let angle = dir.y.atan2(dir.x);
        ind_transform.rotation = Quat::from_rotation_z(angle);
    }
}
