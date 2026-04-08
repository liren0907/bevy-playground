# 03 — 專案架構：Plugin 設計與檔案結構

## 檔案結構

```
src/
├── main.rs              → App 入口：註冊所有 Plugin、State、Resource、Event
├── components.rs        → 所有 Component 定義（共用的資料詞彙表）
├── resources.rs         → 所有 Resource 定義（全域狀態）
├── events.rs            → 所有 Event 定義（系統間通訊協議）
└── plugins/
    ├── mod.rs           → re-export 所有 Plugin
    ├── game.rs          → GamePlugin：相機、物理、背景
    ├── player.rs        → PlayerPlugin：玩家生成、移動、射擊
    ├── zombie.rs        → ZombiePlugin：殭屍生成、AI、波次
    ├── combat.rs        → CombatPlugin：碰撞、傷害、爆炸、道具
    ├── ui.rs            → UIPlugin：選單、HUD、Game Over
    └── animation.rs     → AnimationPlugin：搖晃、拖尾、浮動、淡出
```

## 設計原則

### 資料與邏輯分離

```
components.rs  ─┐
resources.rs   ─┼─→  共用的「資料詞彙表」
events.rs      ─┘
                       ↓ 所有 Plugin 都 use 這些定義
plugins/
  game.rs      ─→  讀寫 Velocity, Transform
  player.rs    ─→  讀寫 Player, Health, Velocity
  zombie.rs    ─→  讀寫 Enemy, ZombieType, Velocity
  combat.rs    ─→  讀寫 Collider, Health, Damage + 發送 Event
  ui.rs        ─→  讀取 GameScore, Health + 接收 Event
  animation.rs ─→  讀寫 WobbleAnimation, Trail, FadeOut
```

**為什麼這樣分？**

- Component/Resource/Event 放在頂層 → 任何 Plugin 都能存取，不會有循環依賴
- 每個 Plugin 只 `use crate::components::*` → 它們之間不互相 import
- Plugin 之間的通訊只透過 **Event** 和 **Resource** → 零耦合

### Plugin 的職責劃分

每個 Plugin 對應一個**遊戲領域**（domain）：

| Plugin | 職責 | 擁有的 System |
|---|---|---|
| **GamePlugin** | 引擎層：相機、物理、背景 | setup_camera, apply_velocity, confine_to_window, spawn_background |
| **PlayerPlugin** | 玩家輸入和行為 | spawn_player, player_movement, player_shooting, player_invincibility |
| **ZombiePlugin** | 敵人 AI 和波次管理 | spawn_zombies, zombie_chase_ai, zombie_spitter_fire, check_wave_complete, increase_difficulty |
| **CombatPlugin** | 碰撞和傷害計算 | check_collisions, handle_*_collision, despawn_dead_*, tick_lifetimes, apply_score_events, spawn_explosion_effect, spawn_power_ups_on_kill |
| **UIPlugin** | 所有 UI 畫面 | setup_menu, setup_hud, setup_game_over, update_*_display, menu_input, game_over_input, apply_power_up |
| **AnimationPlugin** | 視覺動畫效果 | wobble_system, trail_system, fade_out_system, floating_system, direction_indicator_system |

### State 管理

遊戲有三個狀態，由 Bevy 的 `States` 機制管理：

```
    ┌──────────┐
    │   Menu   │ ←── 初始狀態
    └────┬─────┘
         │ 按 Space/Enter
         ▼
    ┌──────────┐
    │ Playing  │ ←── 所有遊戲 System 在此執行
    └────┬─────┘
         │ 血量歸零
         ▼
    ┌──────────┐
    │ GameOver │
    └────┬─────┘
         │ 按 Space/Enter
         └──→ 回到 Menu
```

每個狀態轉換時會觸發：
- `OnEnter(State)` → 初始化（生成 UI、生成玩家）
- `OnExit(State)` → 清理（despawn UI、despawn 所有遊戲 Entity）

System 用 `.run_if(in_state(AppState::Playing))` 控制只在特定狀態執行。

## main.rs 的角色

`main.rs` 是整個應用程式的**組裝點**（assembly point），它不包含遊戲邏輯：

```rust
fn main() {
    App::new()
        // 1. Bevy 內建
        .add_plugins(DefaultPlugins.set(WindowPlugin { ... }))
        // 2. 註冊遊戲狀態
        .init_state::<AppState>()
        // 3. 註冊全域資源
        .init_resource::<GameScore>()
        .init_resource::<WaveState>()
        .init_resource::<EnemySpawnTimer>()
        // 4. 註冊事件類型
        .add_event::<CollisionEvent>()
        .add_event::<ZombieKilledEvent>()
        // ... 更多事件
        // 5. 插入遊戲 Plugin
        .add_plugins((
            GamePlugin, PlayerPlugin, ZombiePlugin,
            CombatPlugin, UIPlugin, AnimationPlugin,
        ))
        .run();
}
```

這種模式讓你可以一眼看到整個遊戲的「零件清單」。

## 通用 vs 專用 System

專案中有兩種 System 風格：

### 通用 System（Generic）

`apply_velocity` 不關心 Entity 是什麼，它只處理「有 Velocity 的東西」：

```rust
fn apply_velocity(mut query: Query<(&mut Transform, &Velocity)>, time: Res<Time>) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}
```

玩家、殭屍、子彈、爆炸碎片 — 全部共用這一個 System。

### 專用 System（Specific）

`zombie_chase_ai` 只處理特定類型的 Entity：

```rust
fn zombie_chase_ai(
    mut zombies: Query<..., With<Enemy>>,   // ← 只選殭屍
    player: Query<&Transform, With<Player>>, // ← 找到玩家位置
) { ... }
```

**經驗法則**：能通用就通用，需要特定行為才專用。

---

## 下一章

[04 — 遊戲系統解析](04-gameplay-systems.md) — 逐一分析每個 System 的實作細節
