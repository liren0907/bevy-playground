# 05 — 視覺打磨：用 ECS 實作動畫系統

本章展示如何用純 ECS 模式實作各種視覺動畫效果，不需要任何外部素材。

---

## AnimationPlugin 總覽

```rust
// src/plugins/animation.rs
pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                wobble_system,               // 殭屍搖晃
                trail_system,                // 移動拖尾
                fade_out_system,             // 透明度淡出
                floating_system,             // 道具浮動
                direction_indicator_system,  // 玩家方向指示器
            )
                .run_if(in_state(AppState::Playing)),
        );
    }
}
```

所有動畫都遵循同一個 ECS 模式：**Component 儲存參數 → System 每幀更新 Transform/Sprite**。

---

## 1. 殭屍搖晃（Wobble）

### Component

```rust
#[derive(Component)]
pub struct WobbleAnimation {
    pub speed: f32,      // 搖晃速度
    pub amplitude: f32,  // 搖晃幅度（弧度）
    pub offset: f32,     // 起始偏移（避免所有殭屍同步搖）
}
```

### System

```rust
fn wobble_system(time: Res<Time>, mut query: Query<(&mut Transform, &WobbleAnimation)>) {
    let elapsed = time.elapsed_secs();
    for (mut transform, wobble) in &mut query {
        let angle = (elapsed * wobble.speed + wobble.offset).sin() * wobble.amplitude;
        transform.rotation = Quat::from_rotation_z(angle);
    }
}
```

### 附加方式

```rust
// src/plugins/zombie.rs — 生成殭屍時
match kind {
    ZombieKind::Walker | ZombieKind::Spitter => {
        zombie.insert(WobbleAnimation {
            speed: 5.0,
            amplitude: 0.15,
            offset: rng.gen::<f32>() * TAU,  // 隨機偏移
        });
    }
    ...
}
```

### 重點

- `offset` 用隨機值 → 每隻殭屍的搖晃節奏不同，視覺更自然
- `sin()` 產生 -1 到 1 之間的平滑震盪
- 只修改 `rotation.z`（2D 旋轉軸），不影響位移

---

## 2. 移動拖尾（Trail）

### Component

```rust
#[derive(Component)]
pub struct Trail {
    pub interval: Timer,  // 多久產生一個拖尾粒子
    pub color: Color,     // 拖尾顏色
    pub size: f32,        // 拖尾粒子大小
}

#[derive(Component)]
pub struct TrailParticle;  // 標記：這是拖尾粒子

#[derive(Component)]
pub struct FadeOut {
    pub rate: f32,  // 每秒減少的 alpha 值
}
```

### System

```rust
fn trail_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(&Transform, &mut Trail)>,
) {
    for (transform, mut trail) in &mut query {
        trail.interval.tick(time.delta());
        if trail.interval.just_finished() {
            commands.spawn((
                TrailParticle,
                FadeOut { rate: 3.0 },
                Lifetime::from_seconds(0.3),
                Sprite::from_color(trail.color.with_alpha(0.5), Vec2::splat(trail.size)),
                Transform::from_translation(transform.translation),
            ));
        }
    }
}
```

### 生命週期

```
Trail Component（附在 Runner/子彈上）
  → 每 0.03~0.05 秒 spawn 一個 TrailParticle
  → TrailParticle 帶有 FadeOut + Lifetime
  → fade_out_system 每幀降低 alpha
  → tick_lifetimes 在 0.3 秒後 despawn
```

### 重點

- Trail 本身不會消失（它附在殭屍/子彈上，跟著宿主一起 despawn）
- TrailParticle 是獨立 Entity，有自己的生命週期
- `FadeOut` 是**通用 Component** — 不只拖尾用，爆炸碎片也用

---

## 3. 淡出系統（FadeOut）

```rust
fn fade_out_system(time: Res<Time>, mut query: Query<(&mut Sprite, &FadeOut)>) {
    for (mut sprite, fade) in &mut query {
        let current_alpha = sprite.color.alpha();
        let new_alpha = (current_alpha - fade.rate * time.delta_secs()).max(0.0);
        sprite.color = sprite.color.with_alpha(new_alpha);
    }
}
```

這是一個**通用系統**，任何帶 `FadeOut` Component 的 Entity 都會逐幀變透明。

