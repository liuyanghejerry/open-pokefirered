# M1038 —— 抽取器的参数分词：RGBDS 的"无逗号按空白分"（B1F barrier 因此没生成）

日期：2026-09-30。仓库 HEAD `e0e42771`（M1037 已提交，工作树干净）。入口：M1037 §5.4
记录的**端口保真缺口** —— `RocketHideout_B1F_OnLoad` 的 barrier 在端口里没生成，
玩家没打 Grunt5 就穿过了 (20..21, 19..21)。

**一句话**：`scripts/extract_object_scripts.py` 的 `split_args()` 只按逗号分词，把原文里
缺逗号的那一行存成了一个合并字符串；补上"无逗号时按空白分"后，`map_scripts.json` 的
那条 `stmts` 变成两个参数，B1F 的 barrier 真的画上了（**ROM 自己的字节**与修复后的
端口逐项吻合）。

## 1. 根因与判定链

### 1.1 原文（缺逗号，上游 master 也这样）

`data/maps/RocketHideout_B1F/scripts.inc:7`：

```
	call_if_not_defeated TRAINER_TEAM_ROCKET_GRUNT_12 RocketHideout_B1F_EventScript_SetBarrier
```

宏是 `.macro call_if_not_defeated trainer:req, dest:req`（`asm/macros/event.inc:1760`），
两个参数都 `:req`；展开是 `checktrainerflag \trainer` + `call_if FALSE, \dest`。

### 1.2 ROM 自己的字节（本片新做的独立 oracle，`probe/rom_onload.py`）

`assets/1636 - Pokemon Fire Red (U)(Squirrels).gba` 的 sha1 `41cb23d8…fdc` **等于**
`firered/firered.sha1`（pret 构建的期望值），所以它就是那行汇编的产物：

```
RocketHideout_B1F_EventScript_SetBarrier  (pointer 0x08161233, file 0x161233)
  0x161233: a2 setmetatile 20, 19, 0x2CE, 1
  0x16123C: a2 setmetatile 21, 19, 0x2CF, 1
  0x161245: a2 setmetatile 20, 20, 0x2D6, 1
  0x16124E: a2 setmetatile 21, 20, 0x2D7, 1
  0x161257: a2 setmetatile 20, 21, 0x282, 0
  0x161260: a2 setmetatile 21, 21, 0x282, 0
  0x161269: 03 return
references to 0x08161233: ['0x1611a5']
RocketHideout_B1F_OnLoad  (file 0x1611A0)
  0x1611A0: 60 6a 01        checktrainerflag 0x016a (362)
  0x1611A3: 07 00 33 12 16 08  call_if FALSE, 0x08161233  (SetBarrier)
  0x1611A9: 02              end
```

* `0x016a` = 362 = `trainers.json` 里 `TEAM_ROCKET_GRUNT_12` 的下标 361 + 1
  （`TRAINER_NONE` 占 0）；
* `ScrCmd_checktrainerflag` 写 `comparisonResult = HasTrainerBeenFought(index)`
  （`src/scrcmd.c:1911-1917`），`call_if` 的 condition 0 = `sScriptConditionTable[0]`
  = "<" = **只在"没打过"时成立**（`src/scrcmd.c:65-74,162-169`）；
* 也就是说：**原作确实有这道 barrier**，条件就是 Grunt5 的击败旗标；
* 推论：那行"没逗号"的调用在 pret 的构建里就是**两个参数**（否则 ROM 的字节不会长
  成这样），抽取器读成一个是端口的缺口。

### 1.3 另一处同类写法（本片顺带量到）

`data/scripts/pkmn_center_nurse.inc:8` 的 `case 1 EventScript_PkmnCenterNurse_Goodbye`
同样是缺逗号；`case_macro` 早先已经用 `split_arity()` 局部兜住，所以它一直是好的。

### 1.4 语料审计（`/tmp/m1038/audit_split.py`，输出 `evidence/audit-split.txt`）

全语料（`data/maps/*/scripts.inc` + `data/scripts/*.inc` + `data/event_scripts.s`）里，
新旧分词结果不同的行**只有上面那两行**；脚本参数位置没有带引号/带空格的合法参数
（引号只出现在 `data/event_scripts.s` 的 `#include "…"` 行，抽取器根本不把
`cur is None` 之前的行当语句）。

