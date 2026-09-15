# M536 — 双打进入 visual oracle：sWarpDestination 改道 + 第 19 个场景

M535 把双打的四个血条框、两条队伍球条、四个立绘锚点做齐了，但 §4 第一条
写着「双打还没有 oracle 场景」——四框/球条的**绝对**像素校验只有单打那张。
本轮把第 19 个场景接上：ROM 侧把一场真的双打驱动到「行动菜单已开」并存
savestate，端口侧构造同一场，oracle 逐像素比对。

## 1. 选定的双打与两侧驱动

**Young Couple Gia & Jes**（`TRAINER_YOUNG_COUPLE_GIA_JES`）——本作**唯一**
一场二对二训练家战：`data/maps/Route12/scripts.inc:913` 的
`trainerbattle_double`，Gia 在 Route 12 `(19,64)`、Jes 在 `(19,63)`，
`trainer_type = NORMAL`（不靠视线，按 A 对话触发）。

| | ROM 侧 | 端口侧 |
|---|---|---|
| 起点 | `states/battle_oaks_lab_rival.ss1` | `warp Route12 (18,64)`（与 ROM 同格：同一 metatile 才同战斗地形） |
| 队伍 | 打完实验室对手战后的 CHARMANDER（Lv6、22/22、205 EXP），再 `party_copy` 复制到 2 号位 | 两只 `give_pokemon CHARMANDER`：`ivs=[22,13,14,20,6,22] exp=205 ot_name=AAAAAAA met_place=PALLET TOWN met_level=5 ot_id=11291`（M454 为同一只 starter 定的参数） |
| 到位 | 走出实验室门（`stamp_warp` 把门的目标改成 Route 12 `(18,64)`） | 直接 warp |
| 触发 | 西移一格再回来（刷新海拔）→ 面向东边的 Gia → A | `tap("right")`（`(19,64)` 是 Gia 的格子，只会转身）→ `tap("a")` |
| 相位 | intro 10 次 A → 第 11 次 A 开行动菜单 → 60 帧 | intro 3 次 A → 第 4 次 A → 63 帧起抓 16 帧 |

`party_copy` 是必需的：`GetMonsStateToDoubles()`（`src/pokemon.c:3769`）按
HP ≠ 0 / species ≠ NONE / ≠ EGG 数出可用只数，`trainerbattle_double` 只有
**两只**才开打，而 Pallet Town 只发一只 starter。原始 0x64 字节复制即可——
加密子结构、checksum、OT 全都是同一份，`CalculatePlayerPartyCount()` 从数组
自己数得出的只数。

**「先西移一格再回来」不是装饰**：`GetObjectEventIdByPosition()` 比对
`currentElevation`，而刚 warp 过来的玩家带的是落地那一格的海拔；先走一格
才把海拔刷成落脚点自己的。这一步的缺失正是前几次「站对了格、按 A 没反应」
的原因（Gia 那块码头 `(16..18,63/64)` 是海拔 3，南边 `(19,65)` 是海拔 1）。

## 2. ROM 怎么到 Route 12：改写「正在发生的 warp」

Route 12 离 Pallet Town 十张图外加一支 Poké Flute（Snorlax 挡在北口），
输入脚本走不到。本轮的路子是**让 ROM 自己 warp，只把目的地换掉**：

1. `sWarpDestination`（`overworld.c:97` 的 `EWRAM_DATA struct WarpData`）是
   EWRAM 里的普通静态变量。定位办法：扫 EWRAM 找「上一次 warp 留下的那条
   记录」（Pallet Town / warp 0），再往候选地址里写 Route 12 的记录、看门
   是否真的把人送过去 —— 命中的是 **`0x02031DBC`**（ROM 版本 BPRE 1.0，
   与 `firered.sha1` 同一份；`ApplyCurrentWarp()` 会把它拷进
   `gSaveBlock1Ptr->location`）。