使用者：
- 拖尾粒子（rate: 3.0 → 快速淡出）
- 爆炸碎片（rate: 2.5 → 稍慢）

---

## 4. 碎片爆炸（Particle Explosion）

取代舊的單一放大方塊，改為多個碎片飛散：

```rust
fn spawn_explosion_effect(
    mut commands: Commands,
    mut ev_explosion: EventReader<SpawnExplosionEvent>,
) {
    let colors = [red, orange, yellow];  // 隨機顏色

    for event in ev_explosion.read() {
        let particle_count = rng.gen_range(6..=8);
        for i in 0..particle_count {
            let angle = (i as f32 / count as f32) * TAU + random_offset;
            let dir = Vec2::new(angle.cos(), angle.sin());

            commands.spawn((
                Velocity(dir * random_speed),   // 往外飛
                Lifetime::from_seconds(0.4),    // 0.4 秒消失
                FadeOut { rate: 2.5 },          // 同時淡出
                Sprite::from_color(random_color, Vec2::splat(random_size)),
                Transform::from_translation(event.position.extend(1.0)),
            ));
        }
    }
}
```

### 重點

- 碎片不需要自己的 System — 它們重用 `apply_velocity`（移動）、`fade_out_system`（淡出）、`tick_lifetimes`（清理）
- **這就是 ECS 組合的威力** — 三個已有的 System 自動處理新的 Entity 類型

---

## 5. 道具浮動（Floating）

```rust
fn floating_system(time: Res<Time>, mut query: Query<(&mut Transform, &FloatingAnimation)>) {
    let elapsed = time.elapsed_secs();
    for (mut transform, float) in &mut query {
        // 上下浮動
        transform.translation.y = float.base_y + (elapsed * float.speed).sin() * float.amplitude;
        // 脈動縮放
        let scale = 1.0 + (elapsed * float.speed * 1.5).sin() * 0.1;
        transform.scale = Vec3::splat(scale);
    }
}
```

道具生成時附加 `FloatingAnimation { base_y, speed: 3.0, amplitude: 5.0 }`。

---

## 6. 方向指示器

```rust
fn direction_indicator_system(
    window: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform)>,
    player: Query<&Transform, (With<Player>, Without<DirectionIndicator>)>,
    mut indicator: Query<&mut Transform, (With<DirectionIndicator>, Without<Player>)>,
) {
    // 計算滑鼠方向 → 指示器繞玩家旋轉
    let dir = (cursor_pos - player_pos).normalize_or_zero();
    ind_transform.translation = (player_pos + dir * 24.0).extend(1.0);
    ind_transform.rotation = Quat::from_rotation_z(angle);
}
```

### 重點

- 注意 Query 的 `Without<>` Filter — 避免 player 和 indicator 的 Transform 查詢衝突
- 這是 Bevy 的 **query conflict resolution**：同一 Component 不能同時被兩個 Query 可變借用

---

## 7. 背景點綴

```rust
fn spawn_background(mut commands: Commands, window: Query<&Window>) {
    for _ in 0..60 {
        commands.spawn((
            Background,
            Sprite::from_color(dark_gray, Vec2::splat(random_size)),
            Transform::from_xyz(random_x, random_y, -1.0),  // z = -1 → 在所有東西後面
        ));
    }
}
```

60 個隨機散佈的灰色小點，營造地面碎屑的感覺。`z = -1.0` 確保它們在所有遊戲物件後面。

---

## 設計模式總結

本專案的動畫系統展示了幾個關鍵的 ECS 設計模式：

### 1. Component 即配置

```
WobbleAnimation { speed, amplitude, offset }
```

Component 本身就是動畫的「設定檔」。不同的值產生不同的效果，System 不需要知道是誰。

### 2. 通用 System

`fade_out_system` 和 `apply_velocity` 處理所有帶對應 Component 的 Entity，不管它是什麼。

### 3. Entity 作為粒子

拖尾、爆炸碎片都是短命的 Entity。`Lifetime` + `FadeOut` + `Velocity` 的組合就能表現各種粒子效果。

### 4. 組合勝過繼承

爆炸碎片不需要任何特殊的 System：
- `Velocity` → 被 `apply_velocity` 移動
- `FadeOut` → 被 `fade_out_system` 淡出
- `Lifetime` → 被 `tick_lifetimes` 清理

**三行 Component 宣告，零行新邏輯。** 這就是 ECS 的威力。
