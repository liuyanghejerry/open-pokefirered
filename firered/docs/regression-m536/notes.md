# M536 — 双打进 oracle：ROM 侧卡在"把玩家送到 Route 12"（未完成，如实记录）

本轮目标是把 M535 的双打画面做成第 19 个 visual oracle 场景。**Rust 侧已就绪**
（`/tmp/m535_shots.py` 的做法：warp Route 12 (19,65) → 两只宝可梦 → 面向 Young Couple
Gia 按 A → `trainerbattle_double YOUNG_COUPLE_GIA_JES`），**ROM 侧没能造出对应的
savestate**：场景因此**没有注册**（oracle 仍是 18 场景）。下面是被验证过的事实、
走过的路径与仍然可行的下一步，供继续。

## 选定的双打

**Route 12 的 Young Couple Gia & Jes**（`TRAINER_YOUNG_COUPLE_GIA_JES`，
`data/scripts/trainers.inc:902/914`；地图里 Gia 在 (19,64)、Jes 在 (19,63)，
`trainer_type = NORMAL` 所以靠**对话**（按 A）触发，不靠视线）。选它的理由：
M535 的双打截图与端口侧驱动已经用它，两侧同一场；原作侧它是"双胞胎/情侣"里
最容易定位的一对。其它双打（Route 8 的 Twins Eli & Anne、Route 14/15/16/19/21、
一之岛、三之岛、六之岛、冠军之路 3F）都在更后面。

## ROM 侧的路线与卡点

从已有 savestate 出发，**把玩家送到 Route 12** 这条前置是全部难点——双打训练家
最靠前的也在 Route 12，而从 Pallet Town 打到那里要么把整局游戏开完（输入脚本不
可行），要么让游戏自己"传送"。试过的三条：

### 1. `location` 直改 + 游戏内 SAVE + CONTINUE（走通了一半）

`probe_save.lua` / `probe_warp_poke.lua` / `probe_continue.lua`：

- 先打完整场 Oak 实验室对手战（拿到队伍），再往 **SaveBlock1** 写：位置/各种
  WarpData 改成 Route 12 (3, 0x1E) + (19,65)、`mapLayoutId` 改成
  `LAYOUT_ROUTE12`（layouts.json 第 99 项）、队伍补第二只、然后 START→SAVE→YES。
- **存档本身是成功的**（`rom.sav` 56539/131072 非 0xFF，与 assets/*.sav 的 44% 一致），
  下一次启动标题处 **CONTINUE 出现**，载入画面亲口念出
  `"And AAAAAAA saved the game at this location: ROUTE 12."` —— 说明 `location`
  那一笔生效了。
- **但载入的最后一步是黑屏**（`blocked-load-black.png` 之后的每一帧全黑，等 4000+
  帧不变）：把 `location` 挪到未访问过的地图、而存档里其余逐地图状态（
  `mapLayoutId`、objectEvents、tileset 缓存等）还是实验室的，ROM 的地图装载走不通。
  同一套流程**不改 location** 时 CONTINUE 正常回到实验室（已验证），所以黑屏是
  "跨地图改存档"本身造成的，不是存档损坏。

### 2. 队伍/记录定位（已验证，可复用）

- 指针槽（`03005008` / `0300500C`，trace.lua 的候选）在这些**中局 savestate** 里
  指向的不是当前块的可用副本，本文档记录的验证办法是**按内容定位**：
  队伍首只的**未加密尾巴**（等级、`0xFF` 邮件字节、hp/maxHP 连续）在
  `SaveBlock1 + 0x38 + 0x54`；
- **定位正确性有直接证据**：把该处的等级字节改成 50，队伍页立刻显示 `Lv50`
  （`party-poke-verified.png`）；
- `location` 的字节对是**唯一**的 `(4,3)`（实验室）出现处，就在存档块 `+0x04`；
- 存档块里的 `pos` 是**格**（不是像素）：Pallet Town 的存档读出来是 `pos=(6,8)`
  对应格 (6,8)——第一版按像素写 (312,1048) 时，载入直接黑屏，改成格坐标后才
  走到"载入画面念出 ROUTE 12"这一步。

### 3. 毒发白屏传送（试过，未触发）

`probe_whiteout.lua`：把队伍改成 1 HP + 中毒（`struct Pokemon` 的
`status @ +0x50`、`hp @ +0x56`）并把 `lastHealLocation` 改成 Route 12，靠
**场地毒发→全灭→白屏**这条 ROM 自己的传送路径（它不需要跨地图的存档一致性）。
跑了 40 组左右走位（约 40 格）**没有触发**：毒发计数是每 4 格一跳、需要队伍里
所有宝可梦都倒下，轮次内没等到（也可能是 `status` 字段的写法还不对——它是
未加密字段，但引擎读的可能是 `gPlayerParty[i].status` 之外的副本）。

## 仍然可行的下一步（给下一刀）

1. **把 `location` 之外的地图相关字段一并对齐**：`mapLayoutId` 之外还有
   `objectEvents`（`SB1 + 0x6A0`）与 `objectEventTemplates`（`SB1 + 0x8E0`）——
   地图装载时模板会从地图头重建，但 objectEvents 是存档带过去的，很可能是黑屏
   的元凶；把它们清零或用 Route 12 的对象重建值得一试。
2. **毒发白屏**：把毒发轮次走足（每 4 格一跳，需要 4 格 × 队伍全灭），或改用
   "把全队 HP 清零后走进一张新地图"让引擎自己白屏。
3. **改内存里的地图指针**：mGBA Lua 不能调 ROM 函数，但 `gMapHeader` 是 EWRAM
   里的结构体副本——把它整块换成 Route 12 的头部（从 ROM 里读出来）也许能让
   地图不换而内容换掉。
4. 实在不行就**做长驱动**：从 `pallet_outdoor.ss1` 一路 BFS 走到 Route 12
   （需要 Cut/Flash 路线），或者选更远的双打（Route 8 的 Twins），把输入脚本
   按现有 `ROM_SETUP_BATTLE` 的写法铺开。

## 本轮实际产出

- `probe_save.lua` / `probe_warp_poke.lua` / `probe_continue.lua` /
  `probe_whiteout.lua`：上面三条路径的可复现脚本（`/tmp/mgba-headless <rom> <lua>`，
  cwd 任意；savestate 取自 oracle 输出目录的 `states/`）；
- `party-poke-verified.png`：队伍定位 + 注入的正确性证据（等级注入后队伍页显示
  Lv50）；
- `blocked-load-black.png`：CONTINUE 载入 Route 12 后的黑屏（卡点证据）；
- **oracle 仍是 18 场景**，`visual_oracle.py` 本轮未改；`cargo test` / 内容回归 /
  playthrough 三个电池照旧（见 PROGRESS.md）。
