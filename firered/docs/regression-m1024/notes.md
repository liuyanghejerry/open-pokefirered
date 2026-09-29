# M1024 —— playthrough 分段并行：构造存档 + 每段独立跑

日期：2026-09-29。作业单：把 16 个里程碑的 playthrough(~27–29 分钟,电池里最长的一段)
切成若干段,**每段从自己的存档起跑、并行**,把门控墙钟压到"最长一段 + 开销";
完整线性跑保留为可选的**权威门**。

**一句话**：端口本来就能从存档启动(`--load` → `game.rs:15738 load_from_file`),
`frlg.py` 的 `Game(save_path=…)` 也早就"存档在就续跑",缺的只是**谁在里程碑的边界上
把档存下来**、**谁把一份档变成一个段**。本片补的就是这两件:

* `scripts/playthrough_frlg.py` 加 `--checkpoints DIR`(抓档 + 自检)与
  `--from MID --until MID`(跑段,报告与线性跑同构);
* 新 `scripts/playthrough_parallel.py`:按里程碑切段、`--jobs N` 并行、合并报告;
* `scripts/playthrough-checkpoints/`:16 个检查点 + `manifest.json`(commit、字节数、
  sha256、每段墙钟、"何时重抓");
* `scripts/battery.sh` 的 `playthrough` 阶段换成分段并行,线性跑另立
  `playthrough_full`;`docs/TEST_REGRESSION.md` §3.1 记机制与 **RNG 不同相**的注意事项。

## 0. 结论速览

| | 线性(权威) | 分段并行(最终跑) |
|---|---|---|
| 里程碑 | 16/16 | **16/16** |
| 墙钟 | **1790.9 s(29.8 分)** | **800.0 s(13.3 分)** |
| battles / whiteouts | **452 / 17** | **520 / 8** |
| 段数 × jobs | 1 | 16 × 4 |
| 随机流 | 一个进程一套 | 每段各自一套(**不同相**) |
| 终点落点(map/x/y) | — | 与线性跑 **16/16 逐格相同** |
| 检查点集 | — | 16 个档,共 214 KB(`scripts/playthrough-checkpoints/`) |

线性的 **452 战 / 17 白屏** 与作业单给的基线一致(不是巧合:M1018 的两跑逐字段相同 ——
同一只二进制 + 同一份脚本 ⇒ 同一个随机流)。抓档那趟 1790.9 s 略慢于 M1018 的 1553.8 s
(M1018 是 25.9 分),差在 m10 那一腿:本跑 m10 花了 **704.5 s**(M1018 的两跑里没这么长),
是 ODDISH 练级 + 道馆两次尝试的账。

并行的 800 s **就是最慢那一段**(m10 那一段 799.3 s)—— 16 段里 15 段都在它跑完之前
结束了;`--jobs` 再大也压不动它(§4)。顺带:第一趟并行(修 bug 前)是 **14/16**,
两段红照出两个潜伏 bug(§4.1)。

## 1. `--checkpoints`：抓档 + 自检

`ev(mid, st)`(每个里程碑自己的收尾)之后:`settle_field()` 把还在跑的过场/对话框
推进到"野外 + 无脚本"→ `require(mode == "overworld")` → `g.save()` → 把
`play.json` 拷成 `<DIR>/<milestone>.json`。四条自检(任何一条不满足就抛,run 红):

1. **文件在、非空**;
2. **这次 save 确实改写了它** —— 与 save 前的字节逐字节比较(`before != after`);
3. **大小与上一个检查点不同** —— 档没变就是"写的是上一段的档";
4. **写档时 `mode == "overworld"`** —— 在对话/菜单/战斗里存的档会让下一段从错误的屏起跑
   (`settle_field` 先试着把控制权要回来,要得回来才存)。

`<DIR>/manifest.json` 每次抓完立刻重写(中途挂了也留得下已经抓到的那些),末尾再写一次
带整跑结论;字段:`engine_commit`/`captured_at`/`command`/`status`/`wall_seconds`/
`battles`/`whiteouts`/`checkpoints[]`(`bytes`+`sha256`+`wall_seconds`+`leg_seconds`)/
`recapture_when`。

