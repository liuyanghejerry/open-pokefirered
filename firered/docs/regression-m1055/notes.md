# M1055 —— m24 跑绿：海路（首次户外 Surf）→ 红莲镇 → 宝可梦大宅的 Secret Key

日期：2026-10-01。仓库 HEAD `136c814a`（M1054 之后）。作业单：M1055 —— 把连续游玩从
m23 推到 m24；顺手量清"冲浪"这条机制（下水、水面移动、水面遇敌表、游泳者）。

**状态：绿（24/24）** —— 路线与机制见 §1，改动见 §2，Surf 机制实测见 §3，实机数字见 §4，
抓档对拍见 §5，门控见 §6，端口缺口与遗留见 §7。

## 1. 路线与机制

### 1.1 这一片比作业单写的长：队伍里没人会冲浪，也没有钓竿

作业单的路线是"紫堇 → 19 号水路（冲浪南）→ 20 号水路（冲浪东）→ 红莲镇"，但 m23 交班时
（`m23_soul_badge` 检查点）队伍是 CHARIZARD 54 / ODDISH 20 / RATICATE 23 / PIDGEY 13，
**四个都学不会 HM03**（`assets/tmhm_learnsets.json` 的 machine 53：这四只的列表里都没有），
包里也没有任何钓竿。所以 m24 的 errand 是玩家自己会走的那条：

1. **紫堇市 House2（门 (38,31)）的钓鱼兄弟给 GOOD ROD**（`FuchsiaCity_House2/scripts.inc:3-26`，
   `FLAG_GOT_GOOD_ROD`；他先问"Do you like to fish?"）。注意**他的手顺**：`giveitem_msg`
   先把竿放进包、`setflag` 在几个框之后，驱动必须把戏翻完才断言旗标（第一版在"包里有竿"
   那一刻就 break，旗标还没立，腿红）。
2. **钓鱼的地点是 19 号路的沙滩**，不是城里的塘：FuchsiaCity 的两口塘都是**墙围死的**
   （(9..15,19..21) 一圈是 x=8/16 与行 18/22 的块；(35..41,24..25) 那口 encounter type 是 0），
   站不到水边，`CanFish` 永远不成立。Route 19 的沙滩（行 9..13，x=8..15）南邻整行海水
   （behavior 0x15、encounter 2、elevation 1），是步行可达的唯一钓点。
3. **GOOD ROD 在 Route 19 的槽位是 HORSEA 60% / MAGIKARP 20% / KRABBY 20%**
   （`assets/encounters.json` 的 `Route19.fishing`，GOOD ROD 的三个 slot）。HORSEA/KRABBY
   学得会 HM03，MAGIKARP 一个 TM 都不会——钓到它就把这一仗打完、再抛竿。
4. 钓上来的那只用队伍页的 HM03 学会 SURF，然后**在沙滩上朝南用 HM03**
   （`SetUpFieldMove_Surf` → `FieldCallback_Surf` → `FldEff_UseSurf`）站上水面。

### 1.2 20 号水路被海之洞穴切成两半（原作如此，不是端口缺口）

Route 19 的南端接 Route 20 的**东**海（`Route19` 的 left 连接 offset 40，落点 (119, 3..17)），
而红莲镇那一侧的**西**海（Cinnabar 的 (23, 8..17) 与 Route 20 的 (0, 7..17) 是同一片）与
东海水面**彼此不连通**：两片之间是 ROM 自己那一圈带碰撞位的"海岩"（metatile 0x110/0x111 一类，
behavior 0x15 = OCEAN_WATER、collision 1）。本片把 Route 20 的水面按端口自己的快照做了
连通分量：东海水面 487 格（x 76..119）、西海水面 685 格（x 0..79）、红莲门口那口 65 格
（x 0..21, y 0..4）——**三片互不相邻**。

唯一的路是**穿过海之洞穴**，而且入口在玩家来的那一侧的反面：

- 东海水面能上到岛北岸的陆地（(78,8) → (77,8)），那片陆地向西一直走到**西口 (60,8)**；
- 1F 的两个 Route 20 门在 1F 的**两个不同连通块**里：(6,21) 与四座 B1F 楼梯在一起，
  (32,21) 只与 (28,19) 相连——所以必须往下走；
