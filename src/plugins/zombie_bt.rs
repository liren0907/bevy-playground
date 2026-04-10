use bevy::prelude::*;

use bt_core::actions::{ChaseTarget, FireIntent, InFiringRange, StopMoving};
use bt_core::composites::{ReactiveSelector, Sequence};
use bt_core::context::{Blackboard, Context};
use bt_core::node::BtNode;

use crate::components::*;
use crate::resources::AppState;

// ---------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------

/// Marker: this zombie's AI is driven by a behavior tree.
#[derive(Component)]
pub struct BtDriven;

/// Holds a zombie's BT tree and its per-entity context.
#[derive(Component)]
pub struct BehaviorTreeComp {
    pub tree: Box<dyn BtNode>,
    pub ctx: Context,
}

// ---------------------------------------------------------------------------
// bt_core::Vec2 ↔ bevy::Vec2 conversion
// ---------------------------------------------------------------------------

fn to_bevy(v: bt_core::context::Vec2) -> Vec2 {
    Vec2::new(v.x, v.y)
}

fn to_bt(v: Vec2) -> bt_core::context::Vec2 {
    bt_core::context::Vec2::new(v.x, v.y)
}

// ---------------------------------------------------------------------------
// Tree builders
// ---------------------------------------------------------------------------

const WALKER_SPEED: f32 = 100.0;
const RUNNER_SPEED: f32 = 200.0;
const SPITTER_SPEED: f32 = 60.0;
const SPITTER_RANGE: f32 = 250.0;

pub fn build_tree(kind: ZombieKind) -> Box<dyn BtNode> {
    match kind {
        ZombieKind::Walker => Box::new(ChaseTarget {
            speed: WALKER_SPEED,
        }),
        ZombieKind::Runner => Box::new(ChaseTarget {
            speed: RUNNER_SPEED,
        }),
        ZombieKind::Spitter => Box::new(ReactiveSelector::new(vec![
            Box::new(Sequence::new(vec![
                Box::new(InFiringRange {
                    range: SPITTER_RANGE,
                }),
                Box::new(StopMoving),
                Box::new(FireIntent),
            ])),
            Box::new(ChaseTarget {
                speed: SPITTER_SPEED,
            }),
        ])),
    }
}

pub fn new_bt_component(kind: ZombieKind) -> (BtDriven, BehaviorTreeComp) {
    let tree = build_tree(kind);
    let bb = Blackboard::new(bt_core::context::Vec2::ZERO, vec![]);
    let ctx = Context::new(bb, 0.0);
    (BtDriven, BehaviorTreeComp { tree, ctx })
}

// ---------------------------------------------------------------------------
// Systems
// ---------------------------------------------------------------------------

/// Before BT tick: copy ECS world state into each zombie's blackboard.
fn pre_bt_sync(
    mut zombies: Query<
        (&mut BehaviorTreeComp, &Transform, Option<&mut FireRate>),
        With<BtDriven>,
    >,
    player: Query<&Transform, With<Player>>,
    time: Res<Time>,
) {
    let Ok(player_tf) = player.get_single() else {
        return;
    };
    let player_pos = to_bt(player_tf.translation.truncate());

    for (mut bt, zombie_tf, fire_rate) in &mut zombies {
        let bb = &mut bt.ctx.blackboard;
        bb.self_pos = to_bt(zombie_tf.translation.truncate());
        bb.enemy_pos = Some(player_pos);
        bb.wants_to_fire = false;

        if let Some(mut fr) = fire_rate {
            fr.cooldown.tick(time.delta());
            bb.fire_cooldown_ready = fr.cooldown.finished();
        }

        bt.ctx.dt = time.delta_secs();
    }
}

/// Tick all BT-driven zombie trees.
fn tick_zombie_bt(mut zombies: Query<&mut BehaviorTreeComp, With<BtDriven>>) {
    for mut bt in &mut zombies {
        let bt = &mut *bt;
        bt.tree.tick(&mut bt.ctx);
    }
}

/// After BT tick: apply BT outputs back to ECS.
const SPIT_SPEED: f32 = 350.0;
const SPIT_SIZE: f32 = 6.0;

fn post_bt_sync(
    mut commands: Commands,
    mut zombies: Query<
        (&mut BehaviorTreeComp, &Transform, &mut Velocity, Option<&mut FireRate>),
        With<BtDriven>,
    >,
    player: Query<&Transform, With<Player>>,
) {
    let player_pos = player
        .get_single()
        .map(|t| t.translation.truncate())
        .ok();

    for (mut bt, zombie_tf, mut velocity, fire_rate) in &mut zombies {
        // Apply desired velocity.
        velocity.0 = to_bevy(bt.ctx.blackboard.desired_velocity);

        // Handle fire intent (spitter projectile spawn).
        if bt.ctx.blackboard.wants_to_fire {
            if let Some(mut fr) = fire_rate {
                fr.cooldown.reset();
            }

            if let Some(p_pos) = player_pos {
                let dir = (p_pos - zombie_tf.translation.truncate()).normalize_or_zero();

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
                        Color::srgb(0.3, 0.8, 0.1),
                        Vec2::splat(SPIT_SIZE),
                    ),
                    Transform::from_translation(zombie_tf.translation),
                ));
            }

            bt.ctx.blackboard.wants_to_fire = false;
        }
    }
}

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

pub struct ZombieBtPlugin;

impl Plugin for ZombieBtPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (pre_bt_sync, tick_zombie_bt, post_bt_sync)
                .chain()
                .run_if(in_state(AppState::Playing)),
        );
    }
}
