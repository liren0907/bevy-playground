mod components;
mod events;
mod plugins;
mod resources;
#[cfg(test)]
mod tests;

use bevy::prelude::*;
use events::*;
use plugins::{animation::AnimationPlugin, combat::CombatPlugin, game::GamePlugin, player::PlayerPlugin, ui::UIPlugin, zombie::ZombiePlugin, zombie_bt::ZombieBtPlugin};
use resources::*;

fn main() {
    App::new()
        // Bevy built-in plugins
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Zombie Survivor — Bevy ECS Showcase".to_string(),
                resolution: (800.0, 600.0).into(),
                ..default()
            }),
            ..default()
        }))
        // Game state
        .init_state::<AppState>()
        // Resources
        .init_resource::<GameScore>()
        .init_resource::<WaveState>()
        .init_resource::<EnemySpawnTimer>()
        // Events
        .add_event::<CollisionEvent>()
        .add_event::<ScoreEvent>()
        .add_event::<PlayerHitEvent>()
        .add_event::<ZombieKilledEvent>()
        .add_event::<SpawnExplosionEvent>()
        .add_event::<WaveCompleteEvent>()
        .add_event::<PowerUpCollectedEvent>()
        // Game plugins (modular ECS organization)
        .add_plugins((
            GamePlugin,
            PlayerPlugin,
            ZombiePlugin,
            ZombieBtPlugin,
            CombatPlugin,
            UIPlugin,
            AnimationPlugin,
        ))
        .run();
}
