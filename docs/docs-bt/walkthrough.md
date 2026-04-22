# Behavior Tree Walkthrough — 從零到殭屍 AI

這份導覽稿設計成**對著 code 講**的形式，從 BT 的核心概念開始，最後走到 Bevy ECS 整合。
適合 live code walkthrough 或技術分享。

---

## Part 1：BT 核心設計（純 Rust，零依賴）

> 所有程式碼在 `crates/bt_core/src/` 底下，不依賴任何外部 crate。

### 1.1 Status — BT 的三種結果

**檔案：** `crates/bt_core/src/status.rs`

```rust
pub enum Status {
    Success,
    Failure,
    Running,
}
```

**講解重點：**
- BT 的世界觀只有三個狀態——成功、失敗、還在做
- `Running` 是 BT 跟遊戲引擎合作的關鍵：每一幀 tick 一次，`Running` 表示「我還沒做完，下一幀繼續」
- 跟 `bool` 最大的差別就是多了 `Running`——這讓 BT 能表達「持續進行中」的動作

### 1.2 BtNode trait — 所有節點的契約

**檔案：** `crates/bt_core/src/node.rs`

```rust
pub trait BtNode: Send + Sync {
    fn tick(&mut self, ctx: &mut Context) -> Status;
    fn reset(&mut self) {}
}
```

**講解重點：**
- 整個 BT 系統的核心只有一個 trait，兩個方法
- `tick()`：每幀呼叫一次，回傳三種狀態之一
- `reset()`：重設內部狀態，讓節點可以重新開始（預設是 no-op）
- `Send + Sync`：因為 Bevy 的 Component 必須是 Send + Sync，這是為了後面整合而加的 supertrait

### 1.3 Context & Blackboard — 節點之間怎麼溝通

**檔案：** `crates/bt_core/src/context.rs`

```rust
pub struct Context {
    pub blackboard: Blackboard,
    pub dt: f32,
}

pub struct Blackboard {
    pub self_pos: Vec2,
    pub enemy_pos: Option<Vec2>,
    pub waypoints: Vec<Vec2>,
    pub waypoint_idx: usize,
    pub desired_velocity: Vec2,
    pub fire_cooldown_ready: bool,
    pub wants_to_fire: bool,
}
```

**講解重點：**
- BT 節點之間不直接通訊，全部透過 Blackboard 讀寫共享資料
- 這裡用**具體 struct**（不是 `HashMap<String, dyn Any>`）——型別安全、零開銷，但每加新場景就要改 struct
- 上半部（`self_pos`、`enemy_pos`、`waypoints`）是巡邏用的；下半部（`desired_velocity`、`wants_to_fire`）是殭屍遊戲用的——這就是具體 struct 的代價，所有場景的欄位混在一起
- `Vec2` 是自己定義的（不用 Bevy 的），保持 bt_core 零依賴

### 1.4 Leaf 節點 — 最簡單的 BtNode 實作

**檔案：** `crates/bt_core/src/leaves.rs`

```rust
// 永遠成功
pub struct AlwaysSuccess;
impl BtNode for AlwaysSuccess {
    fn tick(&mut self, _ctx: &mut Context) -> Status { Status::Success }
}

// 需要 n 次 tick 才完成（展示 Running 狀態）
pub struct CountToN { remaining: u32, total: u32 }
```

**講解重點：**
- `AlwaysSuccess` / `AlwaysFailure`：最小的節點，一行就實作完。主要用來測試 composite 節點
- `CountToN`：**第一個有狀態的節點**——前 n-1 次 tick 回傳 `Running`，第 n 次才 `Success`。這是理解「BT 怎麼跨多幀執行」的最佳教材
- `reset()` 把 remaining 恢復到 total——這就是為什麼 trait 需要 reset 方法

### 1.5 Composite 節點 — 控制流的核心

**檔案：** `crates/bt_core/src/composites.rs`

#### Sequence（AND 邏輯）

```rust
pub struct Sequence {
    children: Vec<Box<dyn BtNode>>,
    current: usize,  // ← cursor，記住做到哪裡
}
```

- 從左到右 tick children
- 任何一個 `Failure` → 整體 `Failure`（短路）
- 任何一個 `Running` → 暫停，**下一幀從同一個 child 繼續**（with-memory）
- 全部 `Success` → 整體 `Success`
- 類比：`if a() && b() && c()`，但支援多幀執行

#### Selector（OR 邏輯）

```rust
pub struct Selector {
    children: Vec<Box<dyn BtNode>>,
    current: usize,
}
```

- 從左到右找第一個不 Failure 的 child
- 任何一個 `Success` → 整體 `Success`（短路）
- 任何一個 `Running` → 暫停，下一幀繼續
- 全部 `Failure` → 整體 `Failure`
- 類比：`if a() || b() || c()`

#### ReactiveSelector（reactive，無記憶）

```rust
pub struct ReactiveSelector {
    children: Vec<Box<dyn BtNode>>,
    last_running: Option<usize>,  // ← 記住上次誰在 Running
}
```

