# M1011 — 初始招式表照原作"跳过已会的招"（训练家 + 野生怪两条路一起收）

日期：2026-09-28。任务书：把 M1010 §5.1 量到、写进差账却没修的那条口径差收掉 ——
端口的 `start_wild_battle`（`game.rs:30659-30677`）与 `TrainerDb::build_party`
（`trainers.rs:92`）取的都是学招表**原样的尾四条**（`.rev().take(4).rev()`），而原作的
`GiveBoxMonInitialMoveset`（`src/pokemon.c:2265-2286`）是**按表序逐条给、已经会了就跳过、
四槽满了挤掉第一槽**。M1010 数过：训练家 1341 条空栏里 **83 条（6.2 %）** 与真机不同。

**一句话**：`Growth::initial_moveset_at_level` 把原作那三态（学会 / 已会跳过 / 满则删首）
落地成一个两路共用的助手，`build_party` 与 `start_wild_battle` 都换过去；真机（mGBA 内存读，
不是截图）量了 10 只怪、12 条招式表当尺 —— 其中 KAKUNA、SMEARGLE、RATICATE 三条正是旧尺
会写错的，新尺逐条对上；**没有放宽任何断言**，四道门全绿。

## 1. 原作依据 + 真机招式表实测

### 1.1 原作怎么给一只刚创建的怪配招（源码级）

`CreateMon`（`src/pokemon.c:1755`）→ `CreateBoxMon`（`:1766`），后者的最后一行是
`GiveBoxMonInitialMoveset(boxMon)`（`:1861`）：

```c
static void GiveBoxMonInitialMoveset(struct BoxPokemon *boxMon)   // :2265-2286
{
    species = GetBoxMonData(..., MON_DATA_SPECIES);
    level   = GetLevelFromBoxMonExp(boxMon);
    for (i = 0; gLevelUpLearnsets[species][i] != LEVEL_UP_END; i++)
    {
        moveLevel = entry & LEVEL_UP_MOVE_LV;
        if (moveLevel > (level << 9)) break;          // 只走"等级 ≤ 自己"的前缀
        move = entry & LEVEL_UP_MOVE_ID;
        if (GiveMoveToBoxMon(boxMon, move) == MON_HAS_MAX_MOVES)
            DeleteFirstMoveAndGiveMoveToBoxMon(boxMon, move);
    }
}
```

`GiveMoveToBoxMon`（`:2213-2229`）是那个三态：**空槽就放进去**（连 `gBattleMoves[move].pp`
写进 PP 槽，返回 move）；**遇到同名的招返回 `MON_ALREADY_KNOWS_MOVE`（什么都不做）**；
四槽都满且都不是这招就返回 `MON_HAS_MAX_MOVES`。`DeleteFirstMoveAndGiveMoveToBoxMon`
（`:2347`）把槽 1..3 左移一格、新招放槽 4（`DeleteFirstMoveAndGiveMoveToMon` 的单打版
同名，PP 上限表一起搬）。

**两条路都走这一个函数**：

| 路径 | 原作的入口 |
|---|---|
| 训练家 | `CreateNPCTrainerParty`（`battle_main.c:1539`）的 `case 0` / `F_TRAINER_PARTY_HELD_ITEM` 只调 `CreateMon(...)`（M1010 §1.1 的表）—— 招式槽全留给 `GiveBoxMonInitialMoveset` |
| 野生怪 | `GenerateWildMon`（`wild_encounter.c:226-240`）：`CreateMonWithNature(&gEnemyParty[0], species, level, USE_RANDOM_IVS, Random() % NUM_NATURES)`（UNOWN 那条走 `CreateMon`）—— `CreateMonWithNature`（`pokemon.c:1864`）也只是包了一层性格，招式同样来自 `CreateBoxMon` |

所以 `GiveMoveToBoxMon` 的"已会就跳过"对两边是**同一条规则**，量在一侧就够（下面两侧都量了）。

### 1.2 真机招式表（mGBA 内存读）