**隔离树的 commit 从哪来**:那次跑到的是 `rsync --exclude .git` 出来的工作树(主树里另一个
代理在反复重建 release 二进制),所以 `engine_commit()` 加了一条 `FRLG_ENGINE_COMMIT`
覆盖 —— 抓档那趟用它写进了主树的 HEAD `e029b9f1f4c786d3ddde32c951cbf2650b15b95f`。

## 2. `--from MID --until MID`：段

* `--from MID`:把 `<checkpoints>/MID.json` **拷进本段自己的空输出目录**当
  `play.json`,`Game(save_path=…)` 的"存档在就 `--load`"让游戏从该状态起跑;
* 段跑的是表里 **MID 之后**的里程碑,到 `--until`(含)为止(`--from start` = 新游戏);
* 检查点集对段**只读**(带 `--from` 的跑不写回 `<DIR>`),16 个段能同时读同一份库;
* 报告与线性跑同构,多一个 `segment` 字段;`milestones_total` 是**本段**的长度。

实测(隔离树,`--from m01_boot --until m02_starter`,证据 `/tmp/m1024/evidence/`)：
`[ok] m02 at PalletTown_ProfessorOaksLab (6,8) t=5.6s`,1 场战斗,exit 0。

## 3. 抓档那趟(线性 + `--checkpoints`)

命令(隔离树):

```
cd /tmp/m1024/iso/firered
FRLG_ENGINE_COMMIT=e029b9f1f4c786d3ddde32c951cbf2650b15b95f \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1024/capture-linear
```

**结果**:**16/16 pass**、exit 0、**battles 452 / whiteouts 17**、**墙钟 1790.9 s**;
证据 `/tmp/m1024/capture-linear/first-clear-report.json`(副本
`/tmp/m1024/evidence/linear-first-clear-report.json`)。

16 个检查点(`manifest.json` 的 `checkpoints[]`,sha256 为前 12 位):

| 里程碑 | 字节 | sha256 | 该段(s) | 累计(s) | 落点 |
|---|---|---|---|---|---|
| m01_boot | 6411 | 62a163c62112 | 2.2 | 2.2 | PalletTown_PlayersHouse_2F (6,6) |
| m02_starter | 8631 | 6afb9c219361 | 5.6 | 7.8 | PalletTown_ProfessorOaksLab (6,8) |
| m03_to_viridian | 8981 | a6f3d1a49061 | 11.4 | 19.2 | ViridianCity (24,39) |
| m04_parcel | 9105 | 10be3018d582 | 1.0 | 20.2 | ViridianCity_Mart (4,3) |
| m05_dex | 9504 | 19b791749ac5 | 5.7 | 25.9 | PalletTown_ProfessorOaksLab (6,4) |
| m06_forest | 9990 | 5b16198b30d6 | 209.6 | 235.5 | PewterCity (15,18) |
| m07_boulder | 10511 | 3a5124a42247 | 78.3 | 313.7 | PewterCity_Gym (6,6) |
| m08_route3 | 12434 | c55e45c4c192 | 49.7 | 363.4 | MtMoon_1F (18,37) |
| m09_cerulean | 13160 | c58b431b7490 | 141.9 | 505.3 | CeruleanCity (0,20) |
| m11_rival | 14844 | 9ef543981281 | 277.5 | 782.8 | CeruleanCity (23,6) |
| **m10_cascade** | 17090 | 5c0d2e4691f3 | **704.5** | 1487.3 | CeruleanCity_Gym (8,7) |
| m12_bill_ticket | 17928 | 7809a957af86 | 56.8 | 1544.1 | Route25_SeaCottage (7,6) |
| m13_captain_hm01 | 19091 | a27747c1879d | 39.8 | 1583.9 | SSAnne_CaptainsOffice (5,5) |
| m14_thunder_badge | 19533 | 5423a583fbb1 | 21.6 | 1605.5 | VermilionCity_Gym (5,3) |
| m15_rock_tunnel | 20583 | 82a91d41128d | 141.6 | 1747.1 | LavenderTown (6,5) |
| m16_rainbow_badge | 21290 | 76dc6716e849 | 43.8 | 1790.9 | CeladonCity_Gym (6,5) |

