# 05 — 階段 4:重構 Zombie Survivor 殭屍 AI

## 為什麼要這個階段

階段 3 你在無菌環境驗證了設計能跑。階段 4 是**把它放進真實專案**,看它在「不是為了 BT 設計的環境」裡會發生什麼事。

這一步的價值不是 demo,是 **體會 trade-off**。你會發現:
- 有些殭屍適合 BT,有些是 overkill
- 有些 BT 寫法在 demo 裡很漂亮,在真實遊戲裡會崩
- BT 不是萬靈丹,**這個發現本身**就是你的學習成果

## 階段目標

把 Zombie Survivor 的 `zombie.rs` 裡的 AI(`zombie_chase_ai`、`zombie_spitter_fire`)改用 BT 驅動,但**保留所有現有功能**:
- Walker 還是會追玩家
- Runner 還是會快速衝刺
- Spitter 還是會保持距離 + 吐口水
- 波次系統不變、生成系統不變

外部行為要看不出差別,只有內部實作換掉。

## 重構策略:Strangler Fig

不要一次砍掉舊 code 重寫。用 **「絞殺榕」(Strangler Fig)模式**:
1. 新 BT 系統與舊 if/else 系統**並存**
2. 用一個 component flag(`UseBt`)決定哪些殭屍用 BT
3. 一開始只有 1 隻 Walker 用 BT,確認沒問題
4. 逐步增加比例
5. 全部換完之後才移除舊 code

這個模式的好處:**任何時候你都能 rollback**,不會卡在「改一半不能跑」的狀態。

## 階段拆解

### Sub-stage 4.1:準備(半天)

- [ ] 把 `bt_core` 加進 `bevy-playground/Cargo.toml`(或變成 workspace member)
- [ ] 把階段 3 寫的 `BtAgent` component 跟 `tick_behavior_trees` system 搬進 Zombie Survivor
- [ ] 確認 build 通過,遊戲還能跑(沒有殭屍用 BT,只是基礎建設就緒)

### Sub-stage 4.2:Walker BT(1 天)

設計 Walker 的 BT:
```
Sequence
├── HasPlayer            (Condition: 玩家還活著)
└── ChasePlayer          (Action: 朝玩家移動)
```

對,Walker 的 BT 就這麼簡單 — 因為 Walker 本來就只會追玩家。

- [ ] 實作 `HasPlayer` condition(從 Blackboard 拿 player_pos,是 None 就 Failure)
- [ ] 實作 `ChasePlayer` action(設定 entity 的 Velocity)
- [ ] 加一個 `UseBt` marker component
- [ ] 改 `spawn_zombies`,Walker 隨機(50%)掛 `UseBt`
- [ ] 改 `zombie_chase_ai`,只處理沒有 `UseBt` 的殭屍
- [ ] 寫一個 `populate_blackboard_with_player` system,每 frame 把玩家位置同步進所有 BT agent 的 blackboard
- [ ] 跑遊戲,觀察:有些 Walker 被 BT 驅動,有些被舊 system 驅動,行為應該一致

**這一步的反思**:用 BT 驅動 Walker 跟用 if/else 驅動 Walker,差別是什麼?BT 帶來什麼好處?或者根本沒好處?寫進 journal。

### Sub-stage 4.3:Runner BT(半天)

Runner 跟 Walker 行為幾乎一樣,只是更快。理論上 Runner 可以**直接重用 Walker 的 BT**。

- [ ] 給 Runner 也掛 Walker 的 BT(只改速度參數)
- [ ] 驗證 Runner 行為跟舊版一致

**這一步的反思**:你是怎麼讓 Walker 跟 Runner 共用 BT 的?用了同一個 BT 物件還是各自一份?如果是各自一份,怎麼避免 boilerplate?

### Sub-stage 4.4:Spitter BT(1-2 天)

Spitter 是真正展現 BT 價值的地方。它有多個行為,需要根據情況切換:
```
Selector
├── Sequence: 距離太近 → 後退
├── Sequence: Cooldown 到了 + 距離適中 → 吐口水
└── Sequence: 距離太遠 → 前進
```

- [ ] 實作 `DistanceCheck(min, max)` condition
- [ ] 實作 `MoveAwayFromPlayer` action
- [ ] 實作 `MoveTowardPlayer` action(可以跟 Walker reuse)
- [ ] 實作 `SpitAtPlayer` action,要處理 cooldown
  - 思考:cooldown 應該存在哪?BT 節點內?Blackboard?還是 ECS component?
- [ ] 把 Spitter 改成跑 BT
- [ ] 移除 `zombie_spitter_fire` 系統(逐步)

**這一步是整個專案的高潮**。Spitter 的 cooldown 設計會讓你面對「狀態該住在哪裡」這個 BT-ECS 整合的核心難題。

### Sub-stage 4.5:全面切換 + 清理(半天)

- [ ] 確認三種殭屍都跑 BT 沒問題
- [ ] 把 `UseBt` flag 移除(全部都用)
- [ ] 刪除 `zombie_chase_ai`、`zombie_spitter_fire`
- [ ] 跑一輪完整遊戲,確認體驗跟以前一樣
- [ ] 跑現有的 13 個 unit test,確認沒壞

### Sub-stage 4.6:寫總結(半天)

在 `06-design-journal.md` 寫一篇大型總結:

- BT 在 Zombie Survivor 的實際表現如何?
- 哪些 system 因為改用 BT 而變清楚?哪些變更亂?
- 如果重來一次,我會把哪些殭屍**保留** if/else 而不用 BT?為什麼?
- 我學到的最大的一件事是什麼?
- 我對 BT 的看法,跟階段 1 開始前比,變了什麼?

## 比較指標

寫一份「重構前後對照表」放在設計文件裡:

| 指標 | 重構前 | 重構後 |
|---|---|---|
| `zombie.rs` 行數 | | |
| AI 相關 system 數量 | | |
| 加一種新殭屍要改幾個檔案 | | |
| 編譯時間 | | |
| 主觀的「程式好讀程度」(1-10) | | |
| 主觀的「我想加新功能」程度(1-10) | | |

數字不是重點,**思考這些指標的過程**才是。

## 完成定義

- [ ] 三種殭屍都用 BT 驅動
- [ ] 舊的 AI system 已刪除
- [ ] 既有 unit test 全綠
- [ ] 主觀體驗:遊戲玩起來跟重構前一樣
- [ ] Design journal 有大型總結
- [ ] 重構前後對照表填好

## 預期會踩到的坑(預測,做完驗證)

1. **同步玩家位置到所有 agent blackboard 變成熱點**(N 個敵人 × 每 frame)
2. **Spitter 的 cooldown 該存在哪**會讓你重新設計 1-2 次
3. **Bevy `Changed<T>` 跟 BT 直接寫 component 的互動**可能讓 UI 更新出問題
4. **波次系統依賴 `enemies_remaining` 計數,跟 BT 沒關係,但你會差點漏掉**
5. **重構後第一次跑,某種殭屍會「卡住不動」**,因為 BT 的某個分支永遠 Failure 沒有 fallback

## 接下來

如果你完成了階段 4,**恭喜 — 你已經把 BT 學透了**。

可選的延伸:
- 寫一篇技術文章,把整個過程整理成「BT-on-Bevy 的設計筆記」
- 加入進階節點(Parallel、Cooldown decorator)
- 嘗試資料驅動:把 BT 從 RON 載入,不重編譯就能改 AI
- 嘗試視覺化編輯器:用 egui 做 BT inspector
- 比較看看 Utility AI(big-brain 的方式),寫一篇對比
