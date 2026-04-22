# 01 — Behavior Tree 觀念整理

> 這份文件是「**進入階段 1 之前的閱讀材料**」。讀完之後你應該對 BT 的執行模型有基本概念,但還不需要會寫 — 寫的部分留給階段 1。

## BT 的歷史與背景

Behavior Tree 起源於 2004 年 Halo 2 的 AI 系統,設計目的是要解決 FSM(Finite State Machine)在複雜 AI 上的問題:狀態之間的 transition 太多,變成一坨沒人看得懂的義大利麵。

之後 Unreal Engine 把 BT 內建,加上 Blackboard 跟 Service 的概念,變成現代遊戲 AI 的事實標準。機器人領域也採用了(ROS 的 BehaviorTree.CPP)。

## 為什麼不用 if/else 就好?

最直接的問題:寫了會後悔。

```rust
// 看起來很單純
fn zombie_ai(zombie: &mut Zombie, world: &World) {
    if zombie.health < 30.0 && has_health_pack_nearby(world) {
        flee_to_health_pack(zombie, world);
    } else if can_see_player(zombie, world) {
        if distance_to_player(zombie, world) > 100.0 {
            move_toward_player(zombie, world);
        } else {
            attack_player(zombie, world);
        }
    } else {
        patrol(zombie);
    }
}
```

問題:
1. **加新行為要改既有 code** — 想加「呼叫援軍」?整段邏輯重新長一遍
2. **沒有「正在做某件事」的概念** — 上一 frame 在 `flee`,這 frame 看不到血包了會怎樣?直接切到 `patrol`?還是繼續 flee?if/else 沒辦法表達「動作要持續多 frame」
3. **優先序硬編碼** — 想讓設計師調順序?整個函式重寫
4. **無法重用** — 兩種敵人有 80% 行為相同,只能 copy paste

BT 把這些問題都解掉了 — 用一個樹狀資料結構表達決策,讓行為變成**可組合、可重排、可中斷、可記憶**的東西。

## 三種狀態

每個 BT 節點被 tick 時,只能回傳三種狀態之一:

| 狀態 | 意思 | 例子 |
|---|---|---|
| `Success` | 我做完了,成功 | 「走到目的地」走到了 |
| `Failure` | 我做不到 | 「攻擊玩家」但玩家不在範圍內 |
| `Running` | 我還在做,下次再 tick 我 | 「走到目的地」還在走 |

**為什麼是這三種,不是兩種或四種?**

- 如果只有 Success/Failure,沒辦法表達「需要多個 frame 才能完成的動作」 — 那 BT 就退化成一次性函式
- 如果加上 Aborted、Pending 之類的會更複雜,但實務上 Success/Failure/Running 已經夠用 — 加得太多會增加組合爆炸,沒人能推理

**Running 是 BT 的精髓** — 它讓 BT 從「決策樹」變成「會跨時間執行的程式」。你會在階段 1 親手實作這個機制,那時候會更有感覺。

## 節點的三大類

### Composite(組合節點)— 有子節點

**Sequence(序列,類似 AND)**

依序 tick 子節點,只要有一個 Failure 就整個 Failure;全部 Success 才整個 Success;遇到 Running 就停在那裡並回 Running。

```
Sequence
├── 看到玩家?    (Condition)
├── 走向玩家     (Action,可能 Running 多 frame)
└── 攻擊玩家     (Action)
```

「**全部都要成功**」— 像 AND,但有順序。

**Selector(選擇器,類似 OR)**

依序 tick 子節點,只要有一個 Success 就整個 Success;全部 Failure 才整個 Failure;遇到 Running 就停在那裡並回 Running。

```
Selector
├── Sequence: [看到玩家 → 攻擊]
├── Sequence: [聽到聲音 → 調查]
└── Action: 巡邏
```

「**試到一個成功就停**」— 像 OR,但有優先序(優先做上面的)。

**Parallel(平行)**

同時 tick 所有子節點,根據策略決定整體狀態(例如「全部成功才成功」或「任一失敗就失敗」)。**進階節點,階段 1 不一定要做**。

### Decorator(裝飾器)— 只有一個子節點

包裝一個子節點,改變它的行為:

| Decorator | 作用 |
|---|---|
| `Inverter` | 把 Success 變 Failure,反之亦然 |
| `Repeater(n)` | 重複執行 n 次 |
| `UntilSuccess` | 一直跑直到 Success |
| `Cooldown(t)` | 限制這個子樹多久能 tick 一次 |
| `TimeLimit(t)` | 子樹要在 t 秒內完成,否則 Failure |

Decorator 是 BT 「**組合優於繼承**」精神的代表 — 你不需要為每個變化做新節點,把現有節點包一層就好。

### Leaf(葉節點)— 沒有子節點

樹的末梢,真正做事的地方。兩種:

- **Action**:做事(移動、攻擊、播動畫),通常會回 Running 持續多 frame
- **Condition**:檢查條件(看得到嗎、血量夠嗎),立刻回 Success/Failure,不會 Running

## Running 狀態與「樹的記憶」

這是新手最常卡住的地方,先在概念上講清楚。

假設這棵樹:
```
Sequence
├── A: Walk to point X        (走 5 秒)
├── B: Wait 2 seconds
└── C: Attack
```

第一次 tick:
1. 進入 Sequence,tick A
2. A 還在走,回 Running
3. Sequence 看到 A 是 Running,**自己也回 Running,並且記住「下次從 A 開始」**

第二次 tick(下一 frame):
1. 進入 Sequence,**直接 tick A**(不是從頭走 children!)
2. A 還在走,回 Running
3. Sequence 回 Running

...走完了之後...

第 N 次 tick:
1. tick A → A 回 Success(走到了)
2. **Sequence 推進到下一個 child:tick B**
3. B 開始計時,回 Running
4. Sequence 回 Running,記住「下次從 B 開始」

**這個「記住下次從哪個 child 開始」就是 Sequence 的記憶**。沒有這個記憶,BT 每 frame 都會重新從 A 開始,什麼事都做不了。

實作方式有很多種,最常見的:
- Sequence 內部存一個 `current_child: usize` 索引
- 或者外部 blackboard 存 `(node_id, child_index)` 對應表
- 或者每個 child 自己回報「我有沒有 Running 中」

階段 1 你會親手實作,選哪一種你就會親身體會優劣。

## Blackboard:共享記憶

BT 節點之間怎麼分享資料?例如「看到玩家」這個 Condition 知道玩家位置,後面的「走向玩家」Action 怎麼拿到那個位置?

答案是 Blackboard — 一個 key-value store,所有節點共用:

```rust
struct Blackboard {
    data: HashMap<String, Value>,
}

// Condition 寫入
bb.set("last_seen_player_pos", Value::Vec2(player.position));

// Action 讀取
let target = bb.get("last_seen_player_pos");
```

Blackboard 讓 BT 節點保持「**單一輸入、單一輸出**」的純淨,但又能在節點之間流動資訊。

**進階一點的設計**:Blackboard 是 per-agent 的(每隻殭屍一個),這樣兩隻殭屍不會互相干擾。但有時候你也想要 shared blackboard(全隊共享情報),那是另一個層次的問題。

## BT vs FSM vs HFSM 速比

| 特性 | if/else | FSM | HFSM | BT |
|---|---|---|---|---|
| 學習門檻 | 0 | 低 | 中 | 中 |
| 行為可重用 | ✗ | ✗ | 部分 | ✓ |
| 中斷處理 | 痛苦 | 痛苦 | 中等 | 較好 |
| 設計師可改 | ✗ | 部分 | 部分 | ✓ |
| 組合爆炸 | 嚴重 | 很嚴重 | 嚴重 | 中等 |
| 適合複雜 AI | ✗ | ✗ | ✓ | ✓ |

**結論**:if/else 適合 < 5 行為;FSM 適合 5-15 行為;BT 適合 15+ 行為或要設計師調整的場景。

## 接下來

讀完這份文件,你應該能:
- 解釋三種狀態為什麼是這三種
- 解釋 Sequence 跟 Selector 的差別
- 解釋為什麼 Running 需要「記憶」
- 解釋 Blackboard 解決什麼問題

如果還有不確定的,**不要急著查更多資料** — 帶著疑問進入階段 1,在實作中釐清會比讀十篇文章還有效。

➡️ 進入 [02-stage1-pure-rust.md](02-stage1-pure-rust.md)