(共 219 086 B ≈ 214 KB。逐档状态表见 `/tmp/m1024/evidence/checkpoint-summary.txt`。)

**档里有什么**(抽查证明它们是**真存档**,不是"能启动就行"的空壳)：

* m01_boot:卧室 (6,6)、无队伍、钱 3000、`dex 0/0`;
* m05_dex:CHARMANDER L8、`POKE_BALLx5`、`VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB = 6`
  (图鉴刚交付)、`VAR_MAP_SCENE_VIRIDIAN_CITY_MART = 2`(包裹已拿);
* m07_boulder:一枚徽章(`FLAG_BADGE01_GET`)、`TM39x1`、`last_heal` 在 Pewter 中心;
* m16_rainbow_badge:四枚徽章、`play_frames` 145 万+(整条线累积的游戏帧)。

**档里没有 RNG** —— 每个档的键里都查不到 `rng`/`rand` 字段(这就是第 4 节"不同相"的
根据;`SaveState` 的 `EncounterRng` 不进存档)。

## 4. 并行那趟(修完 bug 的最终跑)

```
cd /tmp/m1024/iso/firered
python3 scripts/playthrough_parallel.py --jobs 4 --output /tmp/m1024/parallel-final
```

**结果:16/16 段全绿、`status pass`、exit 0;整场墙钟 800.0 s(13.3 分)**;
合并报告 `/tmp/m1024/evidence/parallel-final-report.json`(整场日志 `parallel-final.log`)。
合并报告的字段:`milestones` 16 个(按表拼回)、`battles` **520**、`whiteouts` **8**、
`wall_seconds` **799.3**(最慢段)、`elapsed_seconds` 800.0、`sum_segment_seconds`
1686.5、`orphans_killed []`。

逐段(计划序;`est` = 用线性抓档的 leg 时间做的调度估计,`--list` 会打出来):

| 段 | 起点档 | est(s) | 实测墙钟(s) | battles | whiteouts | 状态 |
|---|---|---|---|---|---|---|
| seg01_m01_boot | 新游戏 | 2 | 2.2 | 0 | 0 | PASS |
| seg02_m02_starter | m01_boot | 6 | 5.6 | 1 | 0 | PASS |
| seg03_m03_to_viridian | m02_starter | 11 | 11.4 | 5 | 1 | PASS |
| seg04_m04_parcel | m03_to_viridian | 1 | 1.0 | 0 | 0 | PASS |
| seg05_m05_dex | m04_parcel | 6 | 8.0 | 4 | 1 | PASS |
| seg06_m06_forest | m05_dex | 210 | 48.7 | 20 | 1 | PASS |
| seg07_m07_boulder | m06_forest | 78 | 100.2 | 89 | 1 | PASS |
| seg08_m08_route3 | m07_boulder | 50 | 40.5 | 19 | 0 | PASS |
| seg09_m09_cerulean | m08_route3 | 142 | 19.3 | 7 | 0 | PASS |
| seg10_m11_rival | m09_cerulean | 278 | 282.4 | 243 | 1 | PASS |
| **seg11_m10_cascade** | m11_rival | **704** | **799.3** | 88 | 0 | PASS |
| seg12_m12_bill_ticket | m10_cascade | 57 | 50.8 | 7 | 0 | PASS |
| seg13_m13_captain_hm01 | m12_bill_ticket | 40 | 39.0 | 7 | 1 | PASS |
| seg14_m14_thunder_badge | m13_captain_hm01 | 22 | 21.3 | 3 | 0 | PASS |
| seg15_m15_rock_tunnel | m14_thunder_badge | 142 | 200.7 | 22 | 1 | PASS |
| seg16_m16_rainbow_badge | m15_rock_tunnel | 44 | 49.6 | 5 | 1 | PASS |

