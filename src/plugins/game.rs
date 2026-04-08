use bevy::prelude::*;
use rand::Rng;

use crate::components::{Background, Velocity};
use crate::resources::AppState;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera)
            .add_systems(OnEnter(AppState::Playing), spawn_background)
            .add_systems(OnExit(AppState::Playing), cleanup_background)
            .add_systems(
                Update,
                (apply_velocity, confine_to_window).run_if(in_state(AppState::Playing)),
            );
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Spawn random small dots as ground debris
fn spawn_background(mut commands: Commands, window: Query<&Window>) {
    let Ok(window) = window.get_single() else {
        return;
    };

    let mut rng = rand::thread_rng();
    let half_w = window.width() / 2.0;
    let half_h = window.height() / 2.0;

    for _ in 0..60 {
        let x = rng.r#gen_range(-half_w..half_w);
        let y = rng.r#gen_range(-half_h..half_h);
        let size = rng.r#gen_range(1.5..4.0);
        let brightness = rng.r#gen_range(0.08..0.15);

        commands.spawn((
            Background,
            Sprite::from_color(
                Color::srgb(brightness, brightness + 0.02, brightness),
                Vec2::splat(size),
            ),
            Transform::from_xyz(x, y, -1.0), // behind everything
        ));
    }
}

fn cleanup_background(mut commands: Commands, query: Query<Entity, With<Background>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

/// Generic system: moves all entities that have Velocity
fn apply_velocity(mut query: Query<(&mut Transform, &Velocity)>, time: Res<Time>) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

/// Keep entities with Player marker inside the window
fn confine_to_window(
    mut query: Query<&mut Transform, With<crate::components::Player>>,
    window: Query<&Window>,
) {
    let Ok(window) = window.get_single() else {
        return;
    };
    let half_w = window.width() / 2.0;
    let half_h = window.height() / 2.0;

    for mut transform in &mut query {
        transform.translation.x = transform.translation.x.clamp(-half_w, half_w);
        transform.translation.y = transform.translation.y.clamp(-half_h, half_h);
    }
}