- 本片存档（`seafoam_b3f_current_stopped` / `seafoam_b4f_current_stopped` 都已立）走的是
  **静水布局**，B3F 的水道仍在 elevation 1，上岸那一格 (28,14) 是
  `MB_IMPASSABLE_NORTH`（0x32）——**从南面上不去**（见 §3.4）；
- 可行的一条（驱动实测）：1F (6,21) → (10,6) → B1F (10,6) → (7,3) → B2F (7,4) →
  **(24,8) 洞下到 B3F (23,9)** → 水道 → (25,13)/(25,14) 出水口 → (25,15) 上岸 →
  (31,16) → B2F (31,17) → (32,14) → B1F (32,14) → (28,19) → 1F (28,19) → (32,21) →
  **Route 20 (72,14)**，从东口的半岛下到西海。
- **不需要 STRENGTH**：B3F 的两块石头（(23,8)/(24,8)）与 B4F 那两块都不是必经格。

### 1.3 大宅的石像开关是一台两态状态机

四层的雕像都是 bg sign（`PokemonMansion_*_EventScript_Statue`），脚本
`PokemonMansion_EventScript_SecretSwitch`（`data/scripts/pokemon_mansion.inc:1-21`）
先问"It's a secret switch! … Press it?"，YES 之后按 `VAR_0x8004` 点名的那一层重写一组
`setmetatile`（第四参数 = 该格的碰撞位），并把 `FLAG_POKEMON_MANSION_SWITCH_STATE` 翻一下；
每层自己的 OnLoad 在旗标立着时重放它那一组（`…_OnLoad` 的
`call_if_set FLAG_…SWITCH_STATE, …_PressSwitch_<层>`）——所以**状态跨楼层是同一份**，
每层的几何是 `f(flag)`。

本片存档那条路（三层按三次）：1F → 2F → 3F，按 3F (12,5) 的雕像（flag 立）→ 3F (18,18)
的洞回到 1F (19,22) → 1F (25,27) 下 B1F → 按 (24,29)（flag 落）→ 走到 (27,6) 按 (27,5)
（flag 立）→ 这时 12 号走廊（12, 8..12，只在 flag 立着时是地板）开着，(5,6) 面向下拿 (5,7)
的球（`FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY` + 包里的 SECRET_KEY）。道馆留给 m25。

## 2. 改动

| # | 文件:位置 | 改动 | 理由 |
|---|---|---|---|
| 1 | `scripts/frlg.py`（`Game.bfs` / `Game.nav_to`） | 加 `water` 参数（默认关）：`~` 成为可走的步，且**陆/水之间的高差步**在任一侧是水时放行 | 端口的 `Collide` 在有会 SURF 的队友时就是这么放的（`!(can_surf && (is_water(here) || is_water(there)))`）；默认关，旧腿一格不动 |
| 2 | `scripts/playthrough_frlg.py`（`walk`） | 转传 `water` | 同上 |
| 3 | 同上（`spray_repel`） | 背包里最便宜的驱虫喷雾优先（REPEL / SUPER_REPEL / MAX_REPEL），日志带名字 | 海路 + 洞穴比一条 100 步的 REPEL 长；Fuchsia 的货架只有 MAX_REPEL |
| 4 | 同上（`cure_poison`） | ANTIDOTE 用完时退到 FULL_HEAL | 海洋的 Tentacool 一路下毒，而 Fuchsia 的货架**不卖 ANTIDOTE** |
| 5 | 同上（m24 段，`:9320-10300`） | 新腿：`leave_fuchsia_gym` / `fuchsia_center` / `fuchsia_house2` / `fuchsia_surf_kit` / `route19_beach` / `cast_rod` / `reel_in` / `surf_fish` / `teach_surf` / `surf_water` / `step_off_door` / `route19_sea` / `route20_to_seafoam` / `seafoam_cross` / `route20_to_cinnabar` / `cinnabar_land` / `cinnabar_center` / `cinnabar_mart` / `mansion_enter` / `mansion_switch` / `mansion_route` / `mansion_secret_key` / `m24_secret_key` | 本片的目标 |
| 6 | 同上（`MILESTONES` / `SUB_BOUNDARIES` / `MILESTONE_FNS` / 模块 docstring） | 加 `m24_secret_key` 与五个子边界 `m24a_kit` / `m24b_sea` / `m24c_cave` / `m24d_cinnabar` / `m24e_mansion` | 表是单一真源；作业单写的是三个子边界，本片按实际 errand 切五个（钓竿/钓/教 + 海 + 洞穴 + 岛 + 大宅），多出来的两刀是抓档与并行的时间账 |
| 7 | `crates/firered-app/src/game.rs`（tests） | 5 条新单测（§3） | 把 Surf 的三个数字与石像状态机钉在引擎侧 |
| 8 | `scripts/content_regression.py` | 新场景 `pokemon-mansion-statue-switches`（38 → **39**） | 石像开关是数据驱动的戏，进场 |
| 9 | `scripts/playthrough-plan.json` | 加一行 `{"from": "m23_soul_badge", "until": "m24_secret_key"}`（13 → 14 段） | 新段自成一刀 |
| 10 | `scripts/playthrough-checkpoints/` | 重抓（**57 档** = 24 里程碑 + 33 子边界，manifest `status: pass`） | 本片动了 `game.rs`（tests-only）与新腿；抓档那趟 2162.6 s（36 分 3 秒） |
| 11 | `docs/TEST_REGRESSION.md` / `docs/PROGRESS.md` | m24 行、口径数字、§3 实测段 | 文档跟上表 |

