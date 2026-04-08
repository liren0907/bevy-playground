# 01 — 導論：Zombie Survivor 與 Bevy ECS

## 這個專案是什麼？

**Zombie Survivor** 是一個用 Rust + Bevy 引擎開發的 2D 殭屍生存射擊遊戲。它的目的不只是一個遊戲，而是一個 **ECS（Entity-Component-System）架構的完整教學範例**。

透過這個專案，你可以學到：

- ECS 架構的核心思維和設計理念
- Bevy 引擎的實際使用方式
- 如何用資料驅動（Data-Driven）的方式設計遊戲

## 什麼是 ECS？

傳統的 OOP 遊戲設計會這樣想：

```
class Zombie extends Enemy {
    position: Vec2
    health: f32
    fn update() { ... }
    fn render() { ... }
}
```

ECS 把這個概念完全拆開：

| 概念 | 說明 | 類比 |
|---|---|---|
| **Entity** | 一個 ID，不帶任何資料 | 資料庫的一行（row） |
| **Component** | 純資料，附加在 Entity 上 | 資料庫的欄位（column） |
| **System** | 純邏輯，查詢並操作 Component | 資料庫的 query + stored procedure |

```
Entity #42 = [Enemy] + [Health(20)] + [Velocity(0,0)] + [ZombieType(Walker)]
Entity #43 = [Player] + [Health(100)] + [Velocity(0,0)] + [MovementSpeed(300)]
```

## 為什麼用 ECS？

1. **效能** — Component 在記憶體中是連續排列的，CPU cache 友好
2. **彈性** — 不需要繼承，任意組合 Component 就能創造新行為
3. **解耦** — System 之間互相獨立，容易並行化和維護
4. **可測試** — 每個 System 都是純函式，輸入輸出明確

## 遊戲概述

```
┌─────────────────────────────────────────┐
│              ZOMBIE SURVIVOR            │
│                                         │
│   背景小點（地面碎屑）                    │
│                                         │
│      ●→  ← Runner（亮綠，有拖尾）        │
│                                         │
│           ■ ← Walker（深綠，搖晃）       │
│                                         │
│      ◆ ← 道具（浮動 + 脈動）            │
│                                         │
│           ██ ← 英雄（金色 + 方向指示器）  │
│           ·→ ← 子彈（有拖尾）            │
│                                         │
│      ▲ ← Spitter（紫色，遠程吐口水）     │
│                                         │
│  Score: 1200  Kills: 15  Wave: 3        │
│  ████████░░ ← 血量條                    │
└─────────────────────────────────────────┘
```

- **WASD / 方向鍵** 移動英雄
- **滑鼠左鍵 / 空白鍵** 朝滑鼠方向射擊
- 殭屍從四面八方湧來，分三種類型
- 擊殺殭屍賺積分，有機會掉道具
- 波次遞增，難度越來越高
- 生命值歸零 → Game Over

## 技術棧

| 項目 | 版本 |
|---|---|
| Rust | 2024 Edition |
| Bevy | 0.15.x |
| rand | 0.8 |

零外部素材，所有視覺效果都是程式產生的。

## 接下來

- [02 — ECS 核心概念](02-ecs-concepts.md) — Component、System、Resource、Event 的詳細解說
- [03 — 專案架構](03-architecture.md) — Plugin 設計與檔案結構
- [04 — 遊戲系統解析](04-gameplay-systems.md) — 逐一解析每個 System
- [05 — 視覺打磨](05-visual-polish.md) — 動畫系統的 ECS 實作