**墙钟对比(同一棵树、同一份脚本)**:

| | 线性(权威) | 分段并行(jobs 4) | 比 |
|---|---|---|---|
| 墙钟 | 1790.9 s(29.8 分) | **800.0 s(13.3 分)** | **2.24×** |
| 里程碑 | 16/16 | 16/16 | — |
| 段墙钟之和 | — | 1686.5 s(与线性同一量级) | — |
| 最长的单段 | m10 那一腿 704.5 s | **m10 那一段 799.3 s** | — |
| battles / whiteouts | 452 / 17 | **520 / 8** | 不同相(见 §5.3) |

**这条并行墙钟的形状**:800 s **就是**最慢那一段(seg11_m10_cascade 799.3 s)——
`--plan every` 的并行墙钟 = **最长的单个里程碑**,`--jobs` 再大也压不下去(其余 15 段
合计 887 s,全都在它跑完之前结束了)。所以本片的目标"最长一段 + 开销"在 **jobs 4** 下
已经达到(开销 = 1.7 s:调度 + 起进程);要再往下压,只能**把长腿本身切细**(m10 的
"24 号路抓 ODDISH + 练级 + 道馆"里有天然的中间态可以存) —— 留给下一片(§7)。

调度用的 `est` 是从检查点清单里抄的线性 leg 时间(`leg_seconds`),**只用来排序**
(最长的段先发),不当门控;jobs 4 下 m10 那段第一个发出去,所以它一结束整场就结束了。

### 4.1 第一次跑是红的：两个潜伏 bug 被"不同相"照出来

第一次(修 bug 前)的合并报告:`status fail`、**14/16 段绿 / 2 段红**、墙钟 **794.4 s**、
逐段之和 1677.8 s;证据 `/tmp/m1024/evidence/parallel-run1-red-report.json`(整场日志
`parallel-run1-red.log`)。两段的红都是**段的起点/骰子变了才暴露的驱动缺陷**(线性跑在
它自己的随机流里从没走到那一步):

1. **seg14_m14_thunder_badge** —— `AssertionError: nav_to(9,13) failed after 240
   replans at ('VermilionCity_Gym', 10, 13)`。诊断(隔离树,`/tmp/m1024/diag_m14b.py`
   的原始输出):这一轮骰子把**第一个锁**放在 **can 5**(= (9,10)),它的邻居只有
   **can 10**((9,12));`read_gym_can` 老代码**永远站在罐子的正下方** (x, y+1),而
   can 10 的正下方 (9,13) 站着训练家 **`VermilionCity_Gym_EventScript_Dwayne`** ——
   grid 说那格可走(`.`),BFS 1 步到达,但 `nav_to` 会避让 NPC 占位,于是 240 次
   重规划全烧在"到不了"。**修**:`can_stand_tiles()` 改成"站在罐子的四个邻居里任一
   没被 NPC 占的格子、朝它按 A"(罐子的脚本挂在它自己的 metatile 上,四个方向都算
   互动 —— 真机验过:站 (10,12) 朝左 → `The second electric lock opened!`),一次
   读不出来再换一边。
2. **seg07_m07_boulder** —— `Whiteout: the party fainted, back at
   ('PewterCity_PokemonCenter_1F', 7, 4)`,即**白灭从腿里逃了出来**。m07 的注释写着
   "a lost leader fight is a whiteout … so the ladder is 'grind two more levels and try
   again'",但循环体**没有 `except Whiteout`** —— `grind_lead` 内部吃掉自己的白灭,
   `fight()`/走上中心的 `heal_at_center` 那几次白灭没人接。**修**:一个 pass 抽成
   `_boulder_attempt()`,外层 `for attempt in 1..3` 接 `Whiteout`(经验保留、回中心
   补两级再来,三次都不行才抛)。

两条修完单跑复验:

| 段 | 修前 | 修后 |
|---|---|---|
| m07(从 m06 的档起) | FAIL 75.9 s,白灭逃逸 | **PASS 101.3 s**、89 战 1 白屏(白灭被梯子消费,第二次得手) |
| m14(从 m13 的档起) | FAIL 20.9 s,罐子读不到 | **PASS 21.4 s**、3 战 0 白屏 |

两次单跑的命令与全量日志:`/tmp/m1024/verify-m07.log`、`/tmp/m1024/verify-m14.log`。

**这两条改动对抓档那趟是"路径保持"的**:老代码在抓档那趟的骰子下两条路都走通了
(没有白灭、罐子的下方空格),新代码只在"老代码会死"的分支上分岔 —— 所以检查点集
的 16 个档不受影响(要复核就是重抓一次 diff sha256,见 §7)。

## 5. 抽查

### 5.1 终点状态对拍(稳定字段)

`/tmp/m1024/compare_states.py`(线性报告 vs 合并报告),原始输出
`/tmp/m1024/evidence/state-comparison.txt`:

* **`map`/`x`/`y` 16/16 全等** —— 每一段的终点落点与线性跑同一里程碑**逐格相同**;
* `dex` 14/16 相同,2 个里程碑差一个野怪:m06(seen 7→8)、m12(caught 6→7)—— 正是
  "路上遇到的野怪不同"这一条;
* 钱从 m06 起分开(m01–m05 两跑**逐枚相同**,m06 起 2764 vs 2988 …),白屏/战斗数
  452/17 vs 520/8 —— 随机流不同相,见 §5.3。

### 5.2 更早的档必须红

用 m05 的档冒充 m06 的档跑 m07 段(`/tmp/m1024/evidence/negative-early-checkpoint.log`):

```
mkdir -p /tmp/m1024/ckpt-early
cp scripts/playthrough-checkpoints/m05_dex.json /tmp/m1024/ckpt-early/m06_forest.json
python3 scripts/playthrough_frlg.py --checkpoints /tmp/m1024/ckpt-early \
    --from m06_forest --until m07_boulder --output /tmp/m1024/seg-early-red
```

原始输出(节选,exit **1**):

```
[ckpt] segment starts from /tmp/m1024/ckpt-early/m06_forest.json (9504 bytes)
{"status": "fail", "error": "m07_boulder: Replan: plan stale: warp (17, 25) expected
 PewterCity_PokemonCenter_1F, at ('PalletTown_ProfessorOaksLab', 6, 4) — at
 PalletTown_ProfessorOaksLab (6,4)", "reached": [], "milestones_total": 1,
 "battles": 0, "whiteouts": 0, "wall_seconds": 0.0, ...}
EXIT=1
```

段确实**依赖自己的起点**:拿"大木研究所刚拿到图鉴"的档去跑"尼比道馆"那段,第一步
的走位计划就对不上(计划要求站在 Pewter 中心门口,玩家在 Pallet 的研究所),段立刻红。

### 5.3 RNG 不同相(本片不修,只写清)

`SaveState` 里**没有随机流**(每个检查点 JSON 的键里都没有 `rng`/`rand`;`EncounterRng`
是进程内的 `state: u32` + `calls: u64`),所以:

* 从检查点起跑的段**自己掷骰子** —— `battles` 520 / `whiteouts` 8 ≠ 线性跑 452 / 17;
* 但两跑的**落点**逐格相同(§5.1):被检查点带过去的"旗标 + 走位"决定了路线,骰子只
  决定"路上打了几只、掉了几点血";
* 所以门控断言的是 **16/16 + 每段退出码 0**,**没有**任何地方断言 `battles`/`whiteouts`
  (battery 阶段只取退出码;`playthrough_parallel.py` 把两个数**报出来**);
* 顺带量到一件事:**线性跑自己是确定性的**(M1018 两跑 452/17 逐字段相同,本跑又是
  452/17)—— 所以"不同相"不是抖动,而是**换起点必然换相位**;段内再跑一次(同一档、
  同一二进制)会得到同一组骰子。

### 5.4 线性阶段还能用(playthrough_full)