2. 门（实验室出口垫子 `(6,12)`）在玩家踩上去的那一帧调 `SetupWarp()` 写好
   目的地，随后是几十帧的淡出/音乐收尾才 `WarpIntoMap()` —— 足够让脚本
   **每帧覆盖**那条记录（`stamp_warp DOWN 160 3 30 18 64`）。
3. 于是 `WarpIntoMap()` → `LoadCurrentMapData()` → `SetPlayerCoordsFromWarp()`
   全走引擎自己的路：地图头、tileset、layout、object events（Gia/Jes 的脚本
   指针在 `0x081AA649` 一类的 ROM 地址上）都是真的，玩家落在 `(18,64)`。

这条路的副产品是**其余 18 个场景一个像素都没动**（见 §4 的 report）。

### 2.1 走不通的三条（保留原始证据）

`probe_save.lua` / `probe_warp_poke.lua` / `probe_continue.lua` /
`probe_whiteout.lua` 与两张截图是本轮之前的尝试，一并留档：

- **直改存档 + 游戏内 SAVE + CONTINUE**：走到「载入画面念出 `ROUTE 12`」
  （`location`/WarpData/`pos`/`mapLayoutId`/`objectEvents` 都改过），但
  跨地图载入黑屏（`blocked-load-black.png`）。`CB2_ContinueSavedGame()`
  （`overworld.c:1690`）本身是干净的跨图路径，黑屏的原因没定位到。
- **毒发白屏**：`Overworld_SetWhiteoutRespawnPoint()` 会把目的地交给
  `SetWhiteoutRespawnWarpAndHealerNpc()`，后者用
  `sWhiteoutRespawnHealCenterMapIdxs` 按「最后一个回复点」**重写**成宝可梦
  中心/自宅——Route 12 不在 `sHealLocations` 里，指过去只会越界读到垃圾，
  这条路本质上到不了。
- **队伍/存档块定位**：`gPlayerParty` 是 `field_player_avatar.c:32` 的独立
  EWRAM 静态（`0x02024284` = slot 0），**不是** SaveBlock1 里的那份拷贝
  （后者只在存档时写，`playerPartyCount` 战后仍是 0）——上一轮把它当成
  SaveBlock1+0x38 是错的（`party-poke-verified.png` 那次写的就是 0x020242D8）。

## 3. 本轮的代码改动

| 文件 | 改动 |
|---|---|
| `tools/mgba/visual.lua` | 新增 `party_copy`（复制 0 号位到 1 号位）与 `stamp_warp <button> <frames> <group> <num> <x> <y>`（按住某键 N 帧、每帧写 `sWarpDestination`）；两者都只在 setup 驱动里用 |
| `scripts/visual_oracle.py` | `SCENES` 加 `double_battle`；`rom_setup_double_lines()`（§1 的驱动）；`rom_scene` 的 `double_battle` 分支（load `states/double.ss1` + settle + shot）；`rust_scenes` 的双打驱动（16 帧相位窗口）；`ANIMATED_SCENES` 与 `own_run` 各加一项 |
| `crates/firered-app/src/double_battle.rs` | 血条框昵称补**性别符号**（`UpdateNickInHealthbox` 的 CHAR_MALE/CHAR_FEMALE 分支，`battle_interface.c:1518-1529`）——双打的四个框此前不带符号，单打早就有了 |

**为什么进 `ANIMATED_SCENES`**：这张画面在动——被指挥的那一只的**血条框**
走 `DoBounceEffect` 的正弦（`battle_main.c:2091-2130`），帧间相位差 1px 就是
整框 128px；Charmander 的尾焰也在闪。ROM 侧抓的是一帧固定帧，端口侧因此抓
**16 个连续帧**让比对挑相位（与 `pallet_outdoor` 同一机制）。

## 4. 结果（`report.json`）

19 个场景（`report.json` 的 `comparisons`）：

