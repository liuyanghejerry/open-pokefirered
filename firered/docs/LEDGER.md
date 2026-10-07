# 台账（FRLG 复刻的进度与剩余任务）

> 这一页是**汇总**：全局进度、当前的门控数字、剩余的活。逐片的细节在
> `docs/PROGRESS.md`（每个里程碑的施工记录）与各片的
> `docs/regression-mNNNN/notes.md`（现场、证据、遗留）；门控的完整口径在
> `docs/TEST_REGRESSION.md`。对比的原作只读参考：`/Users/liuyanghe02/develop/pokefirered`。
>
> 记账日期 2026-10-07，最后提交 `d7d83031`（M1090）。

## 1. 判据（什么叫"对齐"）

一切以 **原作的脚本与数据**为准：`data/maps/*/scripts.inc`、`data/scripts/*.inc`、
`src/*.c` 的行为语义。端口不写"等价"的手写替身时，就写一条数据缺口并记在台账里；
每片收尾时**六道门**必须全绿（红门不许提交）：

| 门 | 命令 | 当前数字 |
|---|---|---|
| app 单测 | `cargo test -p firered-app --lib` | **1655 passed / 0 failed / 11 ignored** |
| data 单测 | `cargo test -p firered-data --lib` | **326 passed / 0 failed** |
| 内容回归 | `python3 scripts/content_regression.py` | **47/47**、0 fail |
| oracle（画面） | `python3 scripts/visual_oracle.py` | **79 场景**、严格模式、`needs_review=[]` |
| playthrough（并行） | `python3 scripts/playthrough_parallel.py --jobs 8 --budget 700 --plan scripts/playthrough-plan.json` | **48 段 = 34/34 里程碑**、`failed: []` |
| 电池 | `bash scripts/battery.sh --out <dir>` | 22 阶段（含上面几门 + boot/title/menu/场外招式/音频审计…） |

## 2. 进度总表

| 层面 | 现状 |
|---|---|
| **里程碑** | **m01_boot … m34_ruby 共 34 条**（`playthrough_frlg.py` 的 `MILESTONES`）：真新镇 → 八徽章 → 联盟（m29） → 后日谈 m30–m32（七之岛/回关都） → m33 全国图鉴升级 → m34 熔岩山路取 RUBY |
| **抓档** | `scripts/playthrough-checkpoints/` **107 档**（34 里程碑 + 73 子边界），并行门按 `playthrough-plan.json` 的 **48 段**切跑 |
| **地图/素材** | **427** 张地图（原作全量）；训练家表 **742** 条；`pokedex.json` 的 386 成长率、14 张碎岩表等都已逐点核过 |
| **画面** | oracle 79 场景严格 0 px（含 8 张逐帧窗口：开场、战斗切换、抛球、草、撞墙、NPC 名次、招式动画…） |
| **音频** | 91 个音轨条目；**已知短板**：38 首采样率 ≤8 kHz（最低 2 kHz），默认构建关闭音频 |
| **捕猎团（m33）** | 按 species 去重真抓：**dex 捕获 8 → 63**；Oak 的 60 种闸门因此放行（`m33_national_dex`） |
| **后日谈宝石线** | 前半 **m34_ruby 已进表**（四~七岛开港）；后半 m35_sapphire **卡在端口缺口上**（见 §4 P1） |

## 3. 最近十片的账（完整列表见 `docs/PROGRESS.md`）

| 提交 | 片 | 一句话 |
|---|---|---|
| `d7d83031` | M1090 | G3/G4 两处缺口修掉（口令旗标互认、GIDEON 宝石只发一颗）+ m35 的冰面下落链现场与施工图 |
| `d96fe406` | M1089 | 多连线 span 规则（WaterPath 西边缘）+ 冰瀑洞 `hidden_on_entry`；内容第 47 例走通整条宝石链 |
| `6e876219` | M1088 | m34_ruby：熔岩山路取 RUBY → CELIO → RAINBOW PASS + 四~七岛开港 |
| `8c3edd67` | M1087 | 华蓝洞窟的闸门=守卫的身体（M1081 §7.1.1 结案）；内容第 46 例 |
| `25b68fce` | M1086 | `battle_loop` 学会挑"打得动"的一格；改正 M1085 的错误结论 |
| `68d76164` | M1085 | 塔站真因排查 + 钱（Safari 票）与政策密度两修 |
| `f249c1b2` | M1084 | PP 进调试面；捕猎团"该回就回"（Center 政策） |
| `639bde39` | M1083 | 驱动能以 warp 格为终点（塔 2F 口袋解开）+ 东口/落点两处修正 |
| `f1896fcc` | M1082 | Dunsparce 隧道两态合一（`OnTransition` 交还原作） |
| `e905925b` | M1081 | m33 开线：第一套"真抓"腿 + 捕获 8 → 61 + Oak 升级进表 |