探针 `tools/mgba/initial_moveset_probe.lua`（新，本片）：按状态类型驱动（研究所那场对手战
/ 1 号道路草丛 / 常磐森林里 BUG CATCHER DOUG 身旁）或**改写 `sWarpDestination` 落到别的地图**（M536/M848
的 `stamp_warp` 手法）后，直接解密 live 队伍结构读招式 —— 一个槽是 `struct Pokemon`
（`include/pokemon.h`）：`struct BoxPokemon` 0x50 字节（personality@0、otId@4、checksum@0x1C、
四个 12 字节子结构 @0x20，顺序 `personality % 24`，`GetSubstruct` 的表）+ 明文的
status/level/hp/maxHP（0x50..0x5A）。招式在**加密**的 attacks 子结构里，探针用
`personality ^ otId` 解密、再把解密后的 24 个 u16 求和回对 checksum
（`CalculateBoxMonChecksum`）—— **每条打印出来的行都是 csum=ok**，不是"猜的字节"。

**地址核对（任务书要求"自己核"）**：

* `gPlayerParty` = **0x02024284**（`visual.lua` 的 `PARTY_SLOT0`，M536 用写等级字节验证过）。
* `gEnemyParty` = **0x0202402C** —— 不是调用方给的 0x02024578。依据是端口读的那份源码：
  `src/pokemon.c:61-62` 把两个数组**挨着声明**
  （`EWRAM_DATA struct Pokemon gEnemyParty[PARTY_SIZE]` 在前、`gPlayerParty` 在后），
  所以 `0x02024284 - 6 * 0x64 = 0x0202402C`。实证：同一帧里 0x0202402C 读出
  SQUIRTLE L5（csum ok、pid 0x000A4188 = 端口自己算的
  `CreateNPCTrainerParty` 性格字），而 0x02024578 读出来是垃圾（csum MISMATCH）——
  两条地址并排打印在每个证据日志里（`/tmp/m1011/evidence/*.tsv`）。

| # | species | lv | 来源（真机路径） | 真机招式（含 PP） | 端口旧尺（尾四条） | 端口本片 |
|---|---|---|---|---|---|---|
| 1 | SQUIRTLE | 5 | 训练家：研究所对手战 `gEnemyParty[0]` | TACKLE 35, TAIL_WHIP 30 | 同 | 同 |
| 2 | CHARMANDER | 5 | 玩家：研究所 `givemon` 给的初始怪 `gPlayerParty[0]` | SCRATCH 35, GROWL 40 | （另一条路，见 §5.1） | 同 |
| 3 | PIDGEY | 4 | 野生：1 号道路草丛（走出 5 步遇敌） | TACKLE 35 | 同 | 同 |
| 4 | WEEDLE ×2 | 7 | 训练家：常磐森林 BUG CATCHER DOUG `[0]`/`[2]` | POISON_STING 35, STRING_SHOT 40 | 同 | 同 |
| 5 | **KAKUNA** | 7 | 训练家：同上 `[1]` | **HARDEN 30**（一条） | HARDEN, HARDEN ✗ | HARDEN ✓ |
| 6 | **KAKUNA** | 9 | 野生：六之岛 Pattern Bush（`map 1/121`，(6,4) 向东） | **HARDEN 30**（一条） | HARDEN, HARDEN ✗ | HARDEN ✓ |
| 7 | SPINARAK | 9 | 野生：Pattern Bush | POISON_STING 35, STRING_SHOT 40, SCARY_FACE 10 | 同 | 同 |
| 8 | SPINARAK | 14 | 野生：Pattern Bush | + CONSTRICT 35（四槽填满） | 同 | 同 |
| 9 | HERACROSS | 15 | 野生：Pattern Bush | TACKLE 35, LEER 30, HORN_ATTACK 25, ENDURE 10 | 同 | 同 |
| 10 | DODUO | 24 | 野生：18 号道路 | GROWL 40, PURSUIT 20, FURY_ATTACK 20, TRI_ATTACK 10（第 5 条挤掉 PECK） | 同 | 同 |
| 11 | **SMEARGLE** | 24 | 野生：六之岛 Altering Cave（表 8，见下） | **SKETCH 1**（一条） | SKETCH, SKETCH, SKETCH ✗ | SKETCH ✓ |
| 12 | **RATICATE** | 27 | 野生：17 号道路（Cycling Road 草带） | TAIL_WHIP 30, QUICK_ATTACK 30, HYPER_FANG 15, SCARY_FACE 10 | QUICK_ATTACK, QUICK_ATTACK, HYPER_FANG, SCARY_FACE ✗ | TAIL_WHIP, QUICK_ATTACK, HYPER_FANG, SCARY_FACE ✓ |

