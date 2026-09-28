# M1010 — 训练家栏 `.moves` 为空时按等级学招（把 playthrough 带回全绿）

日期：2026-09-28。任务书：把 M1009 §5.1 量到、写好、又按"四道门全绿"**撤掉**的那条修复
重新落地（`TrainerDb::build_party` 在训练家怪的 `.moves` 为空时按学招表补招），并把
`playthrough_frlg.py` 带回 13/13。断言（13 个里程碑）一条没放宽 —— 改的全是驱动"一个玩家
会做的事"（补球、补药、白屏后从精灵中心重新规划、喷雾还有效时不再喷）。

**一句话**：端口里 1341/1754（76.5 %）的训练家怪终于有了招（真机 `CreateMon` →
`GiveBoxMonInitialMoveset` 的行为），而那次"一带上就红"的 playthrough 是**驱动侧一串真
bug** 挡着的 —— 白屏被 `nav_to` 当成"地图变了就返回"（m08 的根因）、`walk_to_map` 里一个
自由变量 `item` 加一次白屏不认、`grind_lead` 让"去精灵中心那趟"里的全灭把整条腿弄死、
`catch_mon` 在空袋上抛断言、m09 假设"喷雾一定消耗"（端口/原作会 refused）、以及球账；
它们全修在驱动上，断言（13 个里程碑）一条没放宽，四道门全绿。

## 1. 原作依据与缺口

### 1.1 原作怎么给训练家怪配招（源码级）

`CreateNPCTrainerParty`（`src/battle_main.c:1539`）按 `gTrainers[].partyFlags` 分四种
结构，**只有两种会写招式**：

| partyFlags | 结构 | 原作的调用 | 端口数据 |
|---|---|---|---|
| `case 0`（:1568） | `TrainerMonNoItemDefaultMoves` | 只 `CreateMon(...)` | 表里 `.moves = {}` |
| `F_TRAINER_PARTY_HELD_ITEM`（:1598） | `TrainerMonItemDefaultMoves` | 只 `CreateMon(...)` | 表里 `.moves = {}` |
| `F_TRAINER_PARTY_CUSTOM_MOVESET`（:1580） | `TrainerMonNoItemCustomMoves` | `CreateMon` + 四槽 `SetMonData(MON_DATA_MOVE1+j)` / `MON_DATA_PP1+j` | 表里列出的招 |
| `…CUSTOM_MOVESET \| …HELD_ITEM`（:1612） | `TrainerMonItemCustomMoves` | 同上 + 持有物 | 表里列出的招 |

（`SetMonData` 那一循环对**未写**的槽写 `MOVE_NONE`=0 与 `PP`=0，即空槽；端口的
`assets/trainers.json` 只保留非 NONE 的招，列表长度就是槽数，效果等价。）

而 `CreateMon`（`src/pokemon.c:1755`）走 `CreateBoxMon`，后者最后一行是
`GiveBoxMonInitialMoveset(boxMon)`（`src/pokemon.c:1861`）：
`GiveBoxMonInitialMoveset`（:2265）按学招表顺序把"等级 ≤ 自己的行"交给
`GiveMoveToBoxMon`（:2213）—— 它会**跳过已经知道的招**（`MON_ALREADY_KNOWS_MOVE`），
四槽满了就用 `DeleteFirstMoveAndGiveMoveToBoxMon`（:2347）挤掉第一槽 —— 也就是
**该等级及以下学招表的最后四条**。

### 1.2 缺口的样子（M1009 §5.1 的实测）

* 表里 **1754 只训练家怪有 1341 只（76.5 %）的 `.moves` 是空的**，端口把空数组当成
  "一条招都没有"，这些怪只会 STRUGGLE（`docs/regression-m1009/notes.md` §5.1）。
* M1009 在剧情第一场战斗（研究所对手战）的一个回合里量的：敌对那一拍 ROM 用
  **TAIL WHIP**（scan2 的消息 OCR），端口用 **STRUGGLE** 加一句
  `SQUIRTLE is hit by recoil!`（§1.3 的表、§1.4 第 3 条）。