**没有改动的**：`crates/` 的生产代码（本片唯一的引擎侧改动是 `game.rs` 的 tests-only 新增），
m23 及以前的任何腿码。

## 3. Surf 机制量到了什么（对/不对各写清）

### 3.1 对：下水、水面一步、上岸三步的帧数

单测 `surf_outdoors_carries_the_player_onto_route19s_sea`（`game.rs`）在 Route 19 的沙滩
(15,13) 面向南、队伍里有会 SURF 的成员、`FLAG_BADGE05_GET` 在手，从跨步菜单用 HM03：

| 量 | 数字 | 原作依据 |
|---|---|---|
| 落点 | (15,14)，即"面前那一格" | `UseSurfEffect_1` 的 `PlayerGetDestCoords` + `MoveCoords`（src/field_effect.c:2997-3006） |
| 骑乘三件套 | `surfing` / `player_riding` / `surf_blob` 一起上来 | `UseSurfEffect_1` 的 `SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_SURFING)`、`UseSurfEffect_4` 的 `FLDEFF_SURF_BLOB` |
| 水上一格 | **16 帧**（`MOVE_SPEED_NORMAL`），与陆地同速 | M266 已量的 `MOVE_SPEED_NORMAL = 16`；冲浪不改速度 |
| 上岸 | **32 帧的 special 跳**（`JumpDistance::Normal.special_frames()`），落地时骑乘三件套一起收掉 | `CreateStopSurfingTask`（src/field_player_avatar.c:597-611）+ `DoJumpSpecialSpriteMovement` 的 `duration[] = {0x20,0x20,0x40}` |
| 门槛 | 徽章（`CursorCB_FieldMove`：SURF = `FLAG_BADGE05_GET`）+ 面前是水且**玩家所在格 elevation == 3** | src/party_menu.c:3924-3928 / `IsPlayerFacingSurfableFishableWater`（field_player_avatar.c:1209-1222） |

### 3.2 对：水面的遇敌表就是 ROM 的那张

单测 `the_sea_routes_water_table_is_tentacool` 与 `route19s_beach_is_the_shores_own_fishing_spot`：
`Route19` / `Route20` / `CinnabarIsland` 三个水面槽位（各 5 档）全是 **TENTACOOL L5..40**，
水格本身的 encounter type 是 2、behavior 是可冲浪的 0x15 ✓ —— 本片实跑也是它在唱（Route 19
那一趟 3 战、Route 20 西海 2 战都是野生 Tentacool 或游泳者）。

### 3.3 对：静水布局下 B3F 的水道能过，但出口只有一条

驱动按端口自己的快照做图，找到的渡口是 (23,9)[B2F 洞的落点] → (25,13) → (25,14) →
(25,15)[elev 3 的岸] → (31,16)。水道在静水布局下仍是 elevation 1 的水，
`(25,14) → (25,15)` 正是"水 1 → 岸 3"那一步。