四条被判错的行（5/6/11/12）正好覆盖了原作规则的两个分支：**已会跳过**（KAKUNA 的 HARDEN
在 1 级与 7 级各一行、SMEARGLE 的 SKETCH 每十级一行）与**满则删首**（DODUO 24 挤掉 PECK、
RATICATE 27 同时跳过重复的 QUICK_ATTACK 又挤掉 TACKLE —— 旧尺在这里既多给一条 QUICK_ATTACK
又丢掉 TAIL_WHIP）。第 1/2/3/4/7/8/9/10 条是"两边一致"的对照，说明改动没有把对的弄坏。

**PP 也逐条对上了**：真机读出的 PP 就是 `gBattleMoves[move].pp`（TACKLE 35 / TAIL_WHIP 30 /
SCRATCH 35 / GROWL 40 / HARDEN 30 / SKETCH 1 / POISON_STING 35 / STRING_SHOT 40 /
SCARY_FACE 10 / CONSTRICT 35 / HORN_ATTACK 25 / ENDURE 10 / PURSUIT 20 / FURY_ATTACK 20 /
TRI_ATTACK 10 / HYPER_FANG 15），与端口 `assets/pokedex.json` 的 `pp` 字段**逐条相同**
（单测里直接断言 SQUIRTLE 的 35/30 与 DOUG 的 KAKUNA 的 30）。

**两条"配方"（探针用到的 fixture，都写在探针注释里）**：

* `stamp_warp`：从 `viridian.ss1` 走 M634/M635 那条到常磐市商店门口的路线，把
  `sWarpDestination`（0x02031DBC）每帧改写成目标地图 —— 落点分别是常磐森林 `1/0 (49,29)`
  （DOUG 身旁，走一格撞他、按 A 开战）、Pattern Bush `1/121 (6,4)`、Altering Cave
  `1/122 (6,6)`、17 号道路 `3/35 (15,11)`、18 号道路 `3/36 (40,13)`。
* Altering Cave 的**表选择器**：`GetCurrentMapWildMonHeaderId`（`wild_encounter.c:182-200`）
  对这张图读 `VarGet(VAR_ALTERING_CAVE_WILD_SET)`（= 0x4024，`include/constants/vars.h:71`；
  vars 在 `SaveBlock1+0x1000`，`global.h:791`）来选 9 张表之一，探针把它写成 **8** ——
  于是这张图的每一次遭遇都是 SMEARGLE（`NUM_ALTERING_CAVE_TABLES` = 9）。这是纯 fixture
  （只改"用哪张遭遇表"，没碰招式逻辑），和第 6/12 条一样是 ROM 自己 `CreateMon` 出来的。
* 草丛里的**遭遇是状态确定的**（同一个 savestate + 同一串输入 ⇒ 同一只怪），所以
  第 6 条是扫 `M1011_PRE_WAIT`（常磐市站着的帧数，城里 NPC 游走会消耗 RNG）扫出来的
  第 2 个样本；第 11/12 条都是一次命中。

### 1.3 差账（端口侧的数字，`/tmp/m1011/port_diff.txt`）

* **训练家**：`assets/trainers.json` 里 `.moves` 为空的 **1341** 条（1754 条里）中，
  **83 条（6.2 %）** 的"尾四条"与"跳过已会"不同。
* **野生怪**：FireRed 的陆地遭遇表共 **1356 个槽**，其中 **36 个（3 %）** 的
  （species, level）两者不同；按遭遇权重算只有 **2 %** —— 逐图：Altering Cave **100 %**
  （表由 var 选）、**Route 17 30 %**、**Route 18 30 %**、**Pattern Bush 25 %**，
  其余都不超过 5 %（Route 16/24/25、Safari Zone East、Pokémon Tower 3F/4F/5F、Power Plant）。
