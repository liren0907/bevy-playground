# 06 — 測試：ECS 為什麼天生適合測試

ECS 最被低估的優勢之一就是**可測試性**。本章解釋為什麼 ECS 讓測試變得簡單，並展示實際的測試程式碼。

---

## OOP 遊戲測試的痛點

傳統 OOP 遊戲要測試一個「殭屍被子彈打死」的邏輯：

```python
# 虛擬碼 — OOP 風格
class Zombie(Enemy):
    def __init__(self):
        self.health = 20
        self.renderer = SpriteRenderer()   # 需要 GPU
        self.audio = AudioManager()         # 需要音效系統
        self.physics = PhysicsBody()        # 需要物理引擎
        self.scene = SceneManager.current   # 需要場景管理器

    def take_damage(self, amount):
        self.health -= amount
        self.audio.play("hit")              # 測試時會爆掉
        if self.health <= 0:
            self.scene.spawn_explosion()    # 依賴場景
            self.renderer.destroy()         # 依賴 GPU
```

**問題**：
- 每個物件都耦合了渲染、音效、物理等系統
- 要測試 `take_damage` 就必須 mock 整個遊戲環境
- 物件之間互相引用，難以隔離

## ECS 測試的優勢

ECS 中，同樣的邏輯是這樣的：

```rust
// System：純函式，輸入是 Query 和 Event
fn handle_projectile_enemy_collision(
    mut ev_collision: EventReader<CollisionEvent>,
    mut ev_destroyed: EventWriter<ZombieKilledEvent>,
    projectiles: Query<(Entity, &Damage), (With<Projectile>, With<FromPlayer>)>,
    mut enemies: Query<(Entity, &mut Health, &ScoreValue, &Transform), With<Enemy>>,
) { ... }
```

**優勢**：
- System 不依賴渲染、音效或任何外部系統
- 輸入是 Query（資料）和 Event（訊號），全部可以在測試中建構
- 不需要 mock — 直接建一個最小的 `World`，放入需要的 Entity 就好

---

## Bevy 的測試工具

### 最小測試環境

```rust
fn setup_test_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);                    // 最小執行環境（只有核心排程）
    app.add_plugins(bevy::state::app::StatesPlugin);    // State 支援
    app.init_state::<AppState>();                        // 註冊遊戲狀態
    app.init_resource::<GameScore>();                    // 註冊需要的 Resource
    app.add_event::<CollisionEvent>();                   // 註冊需要的 Event
    // ... 按需添加
    app
}
```

**關鍵**：用 `MinimalPlugins` 而不是 `DefaultPlugins`。這樣不需要 GPU、視窗、音效 — 測試可以在 CI 伺服器上跑。

### 測試流程

```
1. 建立 App + MinimalPlugins
2. 註冊需要的 Plugin / Resource / Event
3. 設定遊戲狀態（切到 Playing）
4. Spawn 測試用的 Entity
5. 呼叫 app.update()（執行一幀）
6. 斷言結果
```

---

## 測試範例解析

### 範例 1：Component 資料結構測試

最簡單的測試 — 不需要 App，直接測試資料結構：

```rust
#[test]
fn test_health_new() {
    let health = Health::new(100.0);
    assert_eq!(health.current, 100.0);
    assert_eq!(health.max, 100.0);
}

#[test]
fn test_health_damage() {
    let mut health = Health::new(50.0);
    health.current -= 20.0;
    assert_eq!(health.current, 30.0);
    assert_eq!(health.max, 50.0);  // max 不應該被改變
}
```

**展示**：Component 是純資料，可以像普通 struct 一樣測試。

### 範例 2：System 邏輯測試 — apply_velocity

```rust
#[test]
fn test_apply_velocity() {
    let mut app = setup_test_app();
    app.add_plugins(GamePlugin);

    // 切換到 Playing 狀態（因為 system 有 run_if 條件）
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();

    // Spawn 一個有速度的 Entity
    let entity = app.world_mut()
        .spawn((
            Transform::from_xyz(0.0, 0.0, 0.0),
            Velocity(Vec2::new(100.0, 0.0)),
        ))
        .id();

    // 跑幾幀
    for _ in 0..10 {
        app.update();
    }

    // 驗證：Entity 應該往右移動了
    let transform = app.world().entity(entity).get::<Transform>().unwrap();
    assert!(transform.translation.x > 0.0);
}
```