## 4. 剩余任务（按优先级，每条带入口与现场）

### P1 冰瀑洞的**薄冰下落链**（挡住 m35，端口侧）
`FourIsland_IcefallCave_1F` 的北半（冰面房、HM07 的球、通往 Back 的门）在端口里
**步行不可达**：`setstepcallback` / `SetIcefallCaveCrackedIceMetatiles` / `warphole`
三条脚本在 `assets/scripts/map_scripts.json` 里是 not runnable。后果：M1089 修好的
`hidden_on_entry` 举不起来（Back 进不去）→ Ruin Valley 的 braille 门被研究员堵死 →
m35 一步都走不了。
现场、侦察与**腿的施工图**：`docs/regression-m1090/notes.md`。做完它就能登记
`m35_sapphire`（五个子边界 + 抓档 + 并行门）。

### P2 braille 门那一幕（G5，端口手写替身）
原作是 `SixIsland_RuinValley_EventScript_DottedHoleDoor`（YESNO → braille 页）+
野外 CUT 钩子（`CutMoveRuinValleyCheck` / `CutMoveOpenDottedHoleDoor`，
`src/field_specials.c:2296-2318`）。端口把它并成手写的一按（`game.rs:82612` 一带）。
`braillemessage`/`waitbuttonpress` 端口都已支持（`game.rs:22887` / `:21193`），可行。

### P3 Mt. Ember Exterior 的"火箭队拦路"行
那一段脚本没接线（端口读到的 var 恒为 1），m34 的腿绕开了它。
现场：`docs/regression-m1088/notes.md` §3。

### P4 捕猎团的**替补续航**
m33 的队是"一只 L77 主力 + 五只 L5..24 替补"，长链（宝可梦塔、熔岩山路的洞）
主力一倒就崩 —— 塔那一站、洞窟那一站都因此没接线。可选修法：给替补练级
（VS SEEKER 机制已有）、或让巡猎只打野怪绕开训练家。
相关：`docs/regression-m1085/notes.md` §5（真因排查）、M1086（挑招）。

### P5 队列（较小 / 各自独立）
* **红莲 → 枯叶的长走或 FLY**：让一岛港菜单的 `VERMILION` 行由**腿**走满
  （现档无会飞的怪）——`docs/regression-m1080/notes.md` §7。
* **Celio/DottedHole 的尾巴**：随 P1/P2 一起收口（m35 之后机器接通、守卫撤走）。
* **五岛蛋先生那批缺口表条目**（`docs/regression-m1080/notes.md` §7）。
* **音频**：38 首 ≤8 kHz —— 评估压缩存储 + 流式解码，保留"前奏＋循环段"。
* **单打/双打共享结算**：审计点名过（回合末、入场伤害、异常、倒下判定各自维护）；
  若仍分叉，按"招式 × 特性 × 道具 × 场地"组合生成案例对齐。
* **CASTFORM/FORECAST**：引擎里可做，但 FRLG 里拿不到（图鉴外），优先级最低。

### 小账（文档级）
* `scripts/playthrough-checkpoints/manifest.json` 的 `command` 字段只记**最近一次**
  `--write-set` 的抓档命令（现在只剩 m34 那趟），早先几趟的 provenance 被覆盖了；
  下次抓档时把历史命令一并写回，或改成追加式记录。

## 5. 证据与约定

* 每片的证据在 `/private/tmp/mNNNN/`（门控日志、探针、抓档），**提交后清理**；
  只保留功能性缓存：`m863-rom`、`mgba-headless`、`move-anim-audit`。
* 每片的施工记录/现场/遗留：`docs/regression-mNNNN/notes.md`（M1064 以来每片一份）。
* 收尾自检：`pgrep -fl "playthrough|firered-app|content_regression|visual_oracle|battery"`
  必须为空（测试会留下帧转储 `/tmp/m845`、`/tmp/m846`，一起清）。
* 提交纪律：中文信息；`git status` 里不得混进 `.kimi-code/*`、`save.json`、`codex-*`；
  不跑 `cargo fmt`。
