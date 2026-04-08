# 02 — ECS 核心概念：用程式碼說話

本章用 Zombie Survivor 的實際程式碼，逐一解釋 ECS 的六大核心概念。

---

## 1. Entity（實體）

Entity 就是一個 **ID**。它本身不帶任何資料或行為，只是一個編號。

在 Bevy 中，你不會直接操作 Entity ID，而是透過 `Commands` 來生成：

```rust
// src/plugins/player.rs
fn spawn_player(mut commands: Commands) {
    commands.spawn((       // ← 生成一個新的 Entity
        Player,            // ← 附加 Component
        Health::new(100.0),
        Velocity(Vec2::ZERO),
        // ...
    ));
}
```

`commands.spawn((...))` 做了兩件事：
1. 分配一個新的 Entity ID（例如 Entity #42）
2. 把括號內的所有 Component 附加到這個 Entity 上

---

## 2. Component（元件）

Component 是**純資料**。它不包含任何邏輯，只描述「這個 Entity 是什麼」或「這個 Entity 有什麼屬性」。

### Marker Component（標記元件）

最簡單的 Component，不帶資料，只用來標記「這個 Entity 是什麼角色」：

```rust
// src/components.rs
#[derive(Component)]
pub struct Player;       // 這是玩家

#[derive(Component)]
pub struct Enemy;        // 這是敵人（殭屍）

#[derive(Component)]
pub struct Projectile;   // 這是子彈

#[derive(Component)]
pub struct FromPlayer;   // 這顆子彈是玩家發射的

#[derive(Component)]
pub struct FromEnemy;    // 這顆子彈是殭屍發射的
```

### Data Component（資料元件）

帶有實際資料的 Component：

```rust
// src/components.rs
#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

#[derive(Component)]
pub struct Velocity(pub Vec2);

#[derive(Component)]
pub struct Damage(pub f32);

#[derive(Component)]
pub struct Collider {
    pub radius: f32,
}
```

### 組合的力量

ECS 的精髓在於 **組合**。同一個 `Health` Component 可以給玩家用，也可以給殭屍用：

```
玩家 Entity = [Player] + [Health(100)] + [Velocity] + [MovementSpeed(300)] + [Collider]
殭屍 Entity = [Enemy]  + [Health(20)]  + [Velocity] + [MovementSpeed(100)] + [Collider] + [Damage(15)]
子彈 Entity = [Projectile] + [FromPlayer] + [Velocity] + [Damage(10)] + [Lifetime(2s)]
```

不需要繼承！不需要 `class Zombie extends Entity`！

---

## 3. System（系統）

System 是**純邏輯**。它是一個普通的 Rust 函式，Bevy 會根據函式參數自動注入所需的資料。

```rust
// src/plugins/game.rs
fn apply_velocity(
    mut query: Query<(&mut Transform, &Velocity)>,  // ← 自動注入
    time: Res<Time>,                                  // ← 自動注入
) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}
```

**注意**：這個 System 不知道也不關心它在移動的是玩家、殭屍還是子彈。它只關心「所有同時擁有 `Transform` 和 `Velocity` 的 Entity」。這就是 ECS 的解耦。

### Query 與 Filter

Query 是 System 存取 Entity 資料的方式：

```rust
// 取得所有有 Transform 和 Velocity 的 Entity
Query<(&Transform, &Velocity)>

// 只取有 Enemy marker 的 Entity
Query<(&Transform, &mut Velocity, &MovementSpeed), With<Enemy>>

// 取有 Player 但沒有 Invincible 的 Entity（可以被打的玩家）
Query<Entity, (With<Player>, Without<Invincible>)>

// 只取這幀 Health 被修改過的 Enemy（效能優化）
Query<(Entity, &Health), (With<Enemy>, Changed<Health>)>
```

`With<T>` 和 `Without<T>` 是 **Filter**，它們不取出資料，只過濾哪些 Entity 符合條件。

`Changed<T>` 是特殊的 Filter，只選取這幀被修改過的 Component，用於避免每幀都重新計算。

---

## 4. Resource（資源）

Resource 是**全域共享的資料**。不像 Component 附加在特定 Entity 上，Resource 是全遊戲唯一的。