**展示**：
- `apply_velocity` 是通用 System — 我們不需要 spawn 一個完整的玩家或殭屍，只需要 `Transform + Velocity`
- 不需要渲染就能測試物理邏輯

### 範例 3：碰撞偵測測試

```rust
#[test]
fn test_collision_detection() {
    let mut app = setup_test_app();
    app.add_plugins(CombatPlugin);

    // 切到 Playing
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();

    // 兩個重疊的 Entity（距離 10 < 半徑和 40）
    app.world_mut().spawn((
        Transform::from_xyz(0.0, 0.0, 0.0),
        Collider { radius: 20.0 },
    ));
    app.world_mut().spawn((
        Transform::from_xyz(10.0, 0.0, 0.0),
        Collider { radius: 20.0 },
    ));

    app.update();

    // 驗證：應該有 CollisionEvent
    let events = app.world().resource::<Events<CollisionEvent>>();
    let mut reader = events.get_cursor();
    let count = reader.read(events).count();
    assert!(count > 0);
}
```

**展示**：
- 碰撞偵測不需要子彈、殭屍或任何遊戲邏輯 — 只需要 `Transform + Collider`
- 可以精確控制 Entity 的位置來測試邊界條件

### 範例 4：事件連鎖測試

```rust
#[test]
fn test_zombie_killed_increases_kills() {
    let mut app = setup_test_app();
    app.add_plugins(CombatPlugin);

    // 切到 Playing
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();

    // 手動發送 ZombieKilledEvent
    app.world_mut()
        .resource_mut::<Events<ZombieKilledEvent>>()
        .send(ZombieKilledEvent {
            position: Vec2::new(100.0, 200.0),
            score_value: 150,
        });

    app.update();

    // 驗證：kills 應該 +1
    let score = app.world().resource::<GameScore>();
    assert_eq!(score.kills, 1);
}
```

**展示**：
- 可以直接注入 Event，不需要實際發生碰撞
- 測試 `apply_score_events` System 對 `ZombieKilledEvent` 的反應
- Event 驅動架構讓每個環節都可以獨立測試

### 範例 5：生命週期測試

```rust
#[test]
fn test_lifetime_despawns_entity() {
    let mut app = setup_test_app();
    app.add_plugins(CombatPlugin);

    // 切到 Playing
    // ...

    // Spawn 一個極短壽命的 Entity
    let entity = app.world_mut()
        .spawn((
            Lifetime::from_seconds(0.001),
            Transform::from_xyz(0.0, 0.0, 0.0),
        ))
        .id();

    // 跑幾幀讓 Timer 到期
    for _ in 0..20 {
        app.update();
    }

    // 驗證：Entity 應該被 despawn 了
    assert!(app.world().get_entity(entity).is_err());
}
```

**展示**：
- `Lifetime` Component + `tick_lifetimes` System 自動管理 Entity 生命週期
- 可以測試 Entity 是否在預期時間被清理

---

## 測試覆蓋的三個層次

```
Layer 1: Component 測試（純資料）
    → Health::new(), Lifetime::from_seconds()
    → 不需要 App，直接測試 struct

Layer 2: System 測試（透過 App）
    → apply_velocity, check_collisions
    → 建立最小 App，spawn Entity，跑 update，驗證結果

Layer 3: 整合測試（事件連鎖）
    → ZombieKilledEvent → ScoreEvent → score.kills++
    → 測試多個 System 之間的協作
```

## 為什麼這對生產程式碼很重要

| 傳統 OOP | ECS |
|---|---|
| 測試需要 mock 渲染器、音效、物理 | 只需要 MinimalPlugins |
| 物件之間的耦合讓隔離測試困難 | Component 是純資料，System 是純函式 |
| 重構一個 class 可能破壞所有測試 | 重構一個 System 只影響它自己的測試 |
| CI 需要 GPU 才能跑測試 | CI 只需要 `cargo test` |

**ECS 的可測試性不是附帶的好處 — 它是架構設計的直接結果。** 資料與邏輯分離，自然就能隔離測試。

---

## 執行測試

```bash
# 跑所有測試
cargo test

# 跑特定測試
cargo test test_collision_detection

# 顯示測試輸出
cargo test -- --nocapture
```
