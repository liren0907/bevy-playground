# 00 — 總覽:Behavior Tree 學習之旅

## 這份文件是什麼

這是一份**為自己量身訂做的學習計畫**,目標是透過實作把 Behavior Tree(行為樹,後簡稱 BT)學透,並且把它逐步整合進 Bevy ECS 遊戲環境中。

不是教科書,不是給別人看的 tutorial — 是一份**會跟著你一起演化的活文件**。寫這份文件的當下還沒寫任何 code,所以裡面所有預測、所有設計猜想,都會在執行過程中被驗證或推翻。**這個「預測 vs 實際」的落差,本身就是學習的一部分**。

## 學習目標

這個專案要同時達成兩個目標,缺一不可:

### 目標 1:把 BT 本身學透
- 知道 BT 的三種狀態(Success/Failure/Running)為什麼是這三種
- 能徒手寫出 Sequence、Selector、Decorator 並解釋為什麼這樣寫
- 能解釋「Running 狀態的記憶」是 BT 的精髓
- 能判斷一個 AI 問題該用 BT 還是 FSM 還是 if/else

### 目標 2:學會「跨範式抽象」這個元技能
- 能說明 BT(階層、有狀態、per-entity)跟 ECS(扁平、無狀態、批次)的衝突在哪
- 能列出至少三種化解這個衝突的設計方案,並比較優劣
- 親手實作其中至少一種,並寫下踩過的坑
- 從這個經驗中提煉出「**遇到範式衝突時的設計直覺**」,這個直覺可以套用到其他領域

## 核心心態:擁抱阻抗

這份計畫的精神是 — **不繞開困難,而是把困難當成主菜**。

BT 跟 ECS 之間的「阻抗」(impedance mismatch)不是障礙,是教材。如果為了學 BT 去用一個沒有 ECS 的環境(例如 macroquad),確實會學得快,但也會錯過最珍貴的部分:**在兩個不同的抽象範式之間建立翻譯**這件事。

這個元技能跟你一輩子寫程式都會遇到的問題同構:
- 把連續數學模型搬到離散的電腦上
- 把物件圖映射到關聯資料庫
- 把純函數式語言接到副作用世界
- 把樹狀的 DOM 攤平到 GPU 友好的記憶體佈局

學會在 BT-ECS 的縫隙裡蓋橋,你就學會了一整類問題的解法。

## 四個階段總覽

```
階段 1 ─ 純 Rust BT 核心 ─────► 學會 BT 本身
   │
   ▼
階段 2 ─ BT-ECS 介面設計文件 ──► 在動手前先想清楚
   │
   ▼
階段 3 ─ 極簡 Bevy demo ──────► 驗證設計能不能跑
   │
   ▼
階段 4 ─ 重構 Zombie Survivor ─► 在真實場景驗證價值
```

每個階段都有獨立的文件:

| 階段 | 文件 | 大概產出 |
|---|---|---|
| 0 | [01-what-is-bt.md](01-what-is-bt.md) | BT 觀念整理(讀,不寫 code) |
| 1 | [02-stage1-pure-rust.md](02-stage1-pure-rust.md) | 一個獨立的 `bt_core` crate,有完整 unit test |
| 2 | [03-stage2-design-doc.md](03-stage2-design-doc.md) | 一份 markdown 設計決策文件 |
| 3 | [04-stage3-bevy-mini.md](04-stage3-bevy-mini.md) | 一個極簡 Bevy 專案,兩個方塊跑 BT |
| 4 | [05-stage4-zombie-refactor.md](05-stage4-zombie-refactor.md) | Zombie Survivor 殭屍 AI 改用 BT |
| - | [06-design-journal.md](06-design-journal.md) | 持續寫的設計日誌 |
| - | [99-resources.md](99-resources.md) | 參考資源(crates、文章、影片) |

## 成功的定義

**對外的成功**(看得到的產出):
- `bt_core` crate 可以獨立 build & test
- 一個 Bevy demo,能看到敵人方塊跑 BT
- Zombie Survivor 的 Walker / Runner / Spitter 都用 BT 驅動
- `06-design-journal.md` 裡有 ≥10 篇真實的設計反思

**對內的成功**(腦袋裡發生的事):
- 你能在白板上畫出 BT 的執行模型,不用查任何資料
- 你能在白板上畫出至少兩種 BT-ECS 的整合方案,並說出取捨
- 別人問你「BT 適合什麼場景、不適合什麼場景」,你能直接答
- 你寫的設計日誌,半年後回頭看還能讓你想起當時的思路

## 不會做的事(Scope Guard)

為了不讓專案爆炸,以下事情**這次不做**:

- 不做 BT 的視覺化編輯器(用 markdown 或 code 描述就好)
- 不做資料驅動的 BT(暫時不從 RON/JSON 載入)
- 不做網路同步、不做存檔
- 不研究 Utility AI、GOAP 等其他 AI 範式(專心一個就好)
- 不追求效能極致(學習階段先求對,不求快)
- 不發 crate、不寫對外的 README、不做 portfolio 包裝

這些事可以之後再說 — **不要讓「未來可能的功能」污染現在的學習**。

## 怎麼用這份文件

1. **第一次讀**:從頭到尾掃一遍,了解整體形狀。不用記細節。
2. **進入階段時**:詳讀那個階段的文件,把任務寫進你習慣的 todo 系統。
3. **遇到設計決定時**:打開 `06-design-journal.md`,寫一段反思。
4. **完成一個階段後**:回來更新總覽,把預測跟實際的落差記下來。

這份文件不是寫完就放著的 — 它是你跟自己對話的介面。

## 接下來

打開 [01-what-is-bt.md](01-what-is-bt.md),先把 BT 觀念走一遍。
