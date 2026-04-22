# Bevy Playground — Zombie Survivor + Behavior Trees

A learning project exploring two things together: **Bevy ECS** game development and **Behavior Tree** AI. The repository ships a playable 2D shooter ("Zombie Survivor") whose zombie AI is driven by a from-scratch, zero-dependency Behavior Tree library.

The BT library is deliberately kept in its own crate with no Bevy imports, so the BT logic can be studied and tested in isolation. A minimal standalone Bevy demo shows the smallest possible wiring; the full game shows the pattern applied to real gameplay.

---

## Highlights

- **Zombie Survivor** — 2D top-down arena shooter: WASD to move, mouse to aim and shoot, survive waves of three zombie archetypes.
- **`bt_core`** — zero-dependency Behavior Tree crate (`Sequence`, `Selector`, `ReactiveSelector`, `Inverter`, a concrete `Blackboard`, leaves and actions). 60+ unit tests, no Bevy required.
- **`bt_bevy_demo`** — minimum viable wiring: one square, click to set a chase target, BT drives it.
- **Three-system chain (`pre_bt_sync → tick_zombie_bt → post_bt_sync`)** — a clean pattern for keeping BT logic pure while still driving Bevy entities.
- **Strangler-fig refactor** — zombie AI was migrated from `if/else` systems to per-entity behavior trees; the journey is documented stage by stage in `docs/docs-bt/`.

---

## Quick Start

Requires Rust (edition 2024) and a recent stable toolchain.

```bash
# Play the game
cargo run

# Minimal standalone Bevy + BT demo (click to set a chase target)
cargo run -p bt_bevy_demo

# Pure-Rust BT example, text output, no Bevy
cargo run --example patrol_chase -p bt_core

# Run the BT unit tests
cargo test -p bt_core

# Run a single test by name
cargo test -p bt_core reactive_preempts_lower_priority

# Run the game's integration tests
cargo test
```

Bevy is configured with `dynamic_linking` for faster incremental builds. Game code uses `opt-level = 1`; dependencies use `opt-level = 3` (see `Cargo.toml`).

### Controls (Zombie Survivor)

| Input | Action |
|---|---|
| WASD / Arrow keys | Move |
| Mouse | Aim |
| Left click | Shoot |
| Enter (menu) | Start game |

---

## Workspace Layout

This is a Cargo workspace with three crates:

```
bevy-playground/
├── src/                        ← root crate: the "Zombie Survivor" game
│   ├── main.rs                 ← App::new(), registers plugins/events/resources
│   ├── components.rs           ← shared component vocabulary
│   ├── events.rs, resources.rs ← shared events and resources
│   └── plugins/
│       ├── game.rs             ← camera, apply_velocity, window confinement
│       ├── player.rs           ← spawn, input, shooting, i-frames
│       ├── zombie.rs           ← spawn waves, difficulty ramp
│       ├── zombie_bt.rs        ← BT-driven zombie AI (three-system chain)
│       ├── combat.rs           ← collision, damage, death, power-ups
│       ├── ui.rs               ← menu, HUD, game over
│       └── animation.rs        ← wobble, trail, fade, floating effects
│
├── crates/
│   ├── bt_core/                ← zero-dependency Behavior Tree library
│   │   ├── src/
│   │   │   ├── status.rs       ← Status { Success, Failure, Running }
│   │   │   ├── node.rs         ← BtNode trait (Send + Sync)
│   │   │   ├── context.rs      ← Blackboard, Context, custom Vec2
│   │   │   ├── composites.rs   ← Sequence, Selector, ReactiveSelector
│   │   │   ├── decorators.rs   ← Inverter
│   │   │   ├── leaves.rs       ← test fixtures (AlwaysSuccess, CountToN)
│   │   │   └── actions.rs      ← ChaseEnemy/Patrol/Attack + ChaseTarget/FireIntent/...
│   │   └── examples/patrol_chase.rs
│   │
│   └── bt_bevy_demo/           ← minimal standalone Bevy app using bt_core
│       └── src/main.rs
│
├── docs/                       ← Zombie Survivor ECS architecture notes (Chinese)
│   └── docs-bt/                ← BT learning plan + walkthrough
└── .claude/CLAUDE.md           ← guidance for Claude Code
```

---

## Game Architecture (`src/`)

The game follows a **data / logic separation**:

- `components.rs`, `resources.rs`, `events.rs` are the shared vocabulary. Every plugin imports from them; they never import from plugins (no cycles).
- Each file in `plugins/` owns one game domain. Plugins communicate **only** through Events and Resources, never by importing each other.
- `AppState` (`Menu` / `Playing` / `GameOver`) gates systems with `.run_if(in_state(AppState::Playing))`.

The zombie AI used to live in `zombie.rs` as an if/else chain; it has been **extracted** into `zombie_bt.rs` and now runs as per-entity behavior trees (see below).

---

## Behavior Trees — `bt_core`

### Building blocks

| Concept | Type |
|---|---|
| Tick result | `Status { Success, Failure, Running }` |
| Node | `trait BtNode: Send + Sync { fn tick(&mut self, ctx: &mut Context) -> Status; fn reset(&mut self); }` |
| Shared data | `Blackboard` (concrete struct) + `Context { blackboard, dt }` |
| Composites | `Sequence`, `Selector` (with memory), `ReactiveSelector` |
| Decorator | `Inverter` (swaps Success↔Failure; passes Running through) |
| Actions (patrol family) | `ChaseEnemy`, `Patrol`, `Attack`, `EnemyVisible` — mutate `self_pos` directly |
| Actions (ECS family) | `ChaseTarget`, `StopMoving`, `InFiringRange`, `FireIntent` — write intent only |