* M1009 也把修法量过：`RIVAL_OAKS_LAB_SQUIRTLE` 的 SQUIRTLE L5 ⇒ TACKLE / TAIL_WHIP，
  `LEADER_BROCK` 的 ONIX 保持栏里写的 TACKLE / BIND / ROCK_TOMB；带上它之后端口那一回合
  从 318 帧缩到 192 帧、敌对招式变 TACKLE（§2.2）。当时撤掉的原因是 playthrough 两条红
  （m08 白屏、m11 没球，见 §2.2 的引用），不是因为修法不对。

### 1.3 我自己的核对：空栏 = 默认招式结构（这一条是这次落地的判据）

把 `assets/trainers.json` 的每一条空栏对回 decomp 的 party 结构（`trainers.h` 的
`.party = …(sParty_*)` × `trainer_parties.h` 的结构体类型）：

| | `NO_ITEM_DEFAULT_MOVES` | `ITEM_DEFAULT_MOVES` | `NO_ITEM_CUSTOM_MOVES` | `ITEM_CUSTOM_MOVES` |
|---|---|---|---|---|
| `.moves` 为空（1341 槽） | **1270** | **71** | 0 | 0 |
| `.moves` 有招（413 槽） | 0 | 0 | **335** | **78** |

也就是说"空 ⇒ case 0 / HELD_ITEM ⇒ 学招表"、"有 ⇒ CUSTOM_MOVESET ⇒ 顶槽"这条判定在
端口的数据上是**完备**的：没有一条空栏来自 CUSTOM_MOVESET（那才是"真的没有招"）。
（脚本 `/tmp/m1010/probe/check_default_moveset.py`，输出 `/tmp/m1010/check_default_moveset.txt`。）

**一处口径差（本片按任务书保留，记在 §5.1）**：原作会去重（`GiveMoveToBoxMon`），端口
（`start_wild_battle` 与这次的 `build_party`）取的是学招表**原样的最后四条**。对
1341 条空栏逐条算：**83 条（6.2 %）** 与"去重后的最后四条"不同（例：`BUG_CATCHER_DOUG`
的 KAKUNA L7 端口拿到 HARDEN/HARDEN，原作只有一条 HARDEN；
`YOUNGSTER_YASU` 的 RATICATE L17 端口是 TAIL_WHIP/QUICK_ATTACK/QUICK_ATTACK/HYPER_FANG，
原作会留 TACKLE）。（脚本 `/tmp/m1010/probe/check_tail_vs_dedupe.py`。）

## 2. 端口改动

### 2.1 行为代码：`crates/firered-data/src/trainers.rs:92`（`TrainerDb::build_party`）

* `build_party` 开头 `let growth = crate::growth::Growth::load();`；
* 每条怪的招式：`m.moves` 非空 ⇒ 照旧（CUSTOM_MOVESET 的顶槽语义）；
  **空 ⇒ `growth.moves_at_level(&m.species, m.level)` 的尾四条**
  （`learned.iter().rev().take(4).rev()`）——与 `start_wild_battle`
  （`crates/firered-app/src/game.rs:30659-30677`）对野生怪那段**同一个尺**。
* 单测 `default_moveset_rows_take_the_level_up_learnset`（`trainers.rs:194`）：
  1. `RIVAL_OAKS_LAB_SQUIRTLE` 的 SQUIRTLE L5 = `["TACKLE", "TAIL_WHIP"]`（M1009 量到的
     那条），PP 非零；2. `LEADER_BROCK` 的 ONIX 仍是栏里的 TACKLE/BIND/ROCK_TOMB
     （有招的栏不被学招表顶掉）；3. 全表逐条：空栏的尾巴非空、空栏计数 = **1341**，
     并按抽样（`(ti*7+mi) % 37 == 0`，**41 条**覆盖全表）**真的走 `build_party`** 核对其
     等于学招表尾巴。
     （抽样是刻意的：`Mon::new_with_ivs` 每建一只怪就 `Growth::load()` 一次，全表 1754 只
     要 ~17 s；抽样后这道单测仍是 1.8 s。）

