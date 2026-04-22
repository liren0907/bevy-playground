# 02 — 階段 1:純 Rust 實作 BT 核心

## 為什麼要這個階段

> 「不是為了避開 Bevy,是為了之後在 Bevy 裡撞牆時,知道牆是 BT 的牆還是 ECS 的牆。」

把 BT 在純 Rust 環境裡實作一遍,你會得到三樣東西:
1. 對 BT 執行模型的肌肉記憶(尤其是 Running 狀態)
2. 一個可以之後 reuse 的 `bt_core` crate
3. 一份「我以為的 BT」跟「實際的 BT」之間的落差清單

## 階段目標

寫出一個獨立的 Rust crate `bt_core`,內容:
- `Status` enum
- `BtNode` trait
- 至少實作 `Sequence`、`Selector`、`Inverter`、`Action`、`Condition`
- 一個極簡 `Blackboard`
- 一份能跑的「假機器人模擬」(純文字輸出)
- **完整 unit test 覆蓋**(不寫 test 不算數)

**這個 crate 完全不依賴 Bevy,連 `bevy` 的字眼都不會出現**。

## 不做什麼

- 不做 Parallel 節點(留給後面)
- 不做資料驅動載入(只在 Rust code 裡建樹)
- 不做視覺化
- 不做執行緒安全(`Send + Sync` 之後再說)
- 不追求效能,先求對

## 開發環境

新開一個 cargo workspace,跟現有的 `bevy-playground` 平行:

```
~/Desktop/
├── bevy-playground/        # 現有專案
└── bt-learning/            # 新專案
    ├── Cargo.toml          # workspace
    └── crates/
        └── bt_core/
            ├── Cargo.toml
            └── src/
                └── lib.rs
```

或者你也可以放在 bevy-playground 內當 workspace member,看你習慣。

**Cargo.toml 應該極簡**:
```toml
[package]
name = "bt_core"
version = "0.1.0"
edition = "2024"

[dependencies]
# 故意空著!不要加任何依賴。
```

對,連 `rand` 都先不要。任何外部依賴都會分散你的注意力。

## API 草稿(不要照抄,當參考)

這只是讓你有個起點,不是答案。你應該自己寫一遍,寫完再來對照看自己選了什麼不同的設計。

```rust
// status.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Success,
    Failure,
    Running,
}

// node.rs
pub trait BtNode {
    fn tick(&mut self, ctx: &mut Context) -> Status;
    fn reset(&mut self) {}  // 重置內部狀態(用在被中斷時)
}

// context.rs — 傳給每個節點的「世界資訊」
pub struct Context {
    pub blackboard: Blackboard,
    pub delta_time: f32,
}

// blackboard.rs
pub struct Blackboard { /* 你決定怎麼存 */ }
```

關鍵設計問題(這些是你在動手前要思考的,不是抄答案):

1. **`tick` 的簽名要不要傳 `Context`?** 不傳的話,Action 怎麼知道時間流逝?傳的話,Context 裡要放什麼?
2. **`Blackboard` 用 `HashMap<String, Box<dyn Any>>` 還是用泛型 `Blackboard<T>`?** 各有什麼代價?
3. **`Sequence` 的子節點用 `Vec<Box<dyn BtNode>>` 還是用 `enum`?** dyn trait 跟 enum 在 Rust 裡是個經典 trade-off
4. **節點需不需要 ID?** debug 跟視覺化會用到,但會增加複雜度

**寫之前花 30 分鐘想這四題**,在 `06-design-journal.md` 寫下你的選擇跟理由。寫完才開始 coding。

## 任務清單(細分到「一坐下能做完一條」的粒度)

### Day 1:骨架與最簡單的 leaf

- [ ] 建立 `bt-learning` workspace
- [ ] 建立 `bt_core` crate
- [ ] 定義 `Status` enum
- [ ] 定義 `BtNode` trait(先不傳 Context,簽名是 `fn tick(&mut self) -> Status`)
- [ ] 實作 `AlwaysSuccess`、`AlwaysFailure` 兩個測試用節點
- [ ] 寫 unit test 確認它們行為對
- [ ] 實作 `CountToN`:前 n-1 次 tick 回 Running,第 n 次回 Success
- [ ] 寫 unit test 確認 `CountToN(3)` 的行為(tick 三次才 Success)

**Day 1 的反思**:寫完之後問自己 — 我為什麼覺得 `CountToN` 這個東西很重要?(提示:它是第一個有狀態的節點,模擬「動作需要時間完成」)

### Day 2:Sequence 與「記憶」

- [ ] 實作 `Sequence`,內部存 `children: Vec<Box<dyn BtNode>>` 跟 `current: usize`
- [ ] 寫 test:`Sequence([AlwaysSuccess, AlwaysSuccess])` → Success
- [ ] 寫 test:`Sequence([AlwaysSuccess, AlwaysFailure])` → Failure
- [ ] **關鍵 test**:`Sequence([CountToN(3), AlwaysSuccess])`,連續 tick 4 次,確認狀態變化是 `Running, Running, Running, Success`
- [ ] **關鍵 test**:`Sequence([CountToN(3), CountToN(2)])`,連續 tick,確認總共要 5 次才 Success
- [ ] Sequence 完成後或失敗後要 reset 內部 cursor,寫 test 驗證重新 tick 會從頭開始

