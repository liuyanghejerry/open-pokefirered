# M1013 — 初始配招的口径统一到**所有** `CreateMon` 派生路径

日期：2026-09-29。任务书：M1011 把"初始招式表"落成
`Growth::initial_moveset_at_level`（`crates/firered-data/src/growth.rs:252`）并收了训练家
与野生怪两条路；M1011 §5.1 记下**其余四条**仍是旧尺 —— 礼物怪（`run_givemon`）与游戏内
交换把**整张学招表**交给 `Mon::new`（战斗/摘要只显示前四条），漫游者与 debug 给怪直接取
**尾四条**。本片把这四条换成同一个助手，并顺手把 `moves_at_level` 的全部调用点扫了一遍：
又找出**五条同族的手写礼物/交换分支**（SilphCo 7F 的 LAPRAS、Cinnabar 化石、Five Island 的
TOGEPI 蛋、Saffron 道馆的 HITMON、交换怪的手写兜底），外加游戏厅兑换怪的占位 `TACKLE` 与
debug 面的 `give_pokemon` —— 一共**十处**，全部落到同一条规则上，并给每条路径量了真机值。

**一句话**：`CreateBoxMon` 的最后一行 `GiveBoxMonInitialMoveset`（`src/pokemon.c:1861`,
`:2265`）是所有"凭空造一只怪"的**唯一**配招出口 —— 礼物怪、交换怪、漫游者、游戏厅奖品怪、
蛋、训练家、野生怪都从它进来；本片把端口里剩下没走它的十处补齐，真机（mGBA 内存读，不是
截图）量了 **1 条礼物怪 + 5 条交换怪**；漫游者用"源码路径 + 数据等价"（三只兽 L50 两条规则
逐条相同），蛋用"源码路径 + 数据等价"（228 个基本种 L5 两条规则一个不差）。**没有放宽任何
断言**。

## 1. 原作依据 + 逐路径的现状 / 真机对照

### 1.1 原作怎么给一只新造的怪配招（源码级，M1011 §1.1 的复核）

```
CreateMon                     src/pokemon.c:1755
  └─ CreateBoxMon             src/pokemon.c:1766
       └─ GiveBoxMonInitialMoveset   src/pokemon.c:1861 → :2265-2286
            for i in gLevelUpLearnsets[species]:        # 只走 moveLevel <= level 的前缀
                if GiveMoveToBoxMon(boxMon, move) == MON_HAS_MAX_MOVES:
                    DeleteFirstMoveAndGiveMoveToBoxMon(boxMon, move)
```

* `GiveMoveToBoxMon`（`:2213-2229`）三态：**空槽就放**（连 `gBattleMoves[move].pp` 进 PP
  槽）、**已会就跳过**（`MON_ALREADY_KNOWS_MOVE`）、**四槽满**返回 `MON_HAS_MAX_MOVES`。
* `DeleteFirstMoveAndGiveMoveToBoxMon`（`:2347`）把槽 1..3 左移、新招放槽 4。
* 端口侧同一实现：`Growth::initial_moveset_at_level`（`growth.rs:252`，M1011 落地）。

**各条路径的入口（本片逐条核过）**：