### 2.2 playthrough 驱动：先复现，再看清失败模式

**复现（跑 1，最终源码 + 这条修复）**：`m08_route3` 死在与 M1009 记录的**同一处**：

```
AssertionError: walking left never reached PewterCity:
  ('PewterCity_PokemonCenter_1F', 0, 5) — at PewterCity_PokemonCenter_1F (0,5)
reached m01..m07, battles 109, whiteouts 7, 326.1 s
```

调用链是 `catch_partner` → `top_up()` → `route3_to_pewter` → `walk_to_map(g,"left",
"PewterCity")`。根因（读代码 + 复现对齐出来的）：**`nav_to` 把白屏当成了普通传送**——
`nav_to` 里"地图变了就 `return`（M901 的 warp 约定）"那一段排在"白屏 ⇒ raise Whiteout"之前，
而白屏本身也是一次 warp，于是 `route3_to_pewter` 的 `nav_to(1,10)` 在队伍全灭后**正常返回**，
下一行 `walk_to_map` 就在精灵中心里按"左"顶墙，12 下之后死在 `require` 上。

**跑 2**：m08 这一处过了（白屏被正确报出来、梯子重规划），死在我自己新写的
`grind_lead.replan` 上（回调签名写错：`recover(g)` / `heal()` 两种形状混了）。

**跑 3**：m08 全绿（`[route3] partner PIDGEY L6`），m09 死在
`REPEL was not used: bag [… 'REPELx2']` —— **驱动假设"用一次喷雾一定消耗一个"**，而端口
（与原作一致：`FieldUseFunc_Repel`）在喷雾还有效时回一句 "The effects of a REPEL
lingered!" 并且**不消耗**。白屏把玩家瞬移回精灵中心（不计步数），再进洞时第一瓶还在计时，
于是连着 5 个 attempt 都死在同一个 assert 上。

**跑 4、跑 5（绿）**：`pass 13/13`，两跑都是 **433 战 / 19 白屏**（1124.7 s / 1127.2 s）。

每一处驱动改动与"为什么它仍是一个玩家会做的事"：

| # | 文件 / 位置 | 改动 | 为什么这是玩家会做的事（不是放宽断言） |
|---|---|---|---|
| 1 | `scripts/frlg.py` `nav_to`（:1077-1087） | **白屏判定挪到"地图变了"之前**：队伍全灭的那次 warp 也是 warp，先读白屏 ⇒ `raise Whiteout`，交给调用者的梯子 | 玩家全灭后被送回精灵中心，不会当自己还在原路上继续按方向键；这是把**真相**（白屏）报给梯子，原来是谎报"路走完了" |
| 2 | `scripts/playthrough_frlg.py` `walk_to_map`（:426） | 同一规则：走图前记 `g.whiteouts`，涨了就 `raise Whiteout`；顺带把原来是**自由变量**的 `item` 变成参数（`g.battle_loop(..., item=item)`：走图途中一遇敌就是 `NameError`，现有轨迹里没踩到而已） | 同上；`item` 那个是纯 bug |
| 3 | `scripts/playthrough_frlg.py` `grind_lead`（:820） | `recover` / `heal` 回调外面套 `replan()`：回调自己走路时全灭（现在训练家会打人，去精灵中心那趟也会吃败仗）不再把整条腿弄死，循环重读地图接着走 | 玩家全灭 → 醒在精灵中心 → 治疗 → 继续练级；原来的形状是"治疗路上再全灭 = 整条腿放弃" |
| 4 | `scripts/playthrough_frlg.py` `catch_partner`（:1147）+ m08/m11/m10 | 新增 `restock` 回调：袋里 `POKE_BALL` 为 0 时**走回商店买球再回来**（补完必须 `require` 袋里至少有一颗，补不回来就大声失败） | 球扔完了就回城买球——这是最典型的玩家行为；同一条 `require` 还变**更严**了 |
| 5 | `scripts/frlg.py` `catch_mon`（:661） | 空袋**直接回 "broke"**，不再走到 `bag_use` 的 `POKE_BALL is not in the bag page: []` 断言（M1009 的 m11 就是死在这条） | 没球就不扔了，等调用者去补；语义就是它自己 docstring 里那句"broke = the balls ran out" |
| 6 | `scripts/playthrough_frlg.py` m08/m11/m10 的采购 | Pewter 的 `buy_potions` 多买球（钱够多少买多少：`min(balls, money // price)`）；Cerulean 的 `cerulean_mart` 球量 2 → 6；新增的两处 `require` 也按"钱买得起的那份"对账 | 出门抓怪先备球；被更强的人打掉的白屏不会凭空生钱，所以买的是**口袋里的钱买得起**的数量 |
| 7 | `scripts/playthrough_frlg.py` m09 `repel()`（:1375） | 只在**没有生效中**的喷雾时用（读 debug state 的 `repel` 计数器），生效中就跳过 | 玩家看得出"喷雾还在"，游戏也明说 refused；原来那版是"喷到断言过为止" |
| 8 | `scripts/playthrough_frlg.py` m11/m10 的 `restock` | 两条腿各自的"跑回 Cerulean 商店 → 买球 → 回到草/口袋"路线（与它们已有的 `top_up` 同形） | 同上第 4 条，只是地图不同 |