* **任务书那句"早期就能看见（常磐森林的铁甲蛹/独角虫……）"要更正**：Viridian Forest 的
  12 个槽（CATERPIE/WEEDLE L3-5、METAPOD/KAKUNA L4/5/6、PIKACHU L3/5）**全部与端口一致** ——
  METAPOD/KAKUNA 表里第二个 HARDEN 在 **7 级**，而森林里这两只最高只到 6 级，前缀里还没有
  重复行。真正"早期就能撞见"的差账在 **Route 17/18（30 %）与 Pattern Bush（25 %）**，
  训练家一侧则是 Viridian Forest 的 DOUG（KAKUNA L7）这类。

## 2. 端口改动

### 2.1 新助手：`crates/firered-data/src/growth.rs:252`（`Growth::initial_moveset_at_level`）

```rust
pub fn initial_moveset_at_level(&self, species: &str, level: u8) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for mv in self.moves_at_level(species, level) {      // 表序、只走 level ≤ 自己的前缀
        if out.contains(&mv) { continue; }               // GiveMoveToBoxMon 的"已会跳过"
        if out.len() == 4 { out.remove(0); }             // 满四槽 → DeleteFirstMove…
        out.push(mv);
    }
    out
}
```

`moves_at_level`（同文件 `:224`）没动（`take_while(lv <= level)` 就是原作那个 `break` 前缀，
其它调用点仍然用它）。注释里写清了三个分支与它们对应的行号，以及"为什么不是尾四条"。

### 2.2 两个调用点

| 文件 / 行 | 旧 | 新 |
|---|---|---|
| `crates/firered-data/src/trainers.rs:136`（`build_party` 的空 `.moves` 分支） | `moves_at_level(..).rev().take(4).rev()` | `growth.initial_moveset_at_level(&m.species, m.level)` |
| `crates/firered-app/src/game.rs:30671`（`start_wild_battle`） | 同上（`learned.iter().rev().take(4).rev()`） | `growth.initial_moveset_at_level(species, level)` |

两处都只剩"取招式"这一步变化：`.moves` 非空（CUSTOM_MOVESET）那条分支、PP 的来源
（`pokedex.move_(m).pp`）、空表兜底（野生怪空则留战斗构造器的占位 TACKLE）都没动。

### 2.3 明确没改的

* 其它 `CreateMon` 派生的招式路径（脚本 `givemon`、游戏内交易、漫游者、队伍升级学习、
  招式教官、debug 给怪）—— 见 §5.1，它们是另一片的账。
* 数据文件一个没动（`assets/trainers.json`、`assets/growth.json` 都原样）：这条修复只改
  "怎么从学招表里取招"，不碰表本身。
* 四道门的断言、驱动里的门控阈值、里程碑判定 —— 见 §4。

## 3. 单测账

| 门 | M1010 基线 | 本片 |
|---|---|---|
| `cargo test -p firered-data --lib` | 317 | **318**（+1：`growth::initial_moveset_follows_give_box_mon_initial_moveset`） |
| `cargo test -p firered-app --lib` | 1469 / 0 / 10 ignored | **1469 / 0 / 10 ignored**（+0） |

* 新单测 `growth.rs:781`：把 §1.2 表里的 12 条**真机值**逐条断言（KAKUNA L7/L9、
  METAPOD L9[^1]、SMEARGLE L24、PIDGEY L4、CHARMANDER L5、SQUIRTLE L5、SPINARAK L9/L14、
  HERACROSS L15、DODUO L24、RATICATE L27），**另外**把 RATICATE 27 的
  `moves_at_level` 原始前缀也断言下来（`TACKLE, TAIL_WHIP, QUICK_ATTACK, QUICK_ATTACK,
  HYPER_FANG, SCARY_FACE`）—— 差账的两边都在测试里；最后整表扫一遍规则形状
  （无重复、≤4 条、都是前缀里的行）。
* **M1010 那条单测按新口径改写**：`default_moveset_rows_take_the_level_up_learnset`
  → `default_moveset_rows_take_give_box_mon_initial_moveset`（`trainers.rs:209`）。
  口径变化：抽样的期望值从"尾四条"变成"跳过已会"，并把 SQUIRTLE L5 的 PP 从
  "非零"收紧成真机量到的 **35 / 30**；新增 DOUG 三条（WEEDLE L7 ×2 + **KAKUNA L7 = 一条
  HARDEN**）与"83 条与旧尺不同"的差账数字。Brock 的自定义四招、1341 条计数、抽样覆盖
  （>40 条）都原样保留。