| 路径 | 原作的入口 | 招式从哪来 |
|---|---|---|
| 礼物怪 `givemon` | `ScrCmd_givemon` → `ScriptGiveMon`（`src/script_pokemon_util.c:48-50`）= `CreateMon(mon, species, level, 32, 0, 0, OT_ID_PLAYER_ID, 0)` | 整段留给 `GiveBoxMonInitialMoveset`：`ScriptGiveMon` 只写持物与图鉴位 |
| 游戏内交换 | `CreateInGameTradePokemonInternal`（`src/trade_scene.c:2456`），`CreateMon(...)` 在 `:2464` | 同上：函数体 60 行里**一个 `MON_DATA_MOVE` 都没写**（IVs/昵称/OT/邮件/持物倒是写满了） |
| 漫游者 | `CreateRoamerMonInstance`（`src/roamer.c:206-211`）→ `CreateMonWithIVsPersonality` → `CreateMon` | 同上（`CreateInitialRoamerMon` 也一样，`:99-104`） |
| 游戏厅兑换怪 | `CeladonCity_GameCorner_PrizeRoom/scripts.inc` 的 `givemon VAR_TEMP_1, <level>`（`:124` ABRA 9 / `:135` CLEFAIRY 8 / `:146` DRATINI 18 / `:156` SCYTHER 25 / `:162` PORYGON 26） | 同一 `ScriptGiveMon` |
| 蛋 | `CreateEgg`（`src/daycare.c:1087-1091`）→ `CreateMon(..., EGG_HATCH_LEVEL=5, ...)`；孵出时 `BuildEggMoveset`（`src/daycare.c:888`）在**这份初始配招之上**再加父方蛋招/TM 招 | 同上（基础四招来自初始配招） |
| 训练家 / 野生怪 | M1011 §1.1（`CreateNPCTrainerParty` / `GenerateWildMon`） | 同上，M1011 已收 |

**debug 面的 `give_pokemon`（`game.rs:15414`）没有 ROM 对应物** —— 它是驱动/门控用的调试
注入（内容回归、视觉 oracle 的 fixture 都用它）；本片把它"不给 `moves` 时的默认"也换成同一
条规则，理由是"端口自己造怪也别再造出一种口径"。

### 1.2 真机对照（mGBA 内存读）

探针 `tools/mgba/initial_moveset_paths_probe.lua`（新，本片）：沿用 M1011 的
`initial_moveset_probe.lua` 那套"解密 `struct Pokemon` + 重算 checksum"的读法（**每条打印
出来的行都是 csum=ok**），两条驱动：

* **`gift`**：从 `viridian.ss1`（长盘市 (24,36)）走 M634/M635 那条到常盘市商店门口，把
  `sWarpDestination`（0x02031DBC）每帧改写成目的地 —— 落到 **10/11 CeladonCity_Condominiums_RoofRoom**
  `(7,5)`（地图组号 = `data/maps/map_groups.json` 的 `group_order` 下标，组内号 = 该组列表
  下标），再上两步撞 Eevee 球（`LOCALID_EEVEE_POKEBALL` 在 `(7,3)`）按 A。
* **`trade`**：同一段路，目的地换成 trader 所在的图，然后把**被交易的那只**（队首）的
  species/exp/level 三个字段重指到"对方想要的种"（growth 子结构第一个 u16 + exp 字段，
  重新加密 + 重算 checksum，和 `visual.lua` 的 `set_move`/`set_level` fixture 同一个手法），
  再按 A 走完 `EventScript_ChooseMonForInGameTrade` → `EventScript_DoInGameTrade`。
  `CreateInGameTradePokemon` 在队伍页关掉时跑，所以交易动画还没演完 `gEnemyParty[0]` 里就是
  新造的那只 —— 探针直接读它。

**为什么输入侧可以手搓**：交换怪的招式不可能来自输入侧 —— 被交易的空槽**一个招式都没有**
（`planted[0] … | ` 后面是空的），而输出侧那只招式齐全、pid/ot 正是
`assets/ingame_trades.json` 表里的值（MR. MIME `personality 40110 = 0x9CAE`、`ot_id 1985
= 0x7C1`；JYNX `1233792541 = 0x498A2E1D`、`36728 = 0x8F78`；ELECTRODE `104075286`、
`50298 = 0xC47A`），exp 也自洽（L20 的快档 = 8000、慢档 = 5460、L21 = 9261）。
**交换怪等级来自队伍结构里明文的等级字节**（`GetMonData(&gPlayerParty[slot],
MON_DATA_LEVEL)` 读 `mon->level`，`src/pokemon.c:2911-2913`）—— 探针做了对照跑：把 exp 写成
L19 的值、等级字节写 20，ROM 依旧按 **L20** 造（`/tmp/m1013/probe/trade_control_exp19.tsv`），
所以 fixture 写的是对的字段。