### 3.4 不对/端口缺口（只记，不改）

1. **走法网格看不出"方向性挡格"**：B3F 的 (28,14) 在 `map.bin` 里 collision 位是 0
   （端口的快照读作可走的 `g`），但它的 behavior 是 `MB_IMPASSABLE_NORTH`（0x32）——
   `IsMetatileDirectionallyImpassable`（src/event_object_movement.c:4889-4897）对"向南一步"
   查目标格的 `MetatileBehavior_IsNorthBlocked`，于是引擎拒绝而规划器看不见。
   本片在驱动侧用 (25,14)/(25,15) 绕开；`get_map` 快照若把 0x30..0x37 标成挡格，
   驱动就不用"被拒一步学一格"。单测 `seafoam_b3fs_bank_is_directionally_impassable` 把
   这条差异钉住了（同一格：`directionally_blocked=true`、网格读作 `g`）。
2. **调试状态没有 `surfing` / `player_riding`**（`riding` 是自行车的 `bike_riding`）：
   驱动只能拿"落点那一格在快照里是 `~`"当骑乘的凭据。端口若把这两个布尔加进 `get_state`，
   驱动侧的断言可以更强（本片没加：状态 JSON 是共享面，动它要单独一片的账）。
3. **端口的"水面步行"不需要用 HM03**：`Collide` 只看队伍里有没有会 SURF 的成员
   （M370 的模型），所以会冲浪的队伍直接走上水面也成立。本片的两处下水（Route 19 沙滩、
   Route 20 半岛）都**照原作走了跨步菜单**，但路途中"上岸再下水"没有第二次 HM03 戏——
   原作那一步也是走过去（`COLLISION_STOP_SURFING` 的反向），不算偏差。
4. **20 号水路两片海水不连通**是原作的地图事实（Bulbapedia："Rocks blocking the way,
   forcing people to travel through the Seafoam Islands"），不是端口缺口；作业单的
   "19 → 20 → 红莲镇"必须把海之洞穴的四层算进去。
5. **白屏的罚金**：本片第一次跑时在海上白屏，回来后钱包从 ¥1316 变 **0**（不是减半）。
   端口的 `do_whiteout` 走的是"prize money"那一支；原作里对训练家战败才罚钱，野生/溺水
   一类的白屏只减半。**只记**：本片的驱动侧靠"先治疗再下海"避开了它。

## 4. 实机数字

### 4.1 单腿（`--from m23_soul_badge --until m24_secret_key`）

| 趟 | 结果 | 墙钟 | 战斗 | 白屏 | 收尾 |
|---|---|---|---|---|---|
| leg1 | PASS | 55.9 s | 11 | 0 | `PokemonMansion_B1F`、money 2992、`SECRET_KEY×1`、trainers 123、`CHARIZARD 55` 86/154 |
| leg2 | PASS | 46.3 s | 11 | 0 | 同上（两趟同相：从同一档起跑、同一串输入） |
| leg3（收工前在冻结源码上复跑） | PASS | 53.4 s | 11 | 0 | 同上 |

分段（跑绿过程里的切点验证）：
- `--until m24a_kit`（钓竿 + 钓 + 教）：PASS 21.1 s。
- `--until m24b_sea`（Route 19 水面 → 20 号路东海）：PASS 24.8 s、3 战。
- `--until m24c_cave`（海之洞穴四层）：PASS 37.7 s、3 战、0 白屏、trainers 119 → 122。
- `--until m24_secret_key`（+ 红莲 + 大宅）：**PASS 55.9 s**、11 战。

### 4.2 线性抓档（权威门，`--checkpoints scripts/playthrough-checkpoints`）

- **24/24 里程碑、554 战 / 22 白屏、2162.6 s（36 分 3 秒）**、**57 档**、manifest `status: pass`、
  `reached` 列表含 m01..m24。
- m24 这一段自己耗时 **57.5 s**（2105.1 → 2162.6）：`m24a_kit` 21.4 s → `m24b_sea` 1.8 s →
  `m24c_cave` 6.5 s → `m24d_cinnabar` 6.3 s → `m24e_mansion` 20.0 s → `m24_secret_key` 1.4 s。