| 场景 | 结果 |
|---|---|
| 十七个（bedroom … summary_moves_info） | **0px** 全 pass |
| `summary_flip` | 两方向 40 帧，最差 **26px = 0.0677%** pass |
| `double_battle`（新） | **3179px = 8.28%**，`needs_review`（相位固定为 f00，16 帧同值） |

校准三态（ROM 自比 / 端口自比 / 注入补丁）全 ok。

新场景的 3179px 拆开（5-bit 量化后，按区域）：

| 区域 | 差值 | 原因 |
|---|---|---|
| 立绘带 (0..238, 60..112) | **1824px** | 双打的 `DoBounceEffect(…, BOUNCE_HEALTHBOX, 15, 1)` 摆动**端口没做**（M535 §4.3 已记），ROM 抓的那一帧框/立绘正在正弦上、端口是静止位；尾焰的相位也在这条带里 |
| 对手两个框 | **781px** | Nidoran 的**名字**：ROM 印 `NIDORAN♂/NIDORAN♀`（名字里带性别字形），端口印 `NIDORAN M/F` |
| 玩家两个框 | **668px** | 同上摆动之外，等级/HP 字形的相位差 |
| 行动菜单窗 | **574px** | 端口双打的行动表是 **FIGHT / SWITCH** 两项，ROM 是 **FIGHT / BAG / POKéMON / RUN** 四格（`battle_interface.c` 的同一扇 2×2 窗） |
| 消息框 (0..118, 112..160) | **0px** | — |
| 其余（天空/场地/球条/血条框） | **0px** | 对齐后完全一致 |

两处**本轮修掉**的（都进代码）：

1. **双打血条框的性别符号**（`double_battle.rs`）：端口双打四框此前不印
   `♂/♀`，只有单打印；照 `UpdateNickInHealthbox` 的 CHAR_MALE/CHAR_FEMALE
   分支（`battle_interface.c:1518-1529`）补上 ⇒ 玩家两只 CHARMANDER 的框从
   「无符号」变成与 ROM 逐像素一致。
2. **对战地形**（驱动侧）：端口最初把玩家 warp 到 `(19,65)`（水格），ROM 的
   玩家站在 `(18,64)`（码头格）——同一张地图、**不同 metatile** ⇒ 战斗背景
   选了不同的地形调色板，整屏 17516px 全错。改成两侧都站 `(18,64)`（端口侧
   按 A 前先 `tap("right")` 转向，`(19,64)` 是 Gia 的格子所以只会转身）后，
   差值从 17516px 掉到 3179px。

## 5. 复测

| 电池 | 结果 |
|---|---|
| `cargo test -p firered-app` / `-p firered-data` / `--features audio` | **822 / 228 / 830** 全绿（与 M535 基线相同；本轮引擎改动只有 `double_battle.rs` 的性别符号） |
| `python3 scripts/content_regression.py --output /tmp/m536-content2` | **13/13**（`report.json`） |
| `python3 scripts/playthrough_frlg.py --output /tmp/m536-play2` | **m01–m05 pass** |
| `python3 scripts/visual_oracle.py --output /tmp/m536-vo4` | **19 场景**：十七个 0px、`summary_flip` 26px = 0.0677%、`double_battle` 3179px = 8.2786%（`needs_review`）；校准三态 0/0/64px 全 ok |

本目录的文件：`report.json`（19 场景的判定与逐场景数字）、`double-cmp.png`
（ROM | 端口 | 差分的三联图）、`double-rom-frame.png` / `double-rom-stability.png`
（ROM 抓的那一帧与 30 帧后；两者逐像素相同 ⇒ 结论是**相位**问题而不是帧不稳定）、
`double-ours-frame.png`（端口同相位帧）。另保留本轮之前三条死路的原始证据
（`probe_save.lua` / `probe_warp_poke.lua` / `probe_continue.lua` /
`probe_whiteout.lua` / `party-poke-verified.png` / `blocked-load-black.png`）。