```rust
// src/resources.rs
#[derive(Resource, Default)]
pub struct GameScore {
    pub value: u32,
    pub kills: u32,
}

#[derive(Resource)]
pub struct WaveState {
    pub number: u32,
    pub enemies_remaining: u32,
}

#[derive(Resource)]
pub struct EnemySpawnTimer(pub Timer);
```

在 System 中讀取 Resource：

```rust
// Res<T> = 唯讀
fn check_wave(wave: Res<WaveState>) { ... }

// ResMut<T> = 可寫
fn update_score(mut score: ResMut<GameScore>) {
    score.kills += 1;
}
```

### Component vs Resource 的選擇

| 用途 | 選擇 |
|---|---|
| 每個 Entity 都可能有不同值（如血量） | Component |
| 全遊戲只有一份（如總分） | Resource |
| 遊戲狀態（如選單/遊玩中） | States（特殊的 Resource） |

---

## 5. Event（事件）

Event 是 **System 之間的通訊管道**。一個 System 發送事件，另一個 System 接收並處理。

```rust
// src/events.rs
#[derive(Event)]
pub struct ZombieKilledEvent {
    pub position: Vec2,
    pub score_value: u32,
}
```

發送事件：

```rust
// src/plugins/combat.rs — 子彈擊中殭屍時
fn handle_projectile_enemy_collision(
    mut ev_destroyed: EventWriter<ZombieKilledEvent>,  // ← 事件寫入器
    // ...
) {
    // 殭屍死亡時發送事件
    ev_destroyed.send(ZombieKilledEvent {
        position: pos,
        score_value: score_val.0,
    });
}
```

接收事件：

```rust
// src/plugins/combat.rs — 另一個 System 接收並處理
fn apply_score_events(
    mut ev_destroyed: EventReader<ZombieKilledEvent>,  // ← 事件讀取器
    mut ev_score: EventWriter<ScoreEvent>,              // ← 可以連鎖發送其他事件
    mut ev_explosion: EventWriter<SpawnExplosionEvent>,
    mut score: ResMut<GameScore>,
) {
    for event in ev_destroyed.read() {
        score.kills += 1;
        ev_score.send(ScoreEvent { points: event.score_value });
        ev_explosion.send(SpawnExplosionEvent { position: event.position, scale: 1.0 });
    }
}
```

### 事件連鎖

本專案的事件流：

```
子彈碰到殭屍
  → ZombieKilledEvent
    → ScoreEvent → 更新分數 UI
    → SpawnExplosionEvent → 碎片爆炸動畫
    → 可能掉落道具
      → PowerUpCollectedEvent → 增加血量/速度/射速
```

這種設計讓每個 System 都只負責一件事，透過事件串連。

---

## 6. Plugin（插件）

Plugin 是 **System 的組織單位**。它把相關的 System 打包成一個模組：

```rust
// src/plugins/zombie.rs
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
                .run_if(in_state(AppState::Playing)),  // ← 只在遊戲進行中執行
        );
    }
}
```

最後在 `main.rs` 組裝：

```rust
App::new()
    .add_plugins(DefaultPlugins)     // Bevy 內建
    .add_plugins((
        GamePlugin,                  // 通用邏輯
        PlayerPlugin,                // 玩家
        ZombiePlugin,                // 殭屍
        CombatPlugin,                // 戰鬥
        UIPlugin,                    // 介面
        AnimationPlugin,             // 動畫
    ))
    .run();
```

**Plugin 就像樂高積木** — 隨時可以拔掉一個 Plugin 而不影響其他部分。

---

## 概念對照表

| ECS 概念 | Bevy API | 遊戲中的例子 |
|---|---|---|
| Entity | `commands.spawn(...)` | 玩家、殭屍、子彈、道具 |
| Component | `#[derive(Component)]` | Health, Velocity, Enemy, Player |
| System | `fn system(query: Query<...>)` | apply_velocity, zombie_chase_ai |
| Resource | `#[derive(Resource)]` | GameScore, WaveState |
| Event | `#[derive(Event)]` | ZombieKilledEvent, ScoreEvent |
| Plugin | `impl Plugin for T` | ZombiePlugin, CombatPlugin |
| Query Filter | `With<T>`, `Without<T>`, `Changed<T>` | 篩選玩家/敵人/被修改的元件 |
| State | `#[derive(States)]` | AppState::Menu / Playing / GameOver |

---

## 下一章

[03 — 專案架構](03-architecture.md) — 深入了解檔案結構和 Plugin 設計模式