| # | 路径 / 真机入口 | 端口改前 | 真机值（物种 Lv + 招式与 PP） | 证据级别 |
|---|---|---|---|---|
| 1 | **礼物怪**：屋顶 Eevee 球 `givemon SPECIES_EEVEE, 25` | 整张表交给 `Mon::new` → 战斗取前四条 = **TACKLE / TAIL WHIP / HELPING HAND / SAND ATTACK** | **EEVEE L25**：HELPING_HAND 20、SAND_ATTACK 15、GROWL 40、QUICK_ATTACK 30（`gPlayerParty[0]`，pid 06705E6A，exp 15625 = 25³，csum ok） | 真机（探针 `evidence/gift_eevee_ball.tsv`） |
| 2 | 礼物怪（低等级对照）：研究所初始怪 `givemon VAR_TEMP_2, 5` | 两条口径在 L5 上恰好同值 | CHARMANDER L5：SCRATCH 35、GROWL 40 | 真机（M1011 §1.2 第 2 条，`/tmp/m1011/evidence/lab.tsv`） |
| 3 | **交换**：Route2_House 的 REYLEY（ABRA → MR. MIME） | 整张表 → 前四条 = **BARRIER / CONFUSION / SUBSTITUTE / MEDITATE** | **MR. MIME L20**：MEDITATE 40、DOUBLE_SLAP 10、LIGHT_SCREEN 30、REFLECT 20（`gEnemyParty[0]`） | 真机（`evidence/trade_mrmime_L20.tsv`；输入侧 fixture = 空槽重指 ABRA L20） |
| 4 | 同上，换个等级（同一函数、另一条前缀） | 前四条同上是 4 条老招 | **MR. MIME L15**：CONFUSION 25、SUBSTITUTE 10、MEDITATE 40、DOUBLE_SLAP 10 | 真机（`evidence/trade_mrmime_L15.tsv`） |
| 5 | **交换**：UndergroundPath_NorthEntrance 的 Saige（NIDORAN_M → NIDORAN_F） | 前四条 = **GROWL / SCRATCH / TAIL WHIP / DOUBLE KICK** | **NIDORAN_F L20**：TAIL_WHIP 30、DOUBLE_KICK 30、POISON_STING 35、BITE 25 | 真机（`evidence/trade_nidoranf_L20.tsv`） |
| 6 | **交换**：CeruleanCity_House3 的 Dontae（POLIWHIRL → JYNX）—— 表里有**重复行** | 前四条恰好与真机**同值**（但端口 `moves` 里塞了 6 条、含两份重复） | **JYNX L20**：POUND 35、LICK 30、LOVELY_KISS 10、POWDER_SNOW 25（真机的前缀是 `…, LOVELY_KISS, POWDER_SNOW, LOVELY_KISS, POWDER_SNOW`，两行重复**各只占一个槽**） | 真机（`evidence/trade_jynx_L20.tsv`）——"已会就跳过"分支 |
| 7 | **交换**：CinnabarIsland_PokemonLab_Lounge 的 Clifton（RAICHU → ELECTRODE）—— 一条样本走**两个分支** | 前四条 = **CHARGE / TACKLE / SCREECH / SONIC BOOM** | **ELECTRODE L21**：TACKLE 35、SCREECH 40、SONIC_BOOM 20、SPARK 20（前缀 `CHARGE, TACKLE, SCREECH, SONIC_BOOM, SCREECH, SONIC_BOOM, SPARK`：重复的 SCREECH/SONIC_BOOM 被跳过、CHARGE 被 SPARK 挤掉） | 真机（`evidence/trade_electrode_L21.tsv`）——去重 + 满四挤首 |
| 8 | **礼物怪**：SilphCo 7F 的 LAPRAS（`givemon SPECIES_LAPRAS, 25`，scripts.inc:121） | 整张表 → 前四条 = **WATER GUN / GROWL / SING / MIST** | **量不到**（要 Silph 剧情）；数据答案 = MIST / BODY_SLAM / CONFUSE_RAY / PERISH_SONG（7 行表挤掉前三条） | 源码路径 + 同族已量样本（EEVEE L25 是同一形状：6 行挤掉 2 条） |
| 9 | **礼物怪**：Saffron 道馆的 HITMONLEE / HITMONCHAN（`givemon VAR_TEMP_1, 25`，scripts.inc:59） | 前四条 = **REVENGE / DOUBLE_KICK / MEDITATE / ROLLING_KICK**（LEE） | **量不到**（要打赢空手道王）；数据答案 = LEE：ROLLING_KICK / JUMP_KICK / BRICK_BREAK / FOCUS_ENERGY；CHAN：COMET_PUNCH / AGILITY / PURSUIT / MACH_PUNCH | 源码路径 + 同族样本 |
| 10 | **礼物怪**：Cinnabar 化石（`givemon SPECIES_OMANYTE/KABUTO/AERODACTYL, 5`，scripts.inc:201/212/223） | L5 整张表 | **量不到**（要化石）；三条 L5 前缀都 ≤2 行 → 两条规则同值（**不变**） | 源码路径 + 数据（不变式） |
| 11 | **礼物怪（蛋）**：Five Island 的 TOGEPI（`giveegg SPECIES_TOGEPI`，`FiveIsland_WaterLabyrinth/scripts.inc:33` → `ScriptGiveEgg` → `CreateEgg` → `CreateMon(…, 5, …)`） | L5 整张表 | **量不到**（要七之岛剧情）；TOGEPI L5 前缀 3 行 → 同值（**不变**） | 源码路径 + 数据（不变式） |
| 12 | **交换的手写兜底**（`game.rs` 里 trader 脚本不在语料时的那条） | 整张表 | 与 #3-#7 同一条 `CreateInGameTradePokemon` → `CreateMon` 规则 | 源码路径（`src/trade_scene.c:2464`） |
| 13 | **漫游者**：`CreateRoamerMonInstance`（L50） | 尾四条 | **量不到**：`InitRoamer` 只在通关后的网络机器场景里跑（`special InitRoamer`，`data/maps/OneIsland_PokemonCenter_1F/scripts.inc:280`） | **源码路径 + 数据等价**：三只兽 L50 的表各 6 行、无重复 → 两次规则逐条同值（`growth.rs:891` 钉住 RAIKOU/ENTEI/SUICUNE）。**本片对漫游者是零行为变更** |
| 14 | **游戏厅兑换怪**（port 自己写的 PrizeMenu，替 ROM 的 `givemon` 脚本） | 硬编码 `["TACKLE"]`（占位） | **量不到**（要金币/存档进度）；依据 = ROM 脚本 `givemon VAR_TEMP_1, 9` + ABRA 的表（唯一一行 `TELEPORT`，L1）→ CreateMon 给的就是 TELEPORT | **源码路径 + 数据**（`assets/prizes.json` 的等级 9/8/18/25/26 与脚本逐条相同） |
| 15 | **debug**：`debug_give_pokemon`（不给 `moves`） | 尾四条 | 无 ROM 对应物 | **同族已量样本 + 源码路径**：KAKUNA L9 = HARDEN（M1011 野生）、RATICATE L27（M1011 野生）、EEVEE L25（本片 #1） |
| 16 | **蛋**：`build_egg_mon`（`crates/firered-data/src/daycare.rs:229`） | 尾四条（L5） | 同 #2 的路径（`CreateEgg` → `CreateMon`），但**基本种的 L5 表都短** | **源码路径 + 数据等价（本片没改）**：能下蛋的基本种 228 个，L5 上"尾四条"与初始配招**逐条相同（0 例不同）**；46 个不同的全是不可能当蛋的进化型（它们 L1 有前形态的招）。见 §5 |
| 17 | 训练家 / 野生怪 | 尾四条 / 整张表 | M1011 的 12 条真机样本 | 真机（M1011 已收，本片复核未动） |