**明确没改的**：

* 13 个里程碑的 `require` / 断言**一条没动**（`git diff` 里 `require(` 的旧行没有一条被删）；
  新增的 `require` 只出现在补给上（球必须真的买到、补回来后必须真的有球）。
* 等级目标（Route 2 L10、L16/L18、m11 的 L26/L22、ODDISH L16）没动；白屏梯子
  （`cross_forest` 5 次、m09 6 次、m11 4 次、m10 4 次、m12/m13 3 次）次数没动。
* `--output` 的判定、里程碑顺序、`battles`/`whiteouts` 计数口径没动。

## 3. 逐帧 / 单测账

### 3.1 单测

| 门 | 基线（M1009） | 本片 |
|---|---|---|
| `cargo test -p firered-data --lib` | 316 | **317**（+1：`default_moveset_rows_take_the_level_up_learnset`） |
| `cargo test -p firered-app --lib` | 1469 / 0 / 10 ignored | **1469 / 0 / 10 ignored**（+0；修的是数据层的 `build_party`，app 侧没有断言按住旧行为） |

新单测自己那三条断言（SQUIRTLE L5、Brock 的自定义四招、1341 条空栏 × 抽样核对）在
`/tmp/m1010/data-tests-final.log`。

### 3.2 探针（数字，不是"看图"）

| 探针 | 输出 |
|---|---|
| `/tmp/m1010/probe/check_default_moveset.py` | `empty by struct: NO_ITEM_DEFAULT_MOVES 1270 / ITEM_DEFAULT_MOVES 71`；`non-empty by struct: NO_ITEM_CUSTOM_MOVES 335 / ITEM_CUSTOM_MOVES 78` ⇒ §1.3 的判据 |
| `/tmp/m1010/probe/check_tail_vs_dedupe.py` | `1341` 条空栏里 **83 条（6.2 %）** 与"原作去重后的最后四条"不同（§5.1） |
| `/tmp/m1010/probe/smoke_catchmon.py` | 空袋下 `catch_mon` 返回 `broke`（不再抛断言）——单场景冒烟 |

### 3.3 逐帧 oracle 里与新改动有关的几场

`battle_turn`（M1009 的 20 帧窗口）**worst_frame 0**、`battle_use_potion` **0 px**、
`battle_transition_trainer` 仍是老账 **2 px**（`worst_frame 73`）——即训练家怪的招从
STRUGGLE 换成学招表之后，这三场被判的帧**一个像素都没动**（这些窗口都在"敌对那一拍"之前，
与 M1009 §2.2 的实验一致）。

## 4. 四道门（都是**最终源码**这一版跑的）