### Key design decisions

- **Zero dependencies.** `bt_core`'s `Cargo.toml` has no dependencies; it even ships its own `Vec2`. This keeps the library testable without Bevy and forces a clean API boundary.
- **`BtNode: Send + Sync`.** The supertrait is required so that `Box<dyn BtNode>` can live inside a Bevy `Component` (Bevy requires Components to be `Send + Sync`).
- **Blackboard as a concrete struct**, not `HashMap<String, Box<dyn Any>>`. Type-safe and zero-ceremony to use. The trade-off is that patrol fields (`waypoints`) and zombie fields (`desired_velocity`, `wants_to_fire`, `fire_cooldown_ready`) coexist in the same struct — accepted as a bloat-cost for type safety.
- **`ReactiveSelector` vs with-memory `Selector`.** A with-memory `Selector` whose cursor is stuck on a `Running` lower-priority child (e.g. `Patrol`) will not re-check higher-priority conditions (e.g. "enemy appeared"). `ReactiveSelector` re-ticks from child 0 every frame and resets the previously-`Running` child if priority changes. The spitter zombie and the `patrol_chase` example both rely on this.
- **Intent vs. execution.** The zombie-family actions do not touch `self_pos`. They only set `desired_velocity` / `wants_to_fire` on the blackboard. Moving the entity and spawning projectiles is Bevy's job.

### Example — `patrol_chase`

```
ReactiveSelector
├── Sequence
│   ├── EnemyVisible     (condition)
│   ├── ChaseEnemy       (action — runs until arrived)
│   └── Attack           (clears enemy_pos)
└── Patrol               (action — cycles waypoints forever)
```

`cargo run --example patrol_chase -p bt_core` prints 50 frames of text output. An enemy appears at frame 15; the agent chases, attacks, and resumes patrol — all driven by `ReactiveSelector`'s preemption behavior.

---

## BT ↔ ECS Integration (`src/plugins/zombie_bt.rs`)

Each zombie entity carries a `BehaviorTreeComp { tree: Box<dyn BtNode>, ctx: Context }` component. A three-system chain runs every frame:

```
pre_bt_sync   →   tick_zombie_bt   →   post_bt_sync
(ECS → BB)        (pure BT logic)      (BB → ECS)
```

1. **`pre_bt_sync`** reads Bevy state — player `Transform`, zombie `Transform`, `FireRate` timer, `time.delta_secs()` — and writes it into each zombie's blackboard.
2. **`tick_zombie_bt`** calls `bt.tree.tick(&mut bt.ctx)` and nothing else. No Bevy queries, no `Commands`.
3. **`post_bt_sync`** reads `desired_velocity` / `wants_to_fire` from the blackboard and applies them: writes the `Velocity` component, spawns projectile entities via `Commands`, resets the `FireRate` timer.

The three systems are registered with `.chain()` so Bevy's scheduler guarantees the ECS→BT→ECS order within one frame.

### Zombie trees

```rust
Walker  : ChaseTarget { speed: 100 }
Runner  : ChaseTarget { speed: 200 }
Spitter : ReactiveSelector {
    Sequence { InFiringRange(250), StopMoving, FireIntent },
    ChaseTarget { speed: 60 },
}
```

Adding a new archetype is a matter of writing a new `build_tree()` function — the three systems need no changes.

### Vec2 conversion

`bt_core::Vec2` and `bevy::Vec2` are distinct types. `zombie_bt.rs` declares two helpers at the top of the file:

```rust
fn to_bevy(v: bt_core::Vec2) -> bevy::Vec2 { Vec2::new(v.x, v.y) }
fn to_bt(v: bevy::Vec2) -> bt_core::Vec2 { bt_core::Vec2::new(v.x, v.y) }
```

Always use them when crossing the boundary. Do **not** add a `From` impl on either side — that would couple `bt_core` to Bevy and defeat the whole point of keeping the library independent.

---

## Suggested Reading Order

If you want to understand the whole stack:

1. `crates/bt_core/src/status.rs` — three-valued result type.
2. `crates/bt_core/src/node.rs` — the `BtNode` trait.
3. `crates/bt_core/src/composites.rs` — focus on the difference between `Selector` and `ReactiveSelector`.
4. `crates/bt_core/examples/patrol_chase.rs` — run it and read the output.
5. `crates/bt_bevy_demo/src/main.rs` — smallest possible BT-driven Bevy app.
6. `src/plugins/zombie_bt.rs` — the production pattern: three-system chain, Vec2 conversion, per-archetype tree builders.
7. `cargo run` — play the game and watch the three zombie archetypes behave.

---

## Tech Stack

- **Rust**, edition 2024.
- **Bevy 0.15** with the `dynamic_linking` feature. API specifics: `Query::get_single()` (returns `Result`), `Sprite::from_color`, `Camera2d` (not `Camera2dBundle`).
- **`rand` 0.8** for zombie spawn positions / power-up drops.
- **No external dependencies** in `bt_core`.

---

## Documentation

- `docs/` — Zombie Survivor ECS architecture notes (Chinese), covering introduction, ECS concepts, architecture, gameplay systems, visual polish, and testing.
- `docs/docs-bt/` — BT learning plan, stage-by-stage design docs (`01`–`05`), a design journal, and `walkthrough.md`, a presentation-ready guide to the BT code and its Bevy integration.
- `.claude/CLAUDE.md` — guidance for Claude Code when working in this repo.

---

## License

No license declared — treat this repository as a personal learning project.