## 2. 修法（`scripts/extract_object_scripts.py`）

`split_args()`：`rest` 里**没有逗号**时按空白分（`MACRO_ARG_BLANKS`），有逗号时维持
原样（`MACRO_ARG_SPLIT`）。`split_arity()` 的注释改为"`split_args` 已经照汇编器的
读法分词了，这里只是 token 数的兜底"。

```python
def split_args(rest: str):
    rest = rest.strip()
    if not rest:
        return []
    if "," not in rest:
        return [a for a in MACRO_ARG_BLANKS.split(rest) if a]
    return [a.strip() for a in MACRO_ARG_SPLIT.split(rest) if a.strip()]
```

**没动 `crates/`**：执行器那条 `call_if_not_defeated` 本身没问题
（`crates/firered-app/src/game.rs:20642-20646` 读 `args[0]`/`args[1]`），缺的只是存下来
的参数。

## 3. 重生成与资产差异

```
python3 scripts/extract_object_scripts.py
  wrote objects.json: 1250 object scripts, 1233 runnable (5815 compiled labels, 0 declined)
  wrote triggers.json: 491 trigger scripts, 476 runnable (491 compiled labels)
  wrote map_scripts.json: 163 maps with a script table, 209 labels, 183 runnable
```

* 只有 `assets/scripts/map_scripts.json` 变化（`git status` 只有它一个 M）；
  `objects.json` / `triggers.json` / `map_references.json` / `specials.json` 逐字节不变
  （计数也不变：runnable 数、declined 数都没动 —— 那条 `call` 早就靠闭包取末段标签
  接上了，坏的只是**存下来的 args**）；
* 差异就是 `/tmp/m1038/before` → `/tmp/m1038/after` 的那 3 行：

```
-       "TRAINER_TEAM_ROCKET_GRUNT_12 RocketHideout_B1F_EventScript_SetBarrier"
+       "TRAINER_TEAM_ROCKET_GRUNT_12",
+       "RocketHideout_B1F_EventScript_SetBarrier"
```

* `python3 scripts/extract_object_scripts.py --check` → `object scripts are up to date`（exit 0）。

## 4. 两条行为断言

### 4.1 没打 Grunt5 时 barrier 是障碍（原始输出）

路由未改、直接用 M1037 的老走位跑 m18 单腿（**红**，`evidence/leg-blocked.log`）：

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) python3 scripts/playthrough_frlg.py \
  --checkpoints scripts/playthrough-checkpoints --from m17_saffron_city \
  --until m18_silph_scope --output /tmp/m1038/leg-blocked
  [hideout] the LIFT KEY in the bag at ('RocketHideout_B4F', 3, 3)
{"status": "fail", "error": "m18_silph_scope: AssertionError: the down press at (20, 18)
 never landed on (20, 19): at ('RocketHideout_B1F', 20, 18); the tile ahead reads '#',
 npcs [(4,9,Grunt2), (23,12,Grunt1), (6,32,Grunt4), (10,22,Grunt3), (21,27,Grunt5),
 (5,16,ItemEscapeRope), (1,22,ItemHyperPotion)] — at RocketHideout_B1F (20,18)",
 "battles": 4, "whiteouts": 0, "wall_seconds": 19.7}
```

玩家在障碍通道北口 (20,18) 按不下 `(20,19)`，**读到的就是 `'#'`** —— barrier 真的画上了。

### 4.2 打掉 Grunt5 之后 `RemoveBarrier` 把它清掉（同一趟 PASS 的原始输出）

tail 的第一步 `b1f_barrier_grunt`（`m18c_lift` 边界之后，见 §5）：B4F 东的落点 → 车到
B1F 走廊 (24,25) → **断言一** → 走到 (21,26) 搭话开战（`road_battle` 打赢）→ **断言二**
→ 真的往北走过那四格再走回 → 车回 B4F 东。

```
  [hideout] the B1F barrier stands while Grunt5 does ({(20, 19): '#', (21, 19): '#',
             (20, 20): '#', (21, 20): '#'}); the walk north is refused
  [hideout] Grunt5's defeat cleared the barrier ({(20, 19): '.', (21, 19): '.',
             (20, 20): '.', (21, 20): '.'}); the walk north crossed it