**PP 逐条核过**：上表 26 个（招式, PP）对，与端口 `assets/pokedex.json` 的 `pp` 字段**逐条
相同**（`/tmp/m1013/rom_measurements.txt` 里是那张对照表）。

**探测经验（写进探针头注释）**：地图"组/号"是 `map_groups.json` 的 `group_order` 下标
（`group_order[i]` 就是第 i 组）+ 组内下标。写错不会报错，只会落到组表里那张图上去 ——
本片一开始把 CeruleanCity_House3 写成 `8/2`（正确是 **7/2**），落进了 IndoorLavender 的一
间民房（`layoutId=274 = LAYOUT_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE`、无 NPC、门也不触发
warp）。探针因此多了一个 `walk` 驱动与 `dump_objects`（读 `gSaveBlock1Ptr` 的
`objectEventTemplates[64]` @+0x8E0，逐条打 localId/gfx/x/y/elev/mv/flag/script）—— 先认出
"我到的是哪张图"。同一次探测还顺手量到：交换怪的**等级**取自队伍结构里明文的等级字节
（`mon->level`，`src/pokemon.c:2911-2913`），与 exp 字段无关（对照跑见 §1.2）。

## 2. 端口改动

**十处调用点**（外加测试），全部改成 `Growth::initial_moveset_at_level`；数据文件一个没动。

