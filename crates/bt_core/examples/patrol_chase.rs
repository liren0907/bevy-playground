//! patrol_chase — minimal demonstration of bt_core in action (2D version).
//!
//! An "agent" patrols a triangular route. When an enemy appears on the
//! blackboard, the agent chases it using a `ReactiveSelector` — unlike
//! the with-memory `Selector`, reactive re-evaluates from child 0 every
//! tick, so the agent actually responds to the enemy appearing.
//!
//! The behavior tree:
//!
//!     ReactiveSelector
//!     ├── Sequence
//!     │   ├── EnemyVisible      (Condition)
//!     │   ├── ChaseEnemy        (Action, multi-frame)
//!     │   └── Attack            (Action, clears enemy_pos)
//!     └── Patrol                (Action, multi-frame, never terminates)
//!
//! The simulation runs 50 frames. An enemy appears at frame 15 and the
//! agent should chase, attack (clearing enemy), then resume patrol.

use bt_core::actions::{Attack, ChaseEnemy, EnemyVisible, Patrol};
use bt_core::composites::{ReactiveSelector, Sequence};
use bt_core::context::{Blackboard, Context, Vec2};
use bt_core::node::BtNode;

fn build_tree() -> ReactiveSelector {
    ReactiveSelector::new(vec![
        Box::new(Sequence::new(vec![
            Box::new(EnemyVisible),
            Box::new(ChaseEnemy {
                speed: 1.5,
                arrive_distance: 0.5,
            }),
            Box::new(Attack),
        ])),
        Box::new(Patrol {
            speed: 0.8,
            arrive_distance: 0.2,
        }),
    ])
}

fn main() {
    let waypoints = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(5.0, 0.0),
        Vec2::new(2.5, 4.0),
    ];
    let blackboard = Blackboard::new(Vec2::ZERO, waypoints);
    let mut ctx = Context::new(blackboard, 1.0);
    let mut tree = build_tree();

    for frame in 0..50 {
        if frame == 15 {
            ctx.blackboard.enemy_pos = Some(Vec2::new(7.0, 3.0));
            println!("--- enemy appears at (7.0, 3.0) ---");
        }

        let status = tree.tick(&mut ctx);

        println!(
            "frame {:>2} | pos=({:>6.2}, {:>6.2}) enemy={:<20} wp_idx={} | {:?}",
            frame,
            ctx.blackboard.self_pos.x,
            ctx.blackboard.self_pos.y,
            match ctx.blackboard.enemy_pos {
                Some(e) => format!("({:.1}, {:.1})", e.x, e.y),
                None => "None".to_string(),
            },
            ctx.blackboard.waypoint_idx,
            status
        );
    }
}
