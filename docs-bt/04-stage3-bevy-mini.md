# 04 — 階段 3:極簡 Bevy demo 驗證設計

## 為什麼要這個階段

> 「設計文件寫得再漂亮也是紙上談兵,要跑起來才知道對不對。」

階段 2 你做了一個方案決定。階段 3 的任務是**用最小的 Bevy 環境驗證它能不能跑**。

關鍵字是 **「最小」**。不要做遊戲,做驗證。

## 階段目標

開一個全新的 Bevy 專案 `bt-bevy-demo`(或當作 workspace 內的另一個 crate),裡面只有:
- 一個藍色方塊(玩家,WASD 控制)
- 一隻紅色方塊(敵人,跑 BT)
- 沒有戰鬥、沒有血量、沒有 UI、沒有音效

**敵人 BT**:
```
Selector
├── Sequence:
│   ├── CanSeePlayer (距離 < 200)
│   └── ChasePlayer
└── Patrol (在固定路線上來回)
```

驗收標準:
- 玩家走進敵人視野時,敵人會追過來
- 玩家走出視野後,敵人會回去巡邏
- 敵人頭上有 debug 文字顯示「目前在跑哪個節點」

就這樣。**不要加更多功能**。

## 為什麼不直接在 Zombie Survivor 上做

三個原因:
1. **變數隔離**:Zombie Survivor 有 6 個 plugin 同時在跑,出問題你會搞不清是哪裡爆
2. **重構成本**:你還在驗證設計,如果發現方案要大改,在小 demo 裡改 10 分鐘,在 Zombie Survivor 裡改 2 小時
3. **心理負擔**:小 demo 可以隨便砍掉重練,大專案會讓你不敢動

## 階段拆解

### Sub-stage 3.1:把 bt_core 接進 Bevy(半天)

- [ ] 新建 `bt-bevy-demo` crate(或 workspace member)
- [ ] `Cargo.toml` 加 `bevy = "0.15"` 跟 `bt_core = { path = "..." }`
- [ ] 寫一個最簡 `main.rs`:Camera + 一個會動的方塊
- [ ] 確認可以 build & run

### Sub-stage 3.2:第一個 BtAgent component(半天)

依照你階段 2 的設計文件,實作 BT 怎麼住在 Bevy 裡。

- [ ] 定義 `BtAgent` component(或你選的方案的對應結構)
- [ ] 寫一個 `tick_behavior_trees` system
- [ ] 在敵人 entity 上掛一個**最簡單的 BT**(例如只有一個 `AlwaysSuccess`)
- [ ] 確認 system 真的有 tick(用 `info!` 印出來看)

**這一步看起來很簡單,但通常會撞到階段 2 沒想到的問題**。撞到了就更新設計文件,記下「預測 vs 實際」的落差。

### Sub-stage 3.3:讓 BT 能讀寫 entity(1 天)

這是最關鍵的一步,也是 BT-ECS 介面設計的試金石。

- [ ] 實作一個 `MoveToward` action,讓敵人朝某個目標移動
- [ ] 試著讓這個 action 改變 entity 的 `Transform`(用你階段 2 設計的方法)
- [ ] 在敵人身上掛一棵 `Sequence([SetTargetToPlayer, MoveToward])`
- [ ] 確認敵人真的會追玩家

**這一步可能會痛**。如果你選了「BT 直接拿 World」的方案,你會撞到 borrow checker;如果你選了「Blackboard 中介」的方案,你會撞到「誰負責同步資料」的問題。

**痛是好事**。痛代表你正在學東西。在 design journal 寫下細節。

### Sub-stage 3.4:Selector + 條件節點(半天)

- [ ] 實作 `CanSeePlayer` condition
- [ ] 把 BT 改成 `Selector([Sequence([CanSeePlayer, ChasePlayer]), Patrol])`
- [ ] 測試:玩家走遠時敵人會自動切回 Patrol
- [ ] 測試:玩家走近時敵人會切到 Chase

### Sub-stage 3.5:Debug 視覺化(半天)

這一步看起來是「裝飾」,但對學習極其重要 — 你要能**眼睛看到 BT 在做什麼**。

- [ ] 在敵人頭上加一個 Text(2D 或 UI),顯示「current node」
- [ ] BT tick 後把當前節點 ID 寫進 component
- [ ] Text system 讀 component 更新顯示
- [ ] (進階)用顏色表示 Status:Running 黃、Success 綠、Failure 紅

### Sub-stage 3.6:第二隻敵人(半天)

- [ ] 在場景裡加第二隻敵人
- [ ] 讓兩隻**各自獨立跑 BT**
- [ ] 驗證:它們的 Blackboard 不會互相污染

如果這一步撞到「兩隻敵人狀態互相干擾」的 bug — 那你的階段 2 設計有問題,**回去改設計文件**,不要硬補 bug。

## 完成定義

階段 3 算完成的條件:

- [ ] 兩隻敵人在場景裡各自跑 BT,行為獨立
- [ ] 玩家進入視野 → 敵人追擊;走出視野 → 回去巡邏
- [ ] 敵人頭上能看到當前節點名稱
- [ ] 設計文件更新了「實際遇到的問題」一節
- [ ] Design journal 至少新增 3 篇(Sub-stage 3.3、3.5、3.6 之後各一篇)

## 預期會撞到的問題

這份預測等做完後對照:

1. **`&mut Commands` vs `&mut World` 的選擇**:你會發現某些 BT action 想 spawn entity(例如「呼叫援軍」),但 commands queue 跟 BT tick 的時序很微妙
2. **System 順序**:`tick_behavior_trees` 跟 `apply_velocity` 誰先跑?順序錯了會慢一 frame
3. **Change detection 失效**:你以為 BT 改了 component,結果 `Changed<T>` 沒抓到,因為改的方式繞過了 mutation
4. **Blackboard 的 hot data**:每 frame 把玩家位置同步進每個 agent 的 blackboard,在 1000 個敵人時會變熱點
5. **Trait object 跟 Component 的衝突**:`Box<dyn BtNode>` 不滿足 `Send + Sync` 的話會無法當 Component(Bevy 要求)

## 接下來

完成階段 3 後,進入 [05-stage4-zombie-refactor.md](05-stage4-zombie-refactor.md)。

**檢查點**:在進入階段 4 之前,問自己一個問題 —

> 「如果現在叫我跟另一個工程師講解我的 BT-ECS 介面,我能在 5 分鐘內畫白板講清楚嗎?」

如果答案是「不行」,代表你還沒真正理解自己寫的東西。回頭看 code,寫一篇 design journal 把它總結出來。