```

（前一行还带 [`road] the sight lines close (20,18): nav_to(20,18) failed after 30
replans at ('RocketHideout_B1F', 24, 25) — walking through`：端口自己的 BFS 承认
"北边过不去"，随后那条被拒的定向走也失败 ⇒ 断言成立。）


## 5. 走位改动（`scripts/playthrough_frlg.py`）

barrier 变真之后，M1037 的返程（B4F 西 → B1F 北 (17,2) → **穿过障碍通道** → 电梯垫）
走不通了 —— 而且这不是"绕一下"能解决的：**离线洪泛 + ROM 数据一致地表明**
（`probe/connect.py`；碰撞位取自 `map.bin`，它与 ROM 0x3054B8 处逐字节相同）：

* B1F：北半 + 走廊 + 障碍通道是一坨 281 格；**走廊（Grunt5、电梯垫）与 B1F 北半之间
  只有 (20..21, 19..21) 这条通道**，barrier 画上的四格 (20,19)(21,19)(20,20)(21,20)
  是唯一连接；
* B1F 的西南屋（(15,30) 楼梯所在，162 格）与走廊之间隔着 x=18,19 的墙，**互不可达**；
* B4F 两半（138 / 178 格）互不可达（与 M1037 §1.3 一致）。

也就是说：**走廊是"只有轿厢（和 B2F 的迷宫）进得去"的口袋**。改法照原作玩法走
（IGN 的攻略路线：拿到 Lift Key 后回 B2F 走迷宫到电梯，「Return to the elevator and
go to floor B1F. There is a Team Rocket Grunt to your left」—— Grunt5 是**坐电梯到 B1F
时在走廊里**打的，打完 barrier 就是北边的近路）：

| 位置 | 改动 |
|---|---|
| `HIDEOUT_BACK` | 砍掉后半段（原来 (28,2) 楼梯上 B1F、再往南穿屏障），**到 B2F 东厅 (28,3) 为止** |
| `HIDEOUT_MAZE_IN` / `HIDEOUT_MAZE_OUT`（新，`hideout_lane_table`） | B2F 的面板迷宫：东厅 (28,3) → 电梯垫下 (28,17)，**73 跳**逐跳表（`probe/gen_maze_lane.py` 从离线解算器生成，并在解算器里回放校验） |
| `take_ball(g, stand, face, item, …)`（新） | 迷宫路由 (2,5) 的 **Moon Stone 球**正中穿过 —— 球在时那格是墙；玩家会捡起来（`finditem`），所以先站 (2,4) 按 A，以**进包**为硬判据 |
| `hideout_maze(g)`（新） | `MAZE_IN` → `take_ball` → `MAZE_OUT` |
| `hideout_lift(g, floor, item, pad=None)`（泛化） | 新增 `pad="B2F"`：从 B2F 的 (28,17) 面朝上按上进货厢（其余逻辑不变；`pad=None` 的旧推断保持原样，B4F/B1F 的调用一字未动） |
| `back_to_the_lift`（m18 第三段） | `HIDEOUT_BACK` → `hideout_maze` → `hideout_lift(g, "B4F", pad="B2F")` → `HIDEOUT_EAST` → `m18c_lift`（边界不变） |
| `b1f_barrier_grunt(g, …)`（新，tail 第一步） | B4F 东的落点 → 车到 B1F 走廊 → **断言一**（四格 `'#'`、北向 `walk` 被拒）→ 走到 (21,26) 搭话开战（`road_battle`）→ 打赢后**断言二**（四格是地板、往北走过再走回）→ 车回 B4F 东 |
| tail 循环 | `(b4f_kit, b4f_door_grunts, b4f_giovanni, b4f_take_scope)` → `(b1f_barrier_grunt, b4f_kit, …)` |

**为什么这么切**：`b1f_barrier_grunt` 在 **`m18c_lift` 边界之后**（tail 的第一步），
所以 29 个检查点的状态语义不变（M1037 §8.3 的口径）—— 而且它顺手修好了 `b4f_kit`：
`b4f_kit` 的"出门治疗"要往北穿那条通道，只有 Grunt5 倒下才走得通（M1038 之前它靠的
正是"barrier 没画上"这个 bug）。`b1f_barrier_grunt` 用 `FLAG_DEFEATED_TEAM_ROCKET_GRUNT_12`
做幂等：从 `m18c_lift` 续跑的段如果前一趟已经打过他，整步是 no-op。

**离线对拍**：迷宫的 73 跳与解算器逐跳一致（`evidence/maze-lanes.txt` 里有回放校验的
落点：(28,3)→(2,4)、(2,5)→(28,17)）。

## 6. 检查点 / 并行

`b1f_barrier_grunt` 落在 **`m18c_lift` 边界之后**（tail 的第一步），所以 29 个检查点的
状态语义不变（M1037 §8.3 的口径），**不需要重抓**；受影响的只有"从某个档续跑的段"的
tail：`b4f_kit` 的出门治疗现在依赖 barrier 已经打开（这正是 `b1f_barrier_grunt` 放在
它前面的原因）。

实测：**`seg10_m18_silph_scope`（从 m18c 那份老档续跑）PASS 38.2 s / 3 战 / 0 白屏**
—— 续跑时 B1F 的 `OnLoad` 照样画上 barrier（Grunt5 未败），`b1f_barrier_grunt` 打掉他、
过道打开，tail 走完；也就是说**老检查点确实还有效**（这正是 M1037 §8.3 那条口径要的性质）。

## 7. 门控

| 门 | 结果 | 证据 |
|---|---|---|
| `python3 scripts/extract_object_scripts.py --check` | up to date（exit 0） | 本片 |
| `verify_script_coverage.py` | **新旧逐字节相同**（1250/1250/1233 runnable、map scripts 163/209/183、triggers 491/476、text 5577、gap 17 条、story_text 191 行） | `evidence/coverage-before.log`、`coverage-after.log` |
| `verify_script_coverage.py --calibrate` | exit 0（新旧同） | `evidence/coverage-before-calibrate.log`、`…-after-calibrate.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（1.90 s） | `evidence/unit-data.log` |
| `cargo test -p firered-app --lib` | **1507 passed / 0 failed / 11 ignored**（47.78 s） | `evidence/unit-app.log` |
| 内容回归 | **37/37 pass、0 fail** | `evidence/content.log` |
| m18 单腿（老走位，红） | **fail**：`(20,18)` 按不下 `(20,19)`、读到 `'#'`（§4.1） | `evidence/leg-blocked.log`、`/tmp/m1038/leg-blocked/` |
| m18 单腿（新走位） | **PASS、exit 0、t=66.8 s**：8 战 / 0 白屏 / 落点 `RocketHideout_B4F (20,4)` / bag 尾 `['LIFT_KEYx1','MOON_STONEx1','SILPH_SCOPEx1']` / trainers 73 / dex [59, 7]；两条 barrier 断言都在这一趟里（§4.2） | `evidence/leg6.log`、`/tmp/m1038/leg6/` |
| 并行 `--jobs 8 --budget 240 --plan auto` | **18/18、status pass**；10 段全绿，整场墙钟 **325.1 s**、`sum_segment_seconds` 1296.7 s、最慢段 `seg08_m13_captain_hm01` **324.4 s**；**`seg09_m18c_lift` 225.3 s**（新增迷宫，est 211 s）、**`seg10_m18_silph_scope` 38.2 s**（旧 M1037 面前是 36.3 s）；battles 506 / whiteouts 7（只报不断言） | `evidence/parallel.log` |