[^1]: METAPOD L9 与 KAKUNA L9 是**同一张表形状**（HARDEN 1、HARDEN 7），真机量的是
KAKUNA 那条；METAPOD 的断言是据同一条规则推的，注释里注明了。

## 4. 四道门（都是本片最终源码这一版跑的）

| 门控 | 结果 | 与 M1010 的差 | 证据 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | **1469 passed / 0 failed / 10 ignored**（46.6 s） | 同一个数 | `/tmp/m1011/app-tests-final.log` |
| `cargo test -p firered-data --lib` | **318 passed / 0 failed / 0 ignored**（1.9 s） | **+1**（本片的单测） | `/tmp/m1011/data-tests-final.log` |
| 视觉 oracle（全 77 场景，严格） | **77/77 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**862.3 s** | 同样 77 场景、同样只有 `battle_transition_trainer` 非零：**2 px**（`worst_frame` 73，与 M1007/M1010 同一笔老账，**没有变差**）；其余 76 张全 0 px | `/tmp/m1011/oracle/report.json` |
| 内容回归 | **37/37 pass**（66.2 s） | 同一个数 | `/tmp/m1011/content/report.json` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、**battles 431**、**whiteouts 16**、1368.3 s；同一版代码再跑一遍：**同样 pass 13/13 / 431 / 16**（1406.7 s，只差 wall 噪声） | M1010 是 433 / 19 | `/tmp/m1011/playthrough-1/first-clear-report.json`、`playthrough-2/` |

**这一片没有改任何驱动**（`scripts/frlg.py` / `playthrough_frlg.py` 一个字没动）：13 个里程碑的
`require`、白屏梯子次数、等级目标全与 M1010 那版相同，run 1 直接绿。battles 433 → **431**、
whiteouts 19 → **16** 是同一条驱动轨迹上"招式变了"的自然结果（去重后敌怪少了几张重复的招，
AI 出招分布随之变了一点），不是驱动放宽 —— 断言一条没动、白屏每次都在日志里带位置。

### 4.1 电池（交付说明）

按 M1009/M1010 的安排，提交前的 21 阶段电池在提交前跑一次；**本片不跑 `scripts/battery.sh`**
（任务书：提交前跑）。本片动过的文件：
`crates/firered-data/src/growth.rs`（新助手 + 单测）、`crates/firered-data/src/trainers.rs`
（`build_party` + 单测改写）、`crates/firered-app/src/game.rs`（`start_wild_battle`）、
`tools/mgba/initial_moveset_probe.lua`（新探针）、`docs/TEST_REGRESSION.md`
（data_tests 317 → 318、oracle 那一段里"尾四条"改成已收的口径）、本笔记。
电池其余阶段与本片改动路径的关系：`trainers_data`（读同一份 `assets/trainers.json`，本片没动数据）、
`level_up` / `move_anim` / `evolution` / `field_move` 走各自的表，不受这两个调用点影响；
`web_check` 只编译（新助手是 `firered-data` 的公开方法，`firered-web` 没用到招式表那条路）。