| 门控 | 结果 | 与 M1009 的差 | 证据 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | **1469 passed / 0 failed / 10 ignored**（47.5 s） | 同一个数 | `/tmp/m1010/app-tests-final.log` |
| `cargo test -p firered-data --lib` | **317 passed / 0 failed / 0 ignored**（1.9 s） | **+1**（本片的单测） | `/tmp/m1010/data-tests-final.log` |
| 视觉 oracle（全 **77** 场景，严格） | **77/77 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**865.4 s** | 同样 77 场景；非零仍只有 `battle_transition_trainer` 的 **2 px**（`worst_frame` 73，**没有变差**） | `/tmp/m1010/oracle/report.json` |
| 内容回归 | **37/37 pass**（51.2 s） | 同一个数 | `/tmp/m1010/content/report.json` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、**battles 433**、**whiteouts 19**、1124.7 s；同一版代码再跑一遍：**同样 pass 13/13 / 433 / 19**（1127.2 s，只差 wall 噪声） | M1009 是 459 / 8（见下） | `/tmp/m1010/playthrough-4/`、`/tmp/m1010/playthrough-5/` 的 `first-clear-report.json` |

**battles / whiteouts 的变化怎么读**：训练家怪有了招之后，同一个驱动轨迹上的战斗**更难**，
所以白屏从 8 涨到 19；战斗总数反而**少**了（433 vs 459），因为几条腿的轨迹换了（少打了一些
野怪、少了几轮抓怪尝试）。这不是"门控变松"：13 个里程碑的判定一条没动，白屏是**真的**发生
（每次都在日志里带位置），而且**跑两遍逐字段一样**（433/19，同一串 `[ok]` 时间线与同一批
腿级日志行）——这条链是确定性的，绿不是撞出来的。

**与 M1009 那两条红的对照**（同一条修复，驱动修过之后）：

| M1009 的红 | 本片 |
|---|---|
| 1) m08 `walking left never reached PewterCity: ('PewterCity_PokemonCenter_1F', 0, 5)`，7 白屏 / 109 战 / 326.7 s | 跑 1 复现到**同一个**失败（7 白屏 / 109 战 / **326.1** s）；修 `nav_to` 的白屏判定次序后跑 4/5 都过（`[route3] partner PIDGEY L6`） |
| 2) m11 `POKE_BALL is not in the bag page: []`（Route4 (76,12)），10 白屏 / 211 战 / 683.2 s | 跑 3/4/5 里 m11 都是 `[rival] caught RATTATA L12` 一次过；球量 5→（Pewter 买到的）+ Cerulean 6，外加"球光了就回城买"的 `restock` |

### 4.1 电池（交付说明）

本片的五道门都跑在**本片最终源码**上（上表）。按 M1009 §4.1 的安排，**提交前的 21 阶段
电池与本片合并跑一次**（两片相邻、改的是同一棵树），结论记在本节 —— 本片不跑
`scripts/battery.sh`（任务书：提交前跑）。本片动过的文件：
`crates/firered-data/src/trainers.rs`（行为 + 单测）、`scripts/frlg.py`、
`scripts/playthrough_frlg.py`、`docs/TEST_REGRESSION.md`（`data_tests` 316 → 317、
oracle 那一段里"训练家空招栏"的旧记录改成"已修"、回合那一句的敌对招式 STRUGGLE →
TACKLE）、本笔记。电池其余阶段与本片改动路径的关系：`trainers_data`
（`verify_trainers_data.py`，读的是同一份 `assets/trainers.json`，本片没动数据）、
`level_up`/`move_anim`/`evolution` 走的是各自的表，不受 `build_party` 影响。

**合并电池的结果（M1009 + M1010 同一棵树）**：**全部 PASS，41 分 46 秒**（证据
`/tmp/m1010/battery/`，日志 `/tmp/m1010/battery-run.log`）—— app_tests 1469 passed /
0 failed / 10 ignored（47s）、data_tests **317**（2s）、web_check、content 37/37（52s）、
oracle **77 场景严格**（883s，`strict_ok: true`、`calibration_ok: true`、
`needs_review: []`，非零仍只有 `battle_transition_trainer` 那 2 px 老账）、
playthrough **13/13**（980s，**433 战 / 19 白屏** —— 与本节两跑逐字段一致）、
field_move（323s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控。