`playthrough_full` 就是 `playthrough_frlg.py --output <dir>`(整表)。修完两个 bug 之后
用 `--until m05_dex` 跑了一半(`/tmp/m1024/evidence/playthrough-full-partial.log`):
**5/5、exit 0、26.0 s**(`--until` 是 M1024 加的,不写就是整表 27–29 分钟)。**没有**
在修完后整跑一次 16/16 的线性门:抓档那趟(修之前)是 **16/16 / 452 / 17 / 1790.9 s**,
两条改动按 §4.1 的分析在抓档那条路径上是保持的;要贴"修后线性 16/16"的封条就跑
`bash scripts/battery.sh --only playthrough_full`(约 29 分钟)。

## 6. 门控接线

* `scripts/battery.sh`:`playthrough` → `playthrough_parallel.py --jobs 4`
  (阶段说明"分段并行 16 段";`est` 480 → 840 s,本跑实测 800 s);新增
  `playthrough_full`(线性,权威,`est` 1740 s);`--quick` 两个都跳;
  阶段 id 列表、`--only` 用法都写进头注释。
* `docs/TEST_REGRESSION.md`:§0.5 命令块(分段并行 / 单段 / 线性 / 重抓)、
  `--quick` 那一条、阶段表两行、新增 **§3.1 分段并行** 一节(机制 + RNG 注意事项 +
  何时重抓)。
* **oracle 与分段不许同时跑**:唯一的原因仍是那条共享的
  `tools/mgba/visual_script.txt`(分段自己不碰 mGBA);battery 的阶段本来就串行。