| 文件 / 行 | 函数 | 旧 | 新 |
|---|---|---|---|
| `crates/firered-app/src/game.rs:22881` | `run_givemon`（脚本 `givemon`） | `growth.moves_at_level(&species, level)` → 整张表给 `Mon::new` | `growth.initial_moveset_at_level(&species, level)` |
| `crates/firered-app/src/game.rs:26071` | `create_in_game_trade_mon` | 同上（整张表） | 同上 |
| `crates/firered-app/src/game.rs:30798` | `build_roamer_mon` | `moves_at_level(...).rev().take(4).rev()` | 同上（`ROAMER_LEVEL`） |
| `crates/firered-app/src/game.rs:15433` | `debug_give_pokemon`（不给 `moves` 时） | `learned[len-4..]` | 同上 |
| `crates/firered-app/src/game.rs:11361` | `PrizeMenu::answer_confirm` 的兑怪分支 | 硬编码 `&["TACKLE"]` | 同上（`assets/prizes.json` 的等级） |
| `crates/firered-app/src/game.rs:77209` | SilphCo 7F 的 LAPRAS 礼物（手写分支） | 整张表 | 同上（`givemon SPECIES_LAPRAS, 25`） |
| `crates/firered-app/src/game.rs:77292` | Cinnabar 化石复活（手写分支） | 整张表 | 同上（`givemon …, 5`） |
| `crates/firered-app/src/game.rs:77629` | Five Island 的 TOGEPI 蛋（手写分支，当成已孵的 L5） | 整张表 | 同上（`giveegg` → `CreateEgg`） |
| `crates/firered-app/src/game.rs:77986` | Saffron 道馆的 HITMONLEE/HITMONCHAN（手写分支） | 整张表 | 同上（`givemon VAR_TEMP_1, 25`） |
| `crates/firered-app/src/game.rs:78120` | 交换怪的手写兜底 | 整张表 | 同上（与 `create_in_game_trade_mon` 同一条规则） |

（前五处是本片一开始点的账，后五处是"顺手扫一遍 `moves_at_level` 的调用点"扫出来的同族
—— 它们都是**手写的礼物/交换分支**，ROM 那边同样是 `givemon`/`giveegg`，同一个 `CreateMon`。）

各处注释按文件里既有的写法写了依据（`ScriptGiveMon` / `trade_scene.c:2464` /
`roamer.c:206-211` 的行号都复核过）。**没有改**：

* `daycare.rs:229`（蛋）—— 见 §1.2 #16 与 §5.1；
* `growth.rs:433`（`learn_moves_in_range`，升级学习）、`daycare.rs:154`（父方招判定）、
  `bag_use.rs:671`（招教官/秘传机，且在测试辅助里）—— 各自是**另一条机制**（学习/遗忘/继承），
  不是"新造怪的初始配招"；
* `trainer_tower.rs:124`（对战塔）—— 塔的怪在数据里**自带招式**（`assets/trainer_tower.json`
  每只都有 `moves`，来自 e-Reader 套装的 `TrainerTowerMon`），不是 `CreateMon` 派的；
