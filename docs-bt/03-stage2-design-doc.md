# 03 — 階段 2:BT-ECS 介面設計文件

## 為什麼要這個階段

> 「在動手之前先想清楚,可以省下幾週的撞牆時間。」

階段 1 你寫的 BT 是「自閉」的 — 它只跟自己的 Blackboard 講話,不知道外面有 ECS 世界。階段 3 你要把它接到 Bevy 上,中間的「介面」要怎麼設計,有非常多選擇,而且**選錯會讓整個專案結構崩潰**。

這個階段**不寫任何 code**,只寫一份 markdown 設計文件。輸出存在 `bt-learning/docs/bt-ecs-design.md`(或你想放哪裡都好)。

## 這個階段的時間預算

**1-2 天**。如果寫超過 3 天,代表你陷入分析癱瘓 — 強迫自己做決定,進入階段 3。實作中發現決定錯了再回來改,這是正常的。

## 設計文件的目錄(模板)

把這份模板複製成你的設計文件,逐一填寫。

```markdown
# BT-ECS 介面設計決策

## 1. 問題定義
> 我要做什麼?

[一段話描述你要解決的問題,例如:「我要讓 Bevy 裡的多個敵人 entity 各自跑一棵 BT,
BT 要能讀取 entity 自己的 Transform、Health、以及全域的玩家位置,並能修改 entity 的 Velocity。」]

## 2. 限制與目標
- 必須支援多個 agent 各自跑自己的樹
- 必須能在 BT 裡讀寫 ECS component
- 必須能 debug(看到目前在跑哪個節點)
- 不需要支援(這次不做):資料驅動載入、熱重載、跨執行緒並行

## 3. 候選方案

### 方案 A:整棵 BT 塞進一個 Component
[詳細描述]

優點:
- ...

缺點:
- ...

### 方案 B:BT 節點拆成多個 Component(big-brain 風格)
[...]

### 方案 C:每個 BT 節點是一個 Entity
[...]

### 方案 D:BT 是 plain Rust struct,ECS 只負責驅動
[...]

## 4. 評估矩陣

| 維度 | 方案 A | 方案 B | 方案 C | 方案 D |
|---|---|---|---|---|
| 實作難度 | | | | |
| ECS 純度 | | | | |
| Debug 容易度 | | | | |
| 學習價值 | | | | |
| 跟現有 bt_core 的整合 | | | | |
| 並行潛力 | | | | |
| 跟 Zombie Survivor 整合難度 | | | | |

## 5. 決策
我選 [方案 X],理由:[...]

## 6. 預測會遇到的問題
[列 5-10 個你預測會撞到的坑]

## 7. 驗證計畫
階段 3 結束後回來填:
- 預測命中了哪幾個?
- 沒預測到的是什麼?
- 這個方案到底適合不適合?
```

## 需要回答的核心設計問題

這幾題你必須在文件裡明確回答(不能說「之後再決定」):

### Q1: BT 的「節點型態」是什麼?

選項:
- **(a)** `Box<dyn BtNode>` — trait object,動態 dispatch
- **(b)** `enum BtNode { Sequence(...), Selector(...), Action(...) }` — 靜態 dispatch
- **(c)** Index-based,節點存在 `Vec<NodeData>` 裡,parent/child 用 index 引用

**思考要點**:
- 動態 dispatch 容易擴充,但 cache 不友好
- enum 效能好,但加新節點要改 enum 定義
- Index-based 是 ECS 友善的,但寫起來繞

### Q2: BT tick 時怎麼存取 Bevy World?

選項:
- **(a)** Tick 之前先把需要的資料複製進 Blackboard,Action 只讀 Blackboard,tick 完再寫回
- **(b)** 把 `&mut World` 直接傳進 tick(強大但難)
- **(c)** Action 不直接動 entity,只設定「意圖 component」,真正的動作由獨立 system 執行
- **(d)** 用 `SystemParam` 把所需的 Query 包起來傳進去

**思考要點**:
- 選 (a) 要決定「需要的資料」是誰決定的、什麼時候複製
- 選 (b) 要面對 borrow checker 跟 BT trait 的 object safety 問題
- 選 (c) 是最 ECS 純粹的做法,但會把邏輯拆得很散
- 選 (d) 是 Bevy 慣用的方式,但跟 BT 的「樹」結構整合有挑戰

### Q3: 多個 agent 怎麼共用 BT 定義?

選項:
- **(a)** 每個 agent 各自 clone 一棵樹(簡單,但記憶體浪費 + 樹有狀態,clone 要小心)
- **(b)** 樹的「結構」是共享的(`Arc<Tree>`),「狀態」(cursor、blackboard)是 per-agent 的
- **(c)** 樹的結構直接 hardcode 在 system 裡,沒有「BT 物件」這個東西

**思考要點**:
- BT 教材大多假設 (b),但實作起來最難
- (a) 對學習階段足夠,但你會在 Zombie Survivor 階段撞到記憶體問題
- (c) 是最 ECS 風格,但失去 BT 的「資料化決策」優勢

### Q4: Blackboard 是 per-agent 還是 global?

選項:
- **(a)** Per-agent:每個 entity 有自己的 Blackboard component
- **(b)** Global:Bevy resource,所有 agent 共用
- **(c)** 兩層:per-agent 的 local + global 的 shared

**思考要點**:
- 大部分情況 (a) 是對的
- (b) 只在「全隊共享情報」時有用
- (c) 是最完整的,但對學習階段 overkill

### Q5: BT 怎麼被驅動?(誰呼叫 tick)

選項:
- **(a)** 一個 system `tick_behavior_trees`,query 所有有 `BtAgent` component 的 entity,逐個 tick
- **(b)** 多個 system,每個負責一種 BT(WalkerBt、SpitterBt)
- **(c)** BT 自己變成一個 schedule,系統都註冊進去

**思考要點**:
- (a) 是最直觀的
- (b) 失去「BT 是資料」的優勢
- (c) 太瘋狂,不要

## 設計文件的必填項

寫完文件,確認**有**這幾段:

- [ ] 至少 3 個候選方案的詳細描述
- [ ] 每個方案的優缺點各 ≥3 點
- [ ] 一個比較矩陣
- [ ] 明確的決策(不能模糊)
- [ ] 至少 5 個預測會遇到的問題
- [ ] 一個「**我為什麼不選方案 X**」的段落(刻意寫被淘汰方案的理由)

## 一個容易犯的錯

**不要在這個階段查太多別人的實作**(big-brain、bevy_behave 的原始碼)。

可以掃過 README 看大概形狀,但不要鑽進去看細節。原因:
- 你會被「最佳實踐」綁住,失去自己思考的機會
- 別人的方案是為了他的需求設計的,不是為了你學習
- 等你階段 3 撞了牆再回來看,會看懂十倍

「**先犯錯,再讀答案**」的學習效率比「**先讀答案,再犯錯**」高很多。

## 接下來

設計文件寫完(且做出明確決定後),進入 [04-stage3-bevy-mini.md](04-stage3-bevy-mini.md)。
