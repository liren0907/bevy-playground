# 04 — 遊戲系統解析：逐一拆解每個 System

本章按照遊戲運行的順序，解析每個 System 的設計邏輯。

---

## 一、玩家系統（PlayerPlugin）

### spawn_player — 生成英雄

**觸發時機**：`OnEnter(AppState::Playing)`

```rust
fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,                                    // 標記：這是玩家
        Health::new(100.0),                        // 100 點血量
        Velocity(Vec2::ZERO),                      // 初始速度為零
        MovementSpeed(300.0),                      // 移動速度
        FireRate::from_seconds(0.15),              // 射擊冷卻 0.15 秒
        Collider { radius: 16.0 },                 // 碰撞半徑
        Sprite::from_color(...),                   // 金色方塊
        Transform::from_translation(Vec3::ZERO),   // 畫面中央
    ));

    // 方向指示器（獨立 Entity）
    commands.spawn((
        DirectionIndicator,
        Sprite::from_color(...),
        Transform::from_xyz(24.0, 0.0, 1.0),
    ));
}
```

**設計重點**：
- 玩家是 Component 的「組合」，不是一個 class
- 方向指示器是獨立 Entity，由 AnimationPlugin 的 `direction_indicator_system` 控制位置

### player_movement — WASD 移動

```rust
fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Velocity, &MovementSpeed), With<Player>>,
) {
    let Ok((mut velocity, speed)) = query.get_single_mut() else { return; };

    let mut direction = Vec2::ZERO;
    if keyboard.pressed(KeyCode::KeyW) { direction.y += 1.0; }
    if keyboard.pressed(KeyCode::KeyS) { direction.y -= 1.0; }
    if keyboard.pressed(KeyCode::KeyA) { direction.x -= 1.0; }
    if keyboard.pressed(KeyCode::KeyD) { direction.x += 1.0; }

    velocity.0 = direction.normalize_or_zero() * speed.0;
}
```

**設計重點**：
- 這個 System 只修改 `Velocity`，不直接移動 Transform
- 實際移動由 `apply_velocity`（GamePlugin）統一處理
- `normalize_or_zero()` 確保斜向移動不會比直線快

### player_shooting — 滑鼠瞄準射擊

```rust
fn player_shooting(
    mut commands: Commands,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Transform, &mut FireRate), With<Player>>,
    window: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform)>,
) { ... }
```

**設計重點**：
- 滑鼠螢幕座標 → 世界座標的轉換：`camera.viewport_to_world_2d()`
- `FireRate` 的 Timer 控制射擊頻率，避免每幀都射
- 子彈是獨立 Entity：`[Projectile, FromPlayer, Damage(10), Velocity, Lifetime, Trail]`
- `Lifetime` 讓子彈 2 秒後自動消失

---

## 二、殭屍系統（ZombiePlugin）

### spawn_zombies — 從邊緣生成殭屍

**核心邏輯**：

```
EnemySpawnTimer 到時間了？
  → 隨機選螢幕邊緣的一個點
  → 根據 wave 數決定殭屍類型
  → 生成殭屍 Entity
  → wave.enemies_remaining += 1
```

三種殭屍的屬性對比：

| 類型 | 出現波次 | 速度 | 血量 | 分數 | 顏色 | 特殊動畫 |
|---|---|---|---|---|---|---|
| Walker | 永遠 | 100 | 20 | 100 | 深綠 | 搖晃 (Wobble) |
| Runner | Wave 2+ | 200 | 10 | 150 | 亮綠 | 拖尾 (Trail) |
| Spitter | Wave 3+ | 60 | 30 | 200 | 紫色 | 搖晃 (Wobble) |

### zombie_chase_ai — 追蹤玩家

```rust
for (transform, mut velocity, speed, zombie_type) in &mut zombies {
    if zombie_type.0 == ZombieKind::Spitter {
        // Spitter 保持距離（>250 才靠近，否則停下）
        ...
        continue;
    }
    // Walker 和 Runner 直接追蹤玩家
    let dir = (player_pos - transform.translation.truncate()).normalize_or_zero();
    velocity.0 = dir * speed.0;
}
```