## 5. 遗留

### 5.1 尾四条 vs 原作的去重（83 条，6.2 %）

`GiveMoveToBoxMon` 会跳过已会的招（`MON_ALREADY_KNOWS_MOVE`），端口两条路（野生与这次的
训练家）都取"学招表原样的最后四条"。差别最明显的是 KAKUNA/METAPOD（HARDEN 两槽）与
RATICATE（QUICK_ATTACK 两槽、丢掉 TACKLE）。要收得同时改 `start_wild_battle`（野生怪是
M591 那条 ABSORB 账的实测面），那是另一片的账；本片按任务书"与 `start_wild_battle` 同一
个尺"落地，把差账量在这里。

### 5.2 训练家会打人了，但"回合引擎"的账没动

M1009 §5.2–§5.5 的四条（端口回合不打字、拍长常数 60 帧、第一场战斗缺 Oak 教程页、招式
动画表头那一帧）本片**一条没碰**；`battle_turn` 的 20 帧窗口照旧只盖"出手 → 招式动画"。

### 5.3 m09 有过一次瞬时的 `REPEL is not in the bag page: []`

跑 4 的 attempt 3（`MtMoon_1F (18,37)`）：`repel()` 的守卫看到袋里还有 REPEL，进
`field_use_item` 之后那次 `st["bag"]` 的 ITEMS 页却是空的。腿自己的白屏梯子接住了（attempt 4），
没有定位到根因（可能是某次读状态撞上场景切换）。记在这里。

### 5.4 m10 / m12 的梯子很紧

跑 4 里 Misty 是第 **3/4** 次过的、BILL 是第 **3/3** 次、S.S. ANNE 第 2/3 次。驱动是确定
性的（同一版代码同一条轨迹），所以"绿"是稳的；但余量小 —— 下一片要动这条链的强度时，先
给 m10/m12 加"Misty 没过就再练两级"的那种梯子（m07 的 BROCK 已经是这个形状），别只加次数。

### 5.5 随机流不同相（M1009 §5.7）

照旧：ROM 的 `gRngValue` 拿 `REG_TM1CNT_L` 当种子，端口是 boot 常量那条流；这一片没有
碰它。训练家招式换了之后"某一回合谁打谁多少"仍不可比。

## 6. 证据清单（都在 `/tmp/m1010/`）

| 路径 | 内容 |
|---|---|
| `probe/check_default_moveset.py`、`check_default_moveset.txt` | 1341 条空栏 × decomp 结构的交叉表（§1.3 的判据） |
| `probe/check_tail_vs_dedupe.py`、`check_tail_vs_dedupe.txt` | 尾四条 vs 原作去重的 83 条差账（§5.1） |
| `probe/smoke_catchmon.py` | 空袋 `catch_mon` 冒烟（返回 `broke`） |
| `playthrough-1/`、`playthrough-1.log` | **复现**那一跑：m08 的 `walking left never reached PewterCity`（与 M1009 §5.1 同一条失败） |
| `playthrough-2/`、`playthrough-2.log` | 跑 2：m07 的 `poke_center() takes 0 positional arguments`（我自己的签名 bug） |
| `playthrough-3/`、`playthrough-3.log` | 跑 3：m09 的 `REPEL was not used`（喷雾 lingered） |
| `playthrough-4/`、`playthrough-4.log` | **绿的那一跑**：13/13、433 战 / 19 白屏 / 1124.7 s |
| `playthrough-5/`、`playthrough-5.log` | 复现性对账（同一版代码再跑一遍） |
| `oracle/`、`oracle.log` | 全 77 场景严格那一跑（77/77、非零只有 2 px 的老账） |
| `content/`、`content.log` | 内容回归 37/37 |
| `app-tests-final.log`、`data-tests-final.log` | 两道单测门（1469 / 317） |
| `check_default_moveset.txt`、`check_tail_vs_dedupe.txt` | 两个探针的 stdout（上面已引） |