**Day 2 的反思**:你的 `Sequence` 是怎麼記憶 cursor 的?如果現在叫你改成「無記憶版本」(每次都從頭跑),你會發現什麼事情壞掉?

### Day 3:Selector + Inverter

- [ ] 實作 `Selector`(類比 Sequence,但邏輯反過來)
- [ ] 寫對應的 test
- [ ] 實作 `Inverter`:包一個子節點,翻轉 Success/Failure(Running 不變)
- [ ] 寫 test:`Inverter(AlwaysSuccess)` → Failure
- [ ] 寫 test:`Inverter(CountToN(3))` 連續 tick 的狀態變化

**Day 3 的反思**:Inverter 為什麼不翻轉 Running?如果翻轉了會發生什麼事?

### Day 4:Blackboard + Context

- [ ] 重新設計 `BtNode::tick` 簽名,加入 `&mut Context`
- [ ] 把所有現有節點改成新簽名(先讓 test pass)
- [ ] 設計 `Blackboard` — 自己決定用 HashMap 還是強型別,在 journal 寫下原因
- [ ] 實作一個 `SetBlackboard<T>` action 跟一個 `CheckBlackboard<T>` condition
- [ ] 寫 test:設值 → 檢查值

**Day 4 的反思**:你的 Blackboard 設計如果要支援多種型別(f32、Vec2、String),你怎麼處理?有沒有後悔當初的選擇?

### Day 5:第一個「假 agent」

寫一個 `examples/fake_robot.rs`,模擬一個機器人:
- 機器人有 `position: f32` 跟 `target: f32`
- BT 是:`Sequence([HasTarget, MoveToTarget, ClearTarget])`
- `MoveToTarget` 每 tick 把 position 朝 target 移動 0.1,到了就 Success
- 主迴圈每 100ms tick 一次,印出狀態

**目標**:看到一個會「執行多 frame 動作」的 agent 在文字輸出裡跑起來。

**這一步沒寫出來,不要進階段 2**。這是 BT 的精髓 demo。

### Day 6:更複雜的情境 — 巡邏 + 追擊

寫一個更接近遊戲 AI 的例子:
```
Selector
├── Sequence:
│   ├── CanSeeEnemy        (Condition)
│   ├── ChaseEnemy         (Action,Running 多 frame)
│   └── AttackEnemy        (Action)
└── PatrolRoute            (Action,Running 持續)
```

- 在 Blackboard 放假的 enemy_pos 跟 self_pos
- `CanSeeEnemy` 檢查距離
- 主迴圈跑 50 frame,中途修改 enemy_pos 模擬敵人移動
- 觀察 BT 自動切換行為

**Day 6 的反思**:如果敵人突然消失(把 enemy_pos 設成 None),你的 BT 會怎麼反應?符合預期嗎?

### Day 7:整理、文件、收尾

- [ ] 整理 code,把 trait 跟實作分檔
- [ ] 寫一份 `bt_core/README.md`,簡述設計
- [ ] 確認所有 test 通過
- [ ] 在 `06-design-journal.md` 寫一篇「階段 1 總結」,內容:
  - 我學到什麼是我之前沒想到的?
  - 我哪個設計決定後悔了?為什麼?
  - 如果重來一次,我會怎麼做?
  - 進入階段 2 之前,我對 BT 還有什麼不確定?

## 完成定義(Definition of Done)

階段 1 算完成的條件,**全部**符合:

- [ ] `cargo test` 全綠
- [ ] `examples/fake_robot.rs` 跟 `examples/patrol_chase.rs` 都能跑
- [ ] `bt_core` 不依賴任何外部 crate(包括 rand)
- [ ] 設計日誌至少有 3 篇(Day 1、Day 4、Day 7 的反思)
- [ ] 你能不看程式碼,口頭講出 Sequence 的執行流程

**如果有任何一條沒做到,不要進階段 2**。趕進度只會讓你在後面更痛。

## 預期會踩到的坑(預測,之後驗證)

把這份預測留著,做完之後回來對照:

1. **Box<dyn BtNode> 的 trait object 限制**:你大概會發現某些方法不能加,因為破壞 object safety
2. **借用檢查**:`Sequence` 裡的 `for child in &mut self.children` 配上需要傳 `&mut self.context` 給 child,可能會打架
3. **Reset 的時機**:你會發現「什麼時候該 reset 子節點的內部狀態」比想像中難
4. **泛型 vs dyn 的選擇後悔**:大概在 Day 4 加 Blackboard 時會浮現
5. **測試一個「Running 狀態的節點」** 比測試純函式難,你會發現需要某種 `MockClock` 或 `tick_n_times` helper

之後驗證:這 5 個預測,實際發生了幾個?有沒有沒預測到的?

## 接下來

完成階段 1 後,進入 [03-stage2-design-doc.md](03-stage2-design-doc.md)。

**重要**:不要直接跳到階段 3 寫 Bevy code。階段 2 是「在白板上想清楚」的階段,跳過這步你會在 Bevy 裡迷路。