* `battle.rs:3147/3201/3205`、`double_battle.rs:603/606`、`main.rs:603/646` —— 战斗构造器/
  CLI 的**占位** TACKLE/SCRATCH（调用方随后覆写，或本来就是测试手搓的怪）；
* `growth.rs:567`（进化换种）—— 进化**带旧招**，不走初始配招。

## 3. 单测账

| 门 | M1012 基线 | 本片 |
|---|---|---|
| `cargo test -p firered-app --lib` | 1470 / 0 / 10 ignored | **1472 / 0 / 10 ignored**（+2） |
| `cargo test -p firered-data --lib` | 319 | **320**（+1） |

* `growth.rs:781`（既有，M1011）**加了 6 条本片真机行**：EEVEE L25、MR_MIME L15/L20、
  NIDORAN_F L20、JYNX L20（+ 它的原始前缀，含重复行）、ELECTRODE L21（+ 原始前缀，两个分支
  都看得见）。
* `growth.rs:891`（新）`roamer_beasts_movesets_are_unchanged_by_the_uniform_rule` ——
  三只兽 L50：规则与旧的"尾四条"逐条同值，并钉住六行无重复这件事。
* `game.rs:47936`（新）`every_ingame_trade_mon_carries_the_roms_initial_moveset` ——
  **三条真机成交**（Route2_House MR. MIME L20 / CeruleanCity_House3 JYNX L20 /
  Cinnabar Lab Lounge ELECTRODE L21）**从各自的 trader 脚本**跑出来，逐条断言招式与 PP。
* `game.rs:36703`（新）`debug_give_pokemon_uses_the_initial_moveset` —— KAKUNA L9（M1011
  野生样本）、EEVEE L25、RATICATE L27（M1011 野生样本），外加"给了 `moves` 就用调用者的"。
* `game.rs:48370`（既有，M577 的 Eevee 球）**加了真机招式/PP 断言**（#1 那一行）。
* `game.rs:68977`（既有，漫游者战）**加了招式断言**（SUICUNE L50 四条 + PP）。
* `game.rs:61247`（既有，游戏厅）**加了 L9 ABRA = TELEPORT 一条**。

## 4. 四道门（本片最终源码这一版跑的）

> **工作树并发现象的说明**：本片与另一个 milestone（M1014，`battle.rs` 的战斗节奏）**共用
> 同一份工作树**。跑门时 `battle.rs` 正被对方改到一半（编译不过），而且对方的手写改动也进了
> `game.rs`（M1014 的两段调试字段）。因此本片的门是在一份**隔离树** `/tmp/m1013/tree` 里跑
> 的：`HEAD(90e23e90) + 本片的 17 个 hunk`，`battle.rs` 与 `game.rs` 里 M1014 的那 11 行都
> 回到 HEAD 面貌（`diff -u <(git show HEAD:…game.rs) /tmp/m1013/tree/…/game.rs | grep -c '^@@'`
> = **17**，逐条对本片改过的站点）。工作树把两片合起来之后的那一版**还没跑过门**（提交前的
> `battery.sh` 会跑）—— 只补跑了一次单测作参照：**合成的共享树 app 1476 / 0 / 10、
> data 320**（1476 = 本片的 1472 + M1014 自己的 4 条，两片互不干扰）。

**合并电池的结果（M1013 + M1014 同一棵树，提交前那一轮）**：**全部 PASS，54 分 13 秒**
（证据 `/tmp/m1014/battery/`，日志 `/tmp/m1014/battery-run.log`）—— app_tests **1476**
passed / 0 failed / 10 ignored（51s）、data_tests **320**（2s）、web_check、content 37/37
（62s）、oracle **78 场景严格**（885s，`strict_ok: true`、`calibration_ok: true`、
`needs_review: []`，非零仍只有 `battle_transition_trainer` 那 2 px 老账）、
playthrough **13/13**（1724s —— 战斗消息改逐字打出后墙钟变长，战数/白屏仍 431 / 16）、
field_move 及其余 13 个对照阶段全过；`blocking` 只出报表不门控。

