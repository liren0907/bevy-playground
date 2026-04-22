# 99 — 參考資源

> 不要在學習前期一次讀完。**進入每個階段時,挑 1-2 個讀就好**,其他留著之後撞牆時當參考。

## BT 經典資源

### 入門
- **AIGameDev — Behavior Trees** 系列文章(英文,但是 BT 入門最清楚的)
- **Game AI Pro 系列書**(免費 PDF,有多篇 BT 章節)— 業界從業者的真實經驗

### 學術
- **Behavior Trees in Robotics and AI: An Introduction**(Marzinotto et al.)— 比較學院派的形式化定義,進階讀
- 早期 Halo 2 AI 的 GDC talk(YouTube 找得到)— 知道 BT 為什麼被發明的

### 對比
- 任何「BT vs FSM」「BT vs HFSM」「BT vs Utility AI」的文章 — 知道 BT 不是萬能的

## Rust BT crates(學完之前不要看內部!)

**只看 README**,理解大概形狀就好:

- **bonsai-bt** — 經典 BT 實作,不依賴特定引擎
- **big-brain** — Bevy 上的 Utility AI(嚴格說不是 BT,但思路相關)
- **bevy_behave** — Bevy 上的 BT
- **beet** — Bevy ECS 整合的 BT

**閱讀策略**:
- 階段 1:完全不看
- 階段 2 寫設計文件時:可以掃 README,但不看原始碼
- 階段 3 撞牆時:看其中一個的原始碼,**只看你撞牆那部分的解法**
- 階段 4 完成後:全部讀一遍,寫一篇對比

## Bevy 相關

- **Bevy Cheatbook**(非官方參考)— 查 Bevy 0.15 API 時的首選
- **Bevy Examples** — 官方 repo 裡的 `examples/` 目錄
- **Bevy Discord** — 遇到卡住的 ECS 問題,這裡的人回得很快

## 「跨範式整合」的相關閱讀(進階)

如果你被「擁抱阻抗」這個概念打動,可以看看其他領域怎麼做類似的事:

- **Out of the Tar Pit**(Moseley & Marks)— 經典論文,談軟體複雜度的本質
- **Data-Oriented Design**(Mike Acton 的 CppCon talk)— ECS 思維的根源
- **Functional Core, Imperative Shell**(Gary Bernhardt 的演講)— 在純函數式跟有副作用之間建橋的設計模式
- **任何 Hibernate/SQLAlchemy 的批評文** — ORM 是另一個範式衝突的經典案例

## 自己寫的東西要回頭讀

- 你的 `06-design-journal.md` — 每隔一週回頭讀,你會看到自己的進步
- 你的階段 2 設計文件 — 完成階段 4 後回去更新「驗證計畫」一節
- Zombie Survivor 的 `docs/` — 理解 ECS 為什麼這樣設計
