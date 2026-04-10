//! bt_bevy_demo — A minimal Bevy app driven by bt_core behavior trees.
//!
//! A green square patrols a triangular route. Click anywhere to make it
//! chase the click position (turns red). On arrival it "attacks" (clears
//! the target) and resumes patrolling (turns green).

use bevy::prelude::*;

use bt_core::actions::{Attack, ChaseEnemy, EnemyVisible, Patrol};
use bt_core::composites::{ReactiveSelector, Sequence};
use bt_core::context::{Blackboard, Context};
use bt_core::node::BtNode;

// ---------------------------------------------------------------------------
// bt_core::Vec2 ↔ bevy::Vec2 conversion (two unrelated types)
// ---------------------------------------------------------------------------

fn to_bevy(v: bt_core::context::Vec2) -> Vec2 {
    Vec2::new(v.x, v.y)
}

fn to_bt(v: Vec2) -> bt_core::context::Vec2 {
    bt_core::context::Vec2::new(v.x, v.y)
}

// ---------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------

#[derive(Component)]
struct BehaviorTreeComp {
    tree: Box<dyn BtNode>,
    ctx: Context,
}

#[derive(Component)]
struct Agent;

#[derive(Component)]
struct WaypointMarker;

#[derive(Component)]
struct TargetMarker;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const AGENT_SIZE: f32 = 30.0;
const WAYPOINT_SIZE: f32 = 8.0;
const TARGET_SIZE: f32 = 12.0;
const PATROL_SPEED: f32 = 100.0;
const CHASE_SPEED: f32 = 200.0;
const ARRIVE_DIST: f32 = 5.0;

const COLOR_PATROL: Color = Color::srgb(0.2, 0.8, 0.2);
const COLOR_CHASE: Color = Color::srgb(0.9, 0.2, 0.2);
const COLOR_WAYPOINT: Color = Color::srgba(0.5, 0.5, 0.5, 0.4);
const COLOR_TARGET: Color = Color::srgb(1.0, 0.3, 0.3);

// ---------------------------------------------------------------------------
// Waypoints
// ---------------------------------------------------------------------------

fn waypoints() -> Vec<bt_core::context::Vec2> {
    vec![
        bt_core::context::Vec2::new(-200.0, -120.0),
        bt_core::context::Vec2::new(200.0, -120.0),
        bt_core::context::Vec2::new(0.0, 160.0),
    ]
}

// ---------------------------------------------------------------------------
// Systems
// ---------------------------------------------------------------------------

fn setup_scene(mut commands: Commands) {
    commands.spawn(Camera2d);

    let wps = waypoints();

    // Spawn waypoint markers (decorative).
    for wp in &wps {
        commands.spawn((
            WaypointMarker,
            Sprite::from_color(COLOR_WAYPOINT, Vec2::splat(WAYPOINT_SIZE)),
            Transform::from_translation(to_bevy(*wp).extend(0.0)),
        ));
    }

    // Build the behavior tree.
    let tree: Box<dyn BtNode> = Box::new(ReactiveSelector::new(vec![
        Box::new(Sequence::new(vec![
            Box::new(EnemyVisible),
            Box::new(ChaseEnemy {
                speed: CHASE_SPEED,
                arrive_distance: ARRIVE_DIST,
            }),
            Box::new(Attack),
        ])),
        Box::new(Patrol {
            speed: PATROL_SPEED,
            arrive_distance: ARRIVE_DIST,
        }),
    ]));

    let bb = Blackboard::new(bt_core::context::Vec2::ZERO, wps);
    let ctx = Context::new(bb, 0.0);

    // Spawn the agent.
    commands.spawn((
        Agent,
        BehaviorTreeComp { tree, ctx },
        Sprite::from_color(COLOR_PATROL, Vec2::splat(AGENT_SIZE)),
        Transform::from_translation(Vec3::ZERO),
    ));
}

fn handle_mouse_click(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut agents: Query<&mut BehaviorTreeComp, With<Agent>>,
    mut commands: Commands,
    targets: Query<Entity, With<TargetMarker>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(window) = windows.get_single() else {
        return;
    };
    let Ok((camera, cam_tf)) = cameras.get_single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_tf, cursor) else {
        return;
    };

    for mut bt in &mut agents {
        bt.ctx.blackboard.enemy_pos = Some(to_bt(world_pos));
    }

    // Remove old target marker(s) and spawn a new one.
    for entity in &targets {
        commands.entity(entity).despawn();
    }
    commands.spawn((
        TargetMarker,
        Sprite::from_color(COLOR_TARGET, Vec2::splat(TARGET_SIZE)),
        Transform::from_translation(world_pos.extend(1.0)),
    ));
}

fn tick_bt(mut query: Query<&mut BehaviorTreeComp>, time: Res<Time>) {
    for mut bt in &mut query {
        let bt = bt.as_mut();
        bt.ctx.dt = time.delta_secs();
        bt.tree.tick(&mut bt.ctx);
    }
}

fn sync_to_ecs(mut query: Query<(&BehaviorTreeComp, &mut Transform), With<Agent>>) {
    for (bt, mut transform) in &mut query {
        let pos = to_bevy(bt.ctx.blackboard.self_pos);
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
    }
}

fn update_visuals(
    mut agents: Query<(&BehaviorTreeComp, &mut Sprite), With<Agent>>,
    mut commands: Commands,
    targets: Query<Entity, With<TargetMarker>>,
) {
    for (bt, mut sprite) in &mut agents {
        if bt.ctx.blackboard.enemy_pos.is_some() {
            sprite.color = COLOR_CHASE;
        } else {
            sprite.color = COLOR_PATROL;
            // Remove target marker when enemy is cleared (after attack).
            for entity in &targets {
                commands.entity(entity).despawn();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "BT × Bevy Demo".into(),
                resolution: (800.0, 600.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup_scene)
        .add_systems(
            Update,
            (handle_mouse_click, tick_bt, sync_to_ecs, update_visuals).chain(),
        )
        .run();
}