**這是最重要的設計發現：**

- 跟 Selector 的差別：**每次 tick 都從 child 0 重新評估**
- 如果高優先級 child 從 Failure 變成 Running/Success，低優先級的 Running child 會被 **reset（中斷）**
- With-memory Selector 的問題：cursor 停在 Patrol（一直 Running），就算敵人出現了也不會回去檢查 EnemyVisible
- ReactiveSelector 解決了這個問題：每幀都重新檢查「敵人出現了嗎？」

> **Demo 建議：** 跑 `cargo run --example patrol_chase -p bt_core` 看實際輸出。frame 15 敵人出現，agent 立刻切換到追擊行為。

### 1.6 Decorator — 修飾單一子節點

**檔案：** `crates/bt_core/src/decorators.rs`

```rust
pub struct Inverter { child: Box<dyn BtNode> }

// Success ↔ Failure，Running 不動
```

**講解重點：**
- `Running` 不反轉——Running 表示「還在做」，反轉它在語義上是說謊
- Inverter 在 ReactiveSelector 的測試裡被大量使用，用來製造「先 Running 後 Failure」的節點

### 1.7 Action 節點 — 有副作用的葉節點

**檔案：** `crates/bt_core/src/actions.rs`

分兩組：

**巡邏用（直接移動 self_pos）：**
| 節點 | 功能 | 回傳 |
|------|------|------|
| `EnemyVisible` | 檢查 enemy_pos 是否存在 | S / F |
| `ChaseEnemy` | 移動 self_pos 朝向敵人 | R / S / F |
| `Attack` | 清除 enemy_pos | S |
| `Patrol` | 沿 waypoints 循環移動 | R / F |

**殭屍用（設定意圖，不直接移動）：**
| 節點 | 功能 | 回傳 |
|------|------|------|
| `ChaseTarget` | 設定 `desired_velocity` 朝向敵人 | R / S / F |
| `StopMoving` | 設定 `desired_velocity = 0` | S |
| `InFiringRange` | 檢查距離 ≤ range | S / F |
| `FireIntent` | 若 cooldown ready，設定 `wants_to_fire` | S / F |

**關鍵區分 — ChaseEnemy vs ChaseTarget：**
- `ChaseEnemy`：直接修改 `self_pos`（適合純 BT demo，BT 自己掌控世界）
- `ChaseTarget`：只設定 `desired_velocity`（適合 ECS 整合，讓 Bevy 的 system 做實際移動）
- 這就是 **Intent → Execution 模式**——BT 只宣告意圖，ECS 負責執行

---

## Part 2：BT 接入 Bevy ECS（阻抗匹配）

> 所有程式碼在 `src/plugins/zombie_bt.rs`

### 2.1 核心問題：BT 和 ECS 天生不合

| | Behavior Tree | ECS |
|---|---|---|
| 結構 | 階層式（樹） | 扁平式（table） |
| 狀態 | 有狀態（cursor、Running） | 無狀態（每幀從零開始） |
| 粒度 | Per-entity（一棵樹一個 AI） | Batch（一個 system 處理所有同類 entity） |

### 2.2 解法：三步 System Chain

**檔案：** `src/plugins/zombie_bt.rs:177-185`

```rust
app.add_systems(Update,
    (pre_bt_sync, tick_zombie_bt, post_bt_sync)
        .chain()
        .run_if(in_state(AppState::Playing)),
);
```

每幀執行順序：

```
ECS World ──pre_bt_sync──▶ Blackboard ──tick──▶ Blackboard ──post_bt_sync──▶ ECS World
  (Transform,                (self_pos,          (desired_velocity,           (Velocity,
   FireRate,                  enemy_pos,           wants_to_fire)              Projectile
   Player pos)                fire_cooldown)                                   spawn)
```

#### Step 1：pre_bt_sync（ECS → Blackboard）

**檔案：** `src/plugins/zombie_bt.rs:82-108`

把 Bevy 世界的狀態寫入每個殭屍的 Blackboard：
- Player 的 Transform → `enemy_pos`
- 殭屍的 Transform → `self_pos`
- FireRate timer → `fire_cooldown_ready`
- `time.delta_secs()` → `ctx.dt`

#### Step 2：tick_zombie_bt（純 BT 邏輯）

**檔案：** `src/plugins/zombie_bt.rs:111-116`

```rust
fn tick_zombie_bt(mut zombies: Query<&mut BehaviorTreeComp, With<BtDriven>>) {
    for mut bt in &mut zombies {
        let bt = &mut *bt;
        bt.tree.tick(&mut bt.ctx);
    }
}
```

這一步完全不碰 ECS——只呼叫 bt_core 的純 Rust 邏輯。

#### Step 3：post_bt_sync（Blackboard → ECS）

**檔案：** `src/plugins/zombie_bt.rs:122-168`