**没有跑**：`scripts/battery.sh`（作业单点名不跑）、检查点重抓（不需要，见 §6）。

**父代理的完整电池（21 阶段）**：**全部阶段 PASS、30 分 35 秒**；`oracle` 893 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **325 s / 18/18**（battles 506 / whiteouts 7，只报）、`move_anim` 四层 PASS。证据 `/tmp/m1038/battery/`，日志 `/tmp/m1038/battery-run.log`。

## 8. 坑与遗留

### 8.1 本片踩的坑（都是**驱动侧**的，端口没动）

1. **`press` 只是排队**：`Game.press` 把按键排进队列，帧得自己走 ——
   `hideout_field` 在"没事发生"时会**立刻**返回（它的循环第一读就是 overworld），
   所以"按 A → 等 field"这种循环其实一帧都没走。修法：循环里显式 `g.step(8)`
   （`b4f_lift_key` 的老写法就是这个）。
2. **`st["flags"]` 里没有训练家的击败旗标**：端口的 `FLAG_DEFEATED_*` 由
   `defeated_trainers` 表回答（`game.rs:23269-23291`），状态里只给一个 `trainers`
   计数。判据要用**计数变化**（或 barrier 格子本身），不能用旗标列表。
3. **Grunt5 的 `sight` 在这条走位上没触发**：(21,26) 站定 / 走上去都不开战（他的
   `MOVEMENT_TYPE_FACE_UP_AND_RIGHT` 在端口里按"玩家在哪边就朝哪边"选朝向，
   而玩家在正下方时朝上那条线并没有开火）。改用**搭话**（游戏厅门卫的同一套写法）
   —— 攻略也是搭话打他的。