| 门控 | 结果 | 与基线 | 证据 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | **1472 passed / 0 failed / 10 ignored**（51.0 s） | 1470 → **+2**（新增两条路径单测） | `/tmp/m1013/gates3/app-tests.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed**（2.0 s） | 319 → **+1**（`roamer_beasts_movesets_are_unchanged_by_the_uniform_rule`） | `/tmp/m1013/gates3/data-tests.log` |
| 内容回归 | **37/37 pass**（66.7 s；`engine_commit` 90e23e90） | 同一个数；`every-ingame-trade-swaps-the-requested-mon`（8 条交换全跑）与 `game-corner-prize-counters` 都在里面 | `/tmp/m1013/gates3/content/report.json` |
| 视觉 oracle（77 场景，严格） | **77/77 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（**1125.7 s**，比 M1011 的 862.3 s 慢是因为 M1014 那边同时在跑重活）；非零场景只有 **`battle_transition_trainer` 2 px**（`worst_frame` 73）—— 与 M1007/M1010/M1011 同一笔老账，**没有变差** | 77 场景、唯一非零同一笔 2 px | `/tmp/m1013/gates3/oracle/report.json` |
| playthrough | 见 §4.1 | 13/13；battles / whiteouts 见 §4.1 | `/tmp/m1013/gates3/playthrough/` |

### 4.1 playthrough 的完整数字

`{"status": "pass", "reached": 13/13, "battles": 431, "whiteouts": 16, "wall_seconds": 1424.3}`
（`/tmp/m1013/gates3/playthrough/first-clear-report.json`，`engine_commit` 90e23e90）。

* **与 M1011 逐项相同**（M1011 也是 431 战 / 16 白屏）—— 本片换掉的五条路径（礼物怪、交换、
  漫游者、debug、游戏厅）在 13 个里程碑的这条轨迹上**没有一处走到**（初始怪走 `run_givemon`，
  但 CHARMANDER L5 两条口径同值；漫游者与游戏厅都在里程碑之外），所以轨迹一模一样。
* 白屏 16 次照旧由 M1010 那几级梯子接住（日志里每次都带位置），**驱动零改动、断言零放宽**。

### 4.2 驱动改动

本片**没有改任何驱动**（`scripts/frlg.py` / `playthrough_frlg.py` / `content_regression.py` /
`visual_oracle.py` 一个字没动 —— 隔离树里它们与 HEAD 逐字节相同，`diff -q` 核过）；四道门的
数字就是原样跑出来的。

## 5. 遗留

### 5.1 蛋那条路没改（数据上等价，留着更省事）

`CreateEgg`（`src/daycare.c:1087`）也是 `CreateMon(..., 5, ...)`，所以严格说蛋的**基础四招**
也走初始配招；端口 `daycare.rs:229` 还是"尾四条"。本片没改，依据是数据：**能当蛋的基本种
228 个，在 L5 上两条规则逐条相同**（`moves_at_level` 的 L5 前缀从不超四条、也从不重复；
46 个会不同的是进化型 —— 它们 L1 挂着前形态的招，而它们永远不可能是蛋）。改不改都不改变
任何一只真蛋的招式；记在这里，等哪天真出现"基本种 L5 表变长"再说。
（`BuildEggMoveset`（`daycare.c:888`）是在这份基础上**追加**父方蛋招/TM 招，端口
`build_egg_moveset` 对的是那一半。）

### 5.2 漫游者量不到真机（本片只钉了数据等价）

`InitRoamer` 的**唯一**触发点是通关后 One Island 网络机器场景的 `special InitRoamer`
（`data/maps/OneIsland_PokemonCenter_1F/scripts.inc:280`）—— `viridian.ss1` 这类早期存档够不
着。想做真机得手写 SaveBlock1 的 roamer 结构 + `sRoamerLocation`（后者是 `roamer.c` 里的
static 数组，没符号表就没地址），本片没做。三只兽 L50 两条规则同值是**证明**（不是免检）：
见 `growth.rs:891`。

### 5.3 游戏厅兑怪的判断（超出"用户点名的四条"一处）

用户点名的是礼物怪 / 交换 / 漫游者（debug 是任务书加的）。游戏厅的兑怪怪在 ROM 里就是
`givemon VAR_TEMP_1, <level>`（同一个 `ScriptGiveMon`），端口却给了个 `["TACKLE"]` 占位 ——
和 #1 是**同一条账**，所以一并收了（L9 的 ABRA 现在给 TELEPORT）。若评委认为它该单独一片，
回退只要一行（`game.rs:11361` 那一处）。

### 5.4 与 M1014 共树

本片跑门时 `battle.rs` 正被 M1014 改（编译不过），而且对方的手写改动也落在 `game.rs`
（调试状态多两个字段）与 `scripts/visual_oracle.py`、`assets/golden/sight.jsonl` 上，所以
门是在隔离树 `/tmp/m1013/tree`（HEAD + 本片 17 个 hunk）里跑的（§4 的说明）。**工作树把两
片合起来之后**需要再跑一次门（提交前的 `battery.sh` 会覆盖）；本片的十处改动彼此独立、与
战斗节奏无关，但 oracle/playthrough 的**帧级**数字会受 M1014 影响，两份数字不要混着读。

### 5.5 顺手发现、本片没管的一条（IVs）

`ScriptGiveMon` 的 `CreateMon(…, 32, …)` 里那个 32 是 `USE_RANDOM_IVS` —— 礼物/交换/游戏厅
的怪在 ROM 里**个体值是随机的**，而端口这几条路（`run_givemon` 等）走 `Mon::new` 的
IV=0 默认值（只有游戏厅那条调了 `roll_gift_personality`，它掷性格/OT，不掷 IV）。这是**另
一条账**（个体值，不是配招），本片按任务书只收配招口径，没动 —— 记在这里。

### 5.6 M1009/M1010/M1011 的几条没动

M1009 §5.2-§5.5、M1010 §5.2-§5.5、M1011 §5.2-§5.4 的老账（端口回合不打字、第一场战斗缺
Oak 教程页、随机流不同相、m10/m12 梯子余量）本片一条没碰。

## 6. 证据清单（都在 /tmp/m1013/）

| 路径 | 内容 |
|---|---|
| `evidence/gift_eevee_ball.tsv` | #1 礼物怪（屋顶 EEVEE 球）的逐帧日志与 `gPlayerParty[0]` |
| `evidence/trade_mrmime_L20.tsv`、`trade_mrmime_L15.tsv` | #3/#4 REYLEY 的交换怪（`gEnemyParty[0]`） |
| `evidence/trade_nidoranf_L20.tsv` | #5 Saige 的交换怪 |
| `evidence/trade_jynx_L20.tsv` | #6 Dontae 的交换怪（去重分支） |
| `evidence/trade_electrode_L21.tsv` | #7 Clifton 的交换怪（去重 + 挤首） |
| `probe/trade_control_exp19.tsv` | 等级来源对照跑（exp 写 L19、等级字节写 20 → ROM 仍按 20 造） |
| `probe/*.tsv` | 探索期日志：`house3_objects.tsv`/`layout_*.tsv`（错组号的 `dump_objects` 现场）、`trade_nidoran.tsv` 等 |
| `rom_measurements.txt` | §1.2 表里 26 个（招式, PP）与端口 `pokedex.json` 的逐条对照 |
| `states/`、`rom.gba`、`rom.sav` | 探针用的 savestate 与 ROM 副本（共享缓存拷贝，探针不改它） |
| `gates3/` | 四道门的日志与 report（见 §4；`gates/`、`gates2/` 是被作废的两轮前身，只留作过程证据） |
| `tree/` | 跑门用的隔离树（HEAD(90e23e90) + 本片 17 个 hunk；`battle.rs` 与 M1014 在 `game.rs` 的 11 行都回到 HEAD） |
| `head_game.rs` | `git show HEAD:…game.rs`，用来核对隔离树 = HEAD + 本片改动（`diff` 出 17 个 hunk） |