其余门控(隔离树,`e029b9f1` 的 crates + 本片脚本):

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1488 passed / 0 failed / 10 ignored**(52.06 s) | `/tmp/m1024/evidence/unit-app.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed**(1.88 s) | `/tmp/m1024/evidence/unit-data.log` |
| 内容回归 | **37/37 pass**、exit 0 | `/tmp/m1024/evidence/content/report.json` |
| `move_animation_differential.py --selftest` | **ALL PASS**、exit 0 | `/tmp/m1024/evidence/move_anim_selftest.log` |

(这两个 `cargo test` 与内容回归跑的是**隔离树**:主树里另一个代理正在改
`crates/firered-app/src/move_anim.rs` 并反复重建 release 二进制,所以隔离树的 crates
是 18:22 的**快照**(HEAD e029b9f1 + 那边在途的 move_anim 改动)。隔离树没有 `.git`,
`git rev-parse HEAD` 会失败 —— 所以 `content_regression.py` 那次是用一个只答
`rev-parse HEAD` 的假 `git`(`/tmp/m1024/fakebin/git`)跑的,报告里的 `engine_commit`
因此仍是真值 `e029b9f1…`;驱动器自己那条走 `FRLG_ENGINE_COMMIT` 环境变量。副作用:
`move_anim` 自检的 layer 4 打出 "2 name(s) since implemented
(AnimTask_SmokescreenImpact, AnimTask_Splash)" —— 那是**那边在途代码**比它自己的基线
多实现两条,与本片无关。)

**父代理的合并复核（主树 = M1023 + M1024 两片）**：完整电池 21 阶段 **全部 PASS、39 分 25 秒**
（`oracle` 924 s 全 79 场景严格；`playthrough` = **分段并行 16 段 × 4 jobs，814 s**、
合并报告 `16/16`、`battles 520 / whiteouts 8`、`sum_segment_seconds 1714.4`；
`playthrough_full` 默认不在表里），证据 `/tmp/m1024/battery/`，日志 `/tmp/m1024/battery-run.log`。

## 7. 坑与遗留

1. **并行墙钟的下限是"最长的单个里程碑"**,不是"总量 ÷ jobs"。本跑里 m10 那一段
   799.3 s 就是整场的 800 s —— 想把门控压到 6–8 分钟,得**把长腿本身切开**(在 m10 的
   "抓 ODDISH / 练到 16 / 道馆"之间再存一两个档)。本片没做:那要往 `MILESTONES` 里加
   子目标(报告里 `milestones` 的语义要跟着变),是下一片的活。
2. **检查点集是 18:22 那棵树 + 修 bug 前的脚本产的**(manifest 的 `engine_commit`
   = `e029b9f1`)。两条 bug 修复按 §4.1 是路径保持的,但**严谨做法是重抓一次**再
   `diff manifest.json` 的 sha256 —— 重抓命令就是 §3 那条(29 分钟)。
3. **`--jobs 4` 是配置,不是上限**:机器 12 核,4 个段时每段 1 核;jobs 再大也不压墙钟
   (见 1),但会让 `sum_segment_seconds` 更快收敛 —— 没用上。
4. **`frlg.Game` 的启动重试会留孤儿进程**(一个第一次没应答的 `firered-app` 不受
   `close()` 管,实测抓到过一次);`playthrough_parallel.py` 收尾时按 `--save` 路径
   扫自己这一场的残留并杀掉(`orphans_killed`,本跑为空)。
5. **段的日志在 `$OUT/segments/<seg>.log`,不在段目录里** —— 驱动拒绝非空 `--output`
   (不覆盖证据),日志文件先进去会让段自己报"use an empty output directory"(本片
   踩过一次)。
6. 段跑**不回写检查点目录**(带 `--from` 的跑只读它),所以 16 个段可以同时读同一份库;
   想刷新某个档就单独跑一次不带 `--from` 的段(那是 `--from start`),或者在抓档那趟
   里重来。
7. `m14` 的罐子修复是"四面都试":如果哪天训练家会走动(本片没有),读罐子的先后顺序会
   影响结果 —— 现在的顺序是 下 → 上 → 右 → 左(下优先,和旧行为一致)。

## 8. 证据清单(全部在 `/tmp/m1024/`)

| 文件 | 是什么 |
|---|---|
| `capture-linear/first-clear-report.json` | 抓档那趟的完整报告(16/16、452/17、1790.9 s) |
| `evidence/linear-first-clear-report.json` | 同上(副本,防 /tmp 被清) |
| `evidence/linear-first-clear-progress.json` | 抓档那趟的进度文件(含逐里程碑快照) |
| `scripts/playthrough-checkpoints/manifest.json`(隔离树)/ `firered/scripts/playthrough-checkpoints/manifest.json`(主树) | 检查点清单:commit、字节数、sha256、逐段墙钟、何时重抓 |
| `evidence/checkpoint-summary.txt` | 16 个档的状态表(map/钱/队伍/徽章/背包/帧数,证明是真存档) |
| `parallel-final.log` + `evidence/parallel-final-report.json` | **最终并行跑**(16/16、800.0 s)的日志与合并报告 |
| `parallel-jobs4/first-clear-report.json` + `evidence/parallel-run1-red-report.json/log` | 第一趟并行(14/16)的合并报告与日志(两个 bug 的现场) |
| `evidence/state-comparison.txt` | 线性 vs 并行的稳定字段对拍(map/x/y 16/16 相同、dex 2 处差) |
| `evidence/negative-early-checkpoint.log` | "更早的档必须红"的原始输出(exit 1) |
| `evidence/verify-m07.log` / `verify-m14.log`(以及 `verify-m0[7]/verify-m14/` 两个输出目录) | 两条 bug 修复后的单段复验(PASS 101.3 s / 21.4 s) |
| `evidence/playthrough-full-partial.log` | 修完后线性阶段还能用(`--until m05_dex`,5/5、26.0 s) |
| `evidence/unit-app.log`、`unit-data.log`、`content/`、`content.log`、`move_anim_selftest.log` | 四道门(app 1488/0/10、data 320、内容 37/37、招式动画自检 ALL PASS) |
| `evidence/diag_m14b.py` 输出(`diag_m14b.py` 本体在 `/tmp/m1024/`) | m14 罐子 bug 的诊断:罐子、grid、NPC、BFS 全打印 |
| `diag_m14.py`、`diag_m14c.py`、`compare_states.py`、`checkpoint_summary.py`、`fakebin/git` | 本片用到的诊断/对拍小工具(不是仓库的一部分) |