**設計重點**：
- 同一個 System 處理所有殭屍，用 `ZombieType` 區分行為
- Spitter 有不同的 AI：保持 250 像素距離

### zombie_spitter_fire — 遠程攻擊

Spitter 定期朝玩家方向射出綠色口水（也是一個帶 `FromEnemy` 的 Projectile Entity）。

---

## 三、戰鬥系統（CombatPlugin）

### check_collisions — 碰撞偵測

```rust
fn check_collisions(
    query: Query<(Entity, &Transform, &Collider)>,
    mut ev_collision: EventWriter<CollisionEvent>,
) {
    let mut combinations = query.iter_combinations();
    while let Some([(e_a, t_a, c_a), (e_b, t_b, c_b)]) = combinations.fetch_next() {
        let distance = t_a.translation.truncate().distance(t_b.translation.truncate());
        if distance < c_a.radius + c_b.radius {
            ev_collision.send(CollisionEvent { entity_a: e_a, entity_b: e_b });
        }
    }
}
```

**設計重點**：
- `iter_combinations()` 自動產生所有不重複的配對
- 只發送 `CollisionEvent`，不處理碰撞後果
- 後續由專門的 handler 決定該怎麼做

### 碰撞處理的分工

```
CollisionEvent
  → handle_projectile_enemy_collision  → 玩家子彈打中殭屍
  → handle_projectile_player_collision → 殭屍口水打中玩家
  → handle_player_enemy_collision      → 殭屍碰到玩家（接觸傷害）
  → handle_power_up_collision          → 玩家撿到道具
```

每個 handler 用不同的 Query Filter 判斷碰撞雙方是誰：

```rust
// 這個 handler 只處理「有 FromPlayer 的 Projectile」碰到「Enemy」的情況
projectiles: Query<(Entity, &Damage), (With<Projectile>, With<FromPlayer>)>,
enemies: Query<(Entity, &mut Health, &ScoreValue, &Transform), With<Enemy>>,
```

### 事件連鎖

```
子彈碰到殭屍
  → 殭屍血量 -= 傷害
  → 血量 <= 0？
    → despawn 殭屍
    → 發送 ZombieKilledEvent
      → apply_score_events:
        → score.kills += 1
        → 發送 ScoreEvent → UI 更新分數
        → 發送 SpawnExplosionEvent → 碎片爆炸
        → wave.enemies_remaining -= 1
      → spawn_power_ups_on_kill:
        → 20% 機率掉道具
```

---

## 四、UI 系統（UIPlugin）

### State 驅動的 UI 生命週期

```rust
app
    .add_systems(OnEnter(AppState::Menu), setup_menu)
    .add_systems(OnExit(AppState::Menu), cleanup::<MenuRoot>)
    .add_systems(OnEnter(AppState::Playing), setup_hud)
    .add_systems(OnExit(AppState::Playing), cleanup::<HudRoot>)
    .add_systems(OnEnter(AppState::GameOver), setup_game_over)
    .add_systems(OnExit(AppState::GameOver), cleanup::<GameOverRoot>)
```

**模式**：進入狀態 → setup → 離開狀態 → cleanup

### 通用 cleanup 系統

```rust
fn cleanup<T: Component>(mut commands: Commands, query: Query<Entity, With<T>>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}
```

一個泛型函式處理所有 UI 清理，`cleanup::<MenuRoot>` / `cleanup::<HudRoot>` 等。

### update_health_display — Changed Filter 的實戰

```rust
fn update_health_display(
    player: Query<&Health, (With<Player>, Changed<Health>)>,  // ← 只在血量變化時觸發
    mut health_bar: Query<&mut Node, With<HealthBar>>,
) {
    let Ok(health) = player.get_single() else { return; };
    let Ok(mut node) = health_bar.get_single_mut() else { return; };

    let pct = (health.current / health.max * 100.0).clamp(0.0, 100.0);
    node.width = Val::Percent(pct);
}
```

`Changed<Health>` 確保只有血量真正改變時才更新 UI，而不是每幀都重算。

---

## 下一章

[05 — 視覺打磨](05-visual-polish.md) — 用 ECS 實作動畫效果