讀取 BT 的輸出，寫回 ECS：
- `desired_velocity` → `Velocity` component
- `wants_to_fire = true` → spawn 投射物 entity + reset cooldown

**投射物 spawn 是最好的 Intent → Execution 範例：**
- BT 節點 `FireIntent` 只是設定一個 bool（`wants_to_fire = true`）
- 它不知道怎麼 spawn entity、不知道 Commands、不知道投射物的速度和大小
- 所有這些都是 ECS sync system 的責任

### 2.3 Component 設計

**檔案：** `src/plugins/zombie_bt.rs:16-24`

```rust
#[derive(Component)]
pub struct BtDriven;  // marker

#[derive(Component)]
pub struct BehaviorTreeComp {
    pub tree: Box<dyn BtNode>,
    pub ctx: Context,
}
```

- `BtDriven`：marker component，用於 Strangler Fig 遷移策略（舊 AI 用 `Without<BtDriven>`，新 AI 用 `With<BtDriven>`）
- `BehaviorTreeComp`：每個殭屍自己一棵樹 + 一份 Context。`Box<dyn BtNode>` 讓不同殭屍可以有不同的樹結構

### 2.4 三種殭屍的行為樹

**檔案：** `src/plugins/zombie_bt.rs:47-68`

```
Walker:   ChaseTarget { speed: 100 }          ← 一個節點，直追

Runner:   ChaseTarget { speed: 200 }          ← 一個節點，跑更快

Spitter:  ReactiveSelector                    ← 有策略的 AI
          ├── Sequence
          │   ├── InFiringRange(250)           ← 條件：在射程內？
          │   ├── StopMoving                   ← 停下來
          │   └── FireIntent                   ← 開火意圖
          └── ChaseTarget { speed: 60 }        ← fallback：慢慢追
```

**講解重點：**
- Walker/Runner 的 BT 只有一個節點，看起來像是 overkill——但重要的是它們現在**跟 Spitter 使用同一套架構**
- Spitter 展示了 BT 的真正價值：`ReactiveSelector` 讓它在追擊途中一進入射程就立刻停下開火，離開射程就繼續追
- 如果用 if/else 寫，Spitter 的邏輯會散落在 `zombie_chase_ai` 和 `zombie_spitter_fire` 兩個 system 裡

### 2.5 Vec2 轉換（bt_core ↔ bevy）

**檔案：** `src/plugins/zombie_bt.rs:30-36`

```rust
fn to_bevy(v: bt_core::context::Vec2) -> Vec2 { Vec2::new(v.x, v.y) }
fn to_bt(v: Vec2) -> bt_core::context::Vec2 { bt_core::context::Vec2::new(v.x, v.y) }
```

bt_core 有自己的 Vec2（零依賴），Bevy 也有自己的。兩個 helper function 做轉換。
這是 **bt_core 堅持零依賴的代價**——但好處是 bt_core 可以不碰 Bevy 就獨立測試。

### 2.6 殭屍 Spawn 入口

**檔案：** `src/plugins/zombie.rs:108-109`

```rust
// Attach behavior tree.
zombie.insert(new_bt_component(kind));
```

Spawn 時根據 ZombieKind 建立對應的 BT 並掛上去。一行搞定。

---

## 總結：設計決策速查

| 決策 | 選擇 | 為什麼 |
|------|------|--------|
| Blackboard 型別 | 具體 struct | 型別安全、零開銷；代價是不同場景的欄位混在一起 |
| BT ↔ ECS 橋接 | 三步 sync（pre → tick → post） | 職責分離：BT 不碰 ECS，ECS 不碰 BT 內部 |
| 移動方式 | Intent → Execution | BT 設定 `desired_velocity`，ECS 的 `apply_velocity` system 執行 |
| 射擊方式 | Intent → Execution | BT 設定 `wants_to_fire`，sync system spawn 投射物 |
| Selector 類型 | ReactiveSelector（非 with-memory） | 避免「耳聾問題」——低優先級 Running 時高優先級條件變化要能被偵測到 |
| bt_core 依賴 | 零外部依賴 | 可獨立測試、不綁定遊戲引擎；代價是需要自定 Vec2 + 轉換 |
| 遷移策略 | Strangler Fig | 舊 AI 和新 BT 可以並存，透過 `With` / `Without` filter 分流 |

---

## Live Demo 建議

1. **先跑純 BT demo**（不需要 Bevy 視窗）：
   ```bash
   cargo run --example patrol_chase -p bt_core
   ```
   看 frame 15 敵人出現時 agent 的行為切換。

2. **再跑遊戲**：
   ```bash
   cargo run
   ```
   觀察三種殭屍的行為差異：
   - Walker（深綠）：直線追你
   - Runner（亮綠，有拖尾）：快速追你
   - Spitter（紫色，有搖晃）：保持距離射擊，被逼近時才追

3. **對照 code**：打開 `zombie_bt.rs`，指出 pre_bt_sync → tick → post_bt_sync 的三步流程，展示 BT 意圖如何變成 ECS 行為。