4. **`b4f_kit` 的出门治疗需要 barrier 已开**：它的路线（B1F 走廊 → (12,2) 楼梯 →
   游戏厅）要穿那条通道。所以 `b1f_barrier_grunt` 必须在 `b4f_kit` **前面**。

### 8.2 遗留（下一片从这里接）

* **并行门**：**18/18**（§7）。`seg10_m18_silph_scope`（老 M1037 档续跑）38.2 s 绿 ⇒
  老检查点仍有效；若"队伍不合格"那条分支被走到，注意它比 M1037 多了一次车程 +
  Grunt5 一战 + 过道往返。
* **检查点集**：**不需要重抓**（口径见 §6）；`TEST_REGRESSION.md` 的里程碑清单/段落数
  与 `battery.sh` 的 `playthrough` est 仍等 M1037 §6 说的那次重抓一起改（并行实测整场
  325.1 s，与本片改动前的 322.3 s 同量级）。
* **迷宫走位**：`HIDEOUT_MAZE_IN/OUT` 是从离线解算器生成、在解算器里回放校验过的
  （73 跳）；端口的逐跳校验会立刻抓住任何偏差（`hideout_hop` 的报错带 frm/landing/格子）。
* **Moon Stone 必须捡**：不捡就没有 (28,3)→(28,17) 的路（离线洪泛：把 (2,5)
  当墙时 B2F 只有 135 格可达，放开后 330 格、迷宫南北打通）。
* **`b1f_barrier_grunt` 的幂等**：判据是"四格已经是地板"（续跑的段若上一趟已经打过他，
  `OnLoad` 就不会再画），不依赖旗标。
* **端口侧的保真度问题不在本片范围**：Grunt5 的朝向/视线（坑 3）与 M1037 §5.3 的
  "会走动的训练家"是同一类观察；若要把"视线开战"当作常规手段，值得单独量一次
  `MOVEMENT_TYPE_FACE_*` 的朝向选择。

## 9. 证据清单（`/tmp/m1038/`）

| 路径 | 内容 |
|---|---|
| `evidence/rom-onload-decode.txt` | ROM 的 `RocketHideout_B1F_OnLoad` / `…SetBarrier` 字节解码（§1.2 的原始输出） |
| `evidence/audit-split.txt` | 全语料的新旧分词审计（只有两行不同；无引号参数） |
| `probe/rom_onload.py`、`probe/audit_split.py`、`probe/connect.py` | 上面两个 + B1F/B4F 连通性洪泛 |
| `probe/gen_maze_lane.py`、`evidence/maze-lanes.txt` | 迷宫 73 跳的生成 + 在解算器里回放校验（落点 (2,4) / (28,17)） |
| `probe/ball.py`、`probe/ball2.py` | Moon Stone 球的交互探针（warp + 面对 + A） |
| `before/`、`after/` | 重生成前后的 `assets/scripts/*.json`（差异只有那 3 行） |
| `evidence/leg-blocked.log`、`leg-blocked/` | 老走位的红趟（§4.1） |
| `evidence/leg1.log` … `leg6.log`、`leg6/` | 新走位的六趟（leg1–leg5 的红点与修法见 §8.1；leg6 = PASS） |
| `evidence/{coverage-before,coverage-after}{,-calibrate}.log` | 语料覆盖审计（新旧同） |
| `evidence/{unit-app,unit-data,content,parallel}.log` | 门控日志 |
| `evidence/parallel.log` | 并行 18/18（10 段表 + wall/sum） |