**提交前那一轮的电池结果**：**全部 PASS，46 分 17 秒**（证据 `/tmp/m1011/battery/`，
日志 `/tmp/m1011/battery-run.log`）—— app_tests 1469 passed / 0 failed / 10 ignored（48s）、
data_tests **318**（3s）、web_check、content 37/37（44s）、oracle **77 场景严格**（900s，
`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，非零仍只有
`battle_transition_trainer` 那 2 px 老账）、playthrough **13/13**（1232s，与本节两跑一致：
431 战 / 16 白屏）、field_move（311s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控。

## 5. 遗留

### 5.1 其它 `CreateMon` 派生的招式路径仍是旧尺（本片按任务书只改两条）

| 位置 | 现在的口径 | 原作 |
|---|---|---|
| `game.rs:22862`（`run_givemon`，脚本 `givemon` 送的怪 —— 研究所的初始怪就是它，`PalletTown_ProfessorOaksLab_EventScript_ChoseStarter` 的 `givemon VAR_TEMP_2 5`） | 把 `moves_at_level` 的**整张表**交给 `Mon::new`（`known_moves` 不截断，显示/战斗只取**前四条**，`battle.rs:20761`） | `CreateMon` → `GiveBoxMonInitialMoveset`（应该是最多四条、**末尾去重**那些行）—— 初始怪 L5 只有 SCRATCH/GROWL 两行，量过（§1.2 第 2 条）两边一致；高等级的礼物怪（Eevee L25 之类）会不一样 |
| `game.rs:26047`（游戏内交易 `create_in_game_trade_mon`） | 同上（整张表） | 交易怪由 `CreateTradeMon`/`givemon` 造，招式同样走 `CreateBoxMon` |
| `game.rs:30768`（漫游者 `build_roamer_mon`） | 尾四条 | `CreateRoamerMonInstance` 也是 `CreateMon` |
| `game.rs:15420`（debug server 的 `give_pokemon`，带 `moves` 参数时用调用者的） | 尾四条 | 调试面，不影响剧情 |
| `daycare.rs:154` / `bag_use.rs:671` / `growth.rs:433` | 各有用途（蛋、招式教官、升级学习） | 不是 `CreateMon` 那条路 |

真机量到的第 2 条（CHARMANDER L5 = SCRATCH/GROWL）说明**两条口径在低等级上恰好一致**
（初始怪 5 级只有两行），所以本片没动它们不影响那场戏；但高等级的礼物怪（Lapras 25 级等）
会不一样 —— 记在这里。

### 5.2 训练家与野生怪的招式强了，"战斗难度"再动一次

见 §4：battles 431（M1010 433）、whiteouts 16（M1010 19），**驱动零改动、断言零放宽**。
16 次白屏照旧由 M1010 那几级梯子接住（日志里每次都带位置），梯子的次数上限一条没动。
与 M1010 那次"白屏 8 → 19"不同，这次是把**重复行**去掉：重复的招式本来就不加伤害，
只是让 AI 的候选表里多一条同样的招，所以战斗强度基本没动、轨迹也只偏了一点点。

### 5.3 M1009 §5.2–§5.5 / M1010 §5.2–§5.5 的几条没动

M1009 §5.2–§5.5 / M1010 §5.2–§5.5 的四条（端口回合不打字、拍长常数 60 帧、第一场战斗缺
Oak 教程页、招式动画表头那一帧、随机流不同相、m10/m12 梯子余量小）本片一条没碰。

### 5.4 随机流不同相（M1009 §5.7 起的老账）

照旧：ROM 的 `gRngValue` 拿 `REG_TM1CNT_L` 当种子，端口是 boot 常量那条流；本片没碰。
本片的真机测量靠"同一个 savestate + 同一串输入 ⇒ 同一只怪"这条性质，换了 `M1011_PRE_WAIT`
（站着的帧数）就换一个 RNG 位置 —— 这正是 §1.2 表里第 6 条能扫出 KAKUNA 的办法。

## 6. 证据清单（都在 `/tmp/m1011/`）

| 路径 | 内容 |
|---|---|
| `probe/*.tsv`、`evidence/*.tsv` | 探针的逐帧日志（`evidence/` 是 6 条"定版驱动"的复现：lab/grass/forest/altering/bush_kakuna/route17_raticate） |
| `evidence_samples/*.tsv` | §1.2 表里第 7/8/9/10 条（SPINARAK L9/L14、HERACROSS L15、DODUO L24）与 Pattern Bush 的其它 RNG 样本 |
| `rom_measurements.txt`、`extract_evidence.py` | §1.2 表的提取脚本与输出（csum=ok 过滤） |
| `port_diff.txt` | §1.3 的三个数字（83/1341、36/1356、逐图权重） |
| `states/`、`rom.gba`、`rom.sav` | 用于探针的 savestate 与 ROM 副本（共享缓存的拷贝，探针不改它） |
| `content/`、`oracle/`、`playthrough-*/` | 三道门控的产物 |