- 收尾状态：`PokemonMansion_B1F (5,6)`、money 4072、`SECRET_KEY×1`、trainers 122、
  `FLAG_POKEMON_MANSION_SWITCH_STATE` 立着。**这一趟的 m24 部分抽到的相位比单腿差**
  （队伍在府邸里挂过：收尾行里 CHARIZARD 0 HP、HORSEA 18 HP——腿自己的梯级把里程碑走完了，
  但那份档的 party 是"刚白屏过"的样子）。

### 4.3 并行门（`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`）

- **24/24**、590 战 / 13 白屏、**最慢段 274.3 s**（段合计 1951.1 s）、墙钟 275.1 s。
- 新段 `seg14_m24_secret_key`（`m23_soul_badge → m24_secret_key`）：**PASS 51.4 s / 11 战 / 0 白屏**。
- 计划表只加了这一行（13 → 14 段）。
- 收工前在冻结源码上复跑第二趟：**24/24**、590 战 / 13 白屏、最慢段 279.9 s、墙钟 280.9 s、
  `seg14` 53.2 s / 11 战 / 0 白屏（两趟同形）。

### 4.4 子边界的续跑检查（计划表没用到的四条路）

| 段 | 结果 | 数字 |
|---|---|---|
| `--from m24a_kit --until m24b_sea` | PASS | 1.8 s / 0 战（"已经在海上"：`surf_water` 的幂等 + `route19_sea` 直接走） |
| `--from m24b_sea --until m24c_cave` | PASS | 6.4 s / 0 战（洞口的西口→东口全程幂等） |
| `--from m24c_cave --until m24d_cinnabar` | PASS | 5.0 s / 1 战（西海→红莲镇） |
| `--from m24d_cinnabar --until m24e_mansion` | PASS | 12.3 s / 8 战（大宅的三次石像 + 两层训练家） |
| `--from m24e_mansion --until m24_secret_key` | PASS | 1.5 s / 1 战（只剩那颗球；`trainers` 断言在这个入口下按 boot 值算） |

## 5. 抓档对拍（与抓前快照逐字段）

抓前的 52 个文件（51 档 + manifest）备在 `/tmp/m1055/ckpt-before/`（引擎 `136c814a`，即 M1054 之后
但**没有本片的腿**），抓后 57 档 + manifest：

- **m01/m02：逐字节相同**（本片改动在它们之后才起作用）。
- **m04..m22d 共 44 档：只有 `play_frames` 动**（另一个字段是 `vars` 里多出的
  `VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE = 0` —— 那是 **M1054 的引擎改动**
  （`do_whiteout` 清这个 var，`game.rs:16104-16105`）留下的账：旧档是 M1053 时代抓的，
  没有这个 var；本片重抓前只要有一次白屏就会写上它。**不是本片的差异**）。
- **m03：只有上面那个 var**（这一档之前正好白屏过一次）。
- **m23a_out / m23b_kit / m23c_maze / m23_soul_badge 四档**：除 `play_frames` 外还差
  `total_steps`（+2 步）与 `party`（CHARIZARD 的 `exp` +903、`friendship` −1、`hp` 1）、
  `VAR_POISON_STEP_COUNTER` / `VAR_RESULT`。**归因**：这四档是 m23 那条腿自己的产物，
  而 M1054 改过 m23 的尾巴（`safari_house_out` 换成原作的出园戏：多两个框、走位不同），
  步数与人物的 EXP/毒计数因此比 M1053 时代那份档多走了一点点；四档之间彼此自洽
  （步数递增 21540 → 21794 → 21957 → 22265 对 21542 → 21796 → 21959 → 22267，全程 +2）。
  **本片的腿码没有动 m23 及以前任何一步**（改动只在 `walk`/`bfs`/`nav_to` 的新参数、
  `spray_repel`/`cure_poison` 的兜底与 m24 段本身）。
- **新增 6 档**：`m24a_kit` / `m24b_sea` / `m24c_cave` / `m24d_cinnabar` / `m24e_mansion` /
  `m24_secret_key`；另外 `m22_surf_hm` 之后的所有里程碑档的 sha256 随 `play_frames` 一起动了。

结论：**没有一处无法归因的状态漂移**；`m04..m22d` 那 44 档是"只有帧数动"，
`m03` 只多了 M1054 的 var，`m23*` 那四档的差是上一片（M1054）的引擎改动 + 那条腿自己
步数账的后果，都不是本片的腿码造成的。

## 6. 门控

| 门 | 数字 | 证据 |
|---|---|---|
| app 单测 | **1546 passed / 0 failed / 11 ignored**（基线 1541 + 本片新增 5） | `/tmp/m1055/gates/app_tests.txt` |
| data 单测 | **322 passed / 0 failed** | `/tmp/m1055/gates/data_tests.txt` |
| 内容回归 | **39/39 pass**（62.4 s；38 + 新 `pokemon-mansion-statue-switches`） | `/tmp/m1055/content/report.json` |
| oracle | **79 场景、严格（`strict_ok: true`）、逐张 pass**；全库残差合计 **2 px**（唯一非零就是 `battle_transition_trainer` 那 2 px 老账）；注错校准 **`calibration_ok: true`**、**902.5 s** | `/tmp/m1055/oracle/report.json`、`/tmp/m1055/gates/oracle.log` |
| playthrough 单腿 | m23_soul_badge → m24_secret_key **PASS ×2**（55.9 / 46.3 s、11 战、0 白屏；收工前冻结源码上再跑一趟 53.4 s、11 战、0 白屏） | `/tmp/m1055/leg-full/`、`/tmp/m1055/leg2/`、`/tmp/m1055/leg3/` |
| playthrough 并行 | **24/24**、590 战 / 13 白屏、最慢段 274.3 s、墙钟 275.1 s、exit 0；`seg14_m24_secret_key` 51.4 s / 11 战 / 0 白屏；收工前冻结源码复跑一趟 **24/24**（最慢段 279.9 s、墙钟 280.9 s、`seg14` 53.2 s） | `/tmp/m1055/gates/parallel.log`、`/tmp/m1055/gates/parallel2.log`、`/tmp/m1055/parallel/` |
| 线性抓档 | **24/24**、554 战 / 22 白屏 / 2162.6 s、57 档、manifest `status: pass` | `/tmp/m1055/capture/first-clear-report.json` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、31 分 44 秒、exit 0** —— app 53 s、data 3 s、content 58 s（**39/39**）、oracle 972 s（79 场景严格）、playthrough 247 s（**24/24**）、move_anim 四层自检 17 s、其余全 PASS、`blocking` REPORT | `/tmp/m1055/battery/`、`/tmp/m1055/battery-run.log` |

**父代理复核（抓档对拍，逐字段）**：57 档里 **45 档只有 `play_frames` 动、2 档逐字节相同**；
`vars` 表**多了一行** `VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE = 0`（M1054 新加的
var，旧档里没有），把这一行排除后**只剩 4 档真实差异，全在 m23 那一组**
（`m23a_out`：+2 步 / +41 帧；`m23b_kit` / `m23c_maze` / `m23_soul_badge`：步数与帧数小幅偏移，
`soul_badge` 的 party[0] +903 exp、三只友谊 −1）——那是 **M1054 把出园改成走原作戏**
（换掉 M1053 的"答 NO 绕法"）之后，从那一刻起的走位/RNG 相位挪了一点，KOGA 那一仗的账
跟着变；不是本片引入，也不是状态漂移。除此之外**没有任何真实差异**。

## 7. 端口缺口与遗留

1. §3.4-1 的"方向性挡格不进网格"（驱动侧绕开，快照层没动）。
2. §3.4-2 的 `surfing` / `player_riding` 不进调试状态。
3. §3.4-5 的白屏罚金口径（本片只记）。
4. 本片**没去**海之洞穴 B4F：静水布局下 B4F 的水道与四座楼梯不在本片的路上（Articuno
   与 B4F 的道具留给以后的片）；B1F/B2F 的石头（`pushable_boulder`）也没推——不需要。
5. m25 的入口状态：玩家停在 B1F (5,6) 一带、SECRET_KEY 在手、`FLAG_POKEMON_MANSION_SWITCH_STATE`
   立着、红莲的中心是最后一次治疗点；红莲道馆（Blaine）与火山徽章留给下一片。
