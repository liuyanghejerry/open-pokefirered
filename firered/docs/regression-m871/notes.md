# M871 — 常规电池的 `/tmp` 依赖：缺失就自供（或给出可执行的报错）

日期：2026-09-22。范围：`scripts/frlg.py`（新增 `ensure_mgba()`）、
`scripts/visual_oracle.py`（`build_rom_states()` / `ensure_rom_state()`）、
`scripts/level_up_compare.py`、`scripts/dex_registration_compare.py`、
`scripts/field_move_compare.py`、`scripts/evolution_compare.py`（`--capture` 与
可执行报错）、`scripts/boot_compare.py` / `title_compare.py` /
`main_menu_compare.py`（改用 `ensure_mgba`）、`tools/mgba/evolution_probe.lua`
（截图窗口 `M863_SHOT_FROM/TO`）、`docs/TEST_REGRESSION.md` §0.5、
`docs/regression-m871/`（证据）。

起点是 M870 实测到的那次红：第一次全量电池在 `level_up` 阶段
`FileNotFoundError`（`/tmp/vo-082/states/battle_oaks_lab_rival.ss1` 不在，ROM 抓帧
一张没出）。那台机器的电池之所以绿，是因为历史产物恰好还在 `/tmp` 里 —— M859
"闸门烂了没人发现" 的另一种形态。

## 1. 盘点：电池阶段真正读的 `/tmp` 输入

只列**被阶段读到的输入**；纯输出目录（各阶段的证据目录、`--out` 下的东西）
不算。

| 输入 | 谁读 | 性质 / M871 之后 |
|---|---|---|
| `/tmp/mgba-headless` | `oracle`、`boot`、`title`、`menu`、`field_move`、`level_up`、`dex`（`evolution` 自抓时也用它）| headless 驱动二进制。**自供**：`frlg.ensure_mgba()` 照 `tools/mgba/headless.c` 头注释那条 clang 命令现编；源文件比二进制新也重编；编不出来抛 `RuntimeError`，带上完整命令、`brew install mgba` 提示与编译器尾部输出 |
| `/tmp/vo-082/states/battle_oaks_lab_rival.ss1`（`level_up_compare.py --state` 默认）| `level_up` | 研究所对手战那一格的 savestate。**自供**：`visual_oracle.ensure_rom_state("battle_oaks_lab_rival.ss1", …)` —— 该路径在就用它，否则查缓存 `/tmp/vo-states/states/`，都没有就跑一次 oracle 的 setup 驱动（消息里标 ~90 秒，本轮实测整段 ~30 秒，一次凑齐整套），并把这一份拷进 `--output/states/` 当证据 |
| `/private/tmp/vo-m698b/states/mail_text.ss1`（`dex_registration_compare.py` / `field_move_compare.py` 的 `--state` 默认）| `dex`、`field_move` | 同上，`ensure_rom_state("mail_text.ss1", …)`（同一套驱动里就有） |
| `/tmp/m863-rom`（`f*.png`；电池里可用 `$EVO_ROM` 覆盖）| `evolution` | M863/M864 探针的逐帧 PNG。**自供**：缺帧时 `--capture` 让脚本自己跑一次探针（电池带这个开关，实测 26 秒）；不带 `--capture` 的默认行为是 exit 1 + 可照抄的完整命令（见 §2.3）|
| `/private/tmp/m851b/rom.sav`（`main_menu_compare.py --rom-sav`）| `menu` | **可选覆盖**：不给时脚本自己驱一份 `--output/rom_fixture.sav` 缓存（M871 之前就是这样，不用改） |
| `/tmp/m845`、`/tmp/m846`、`/tmp/m848`、`/tmp/m864` | `level_up`、`dex`、`field_move`、`evolution` | 端口侧 dump —— 各阶段自己跑 ignored 测试（`level_up_frame_dump` 等）产出，不是只读输入，缺了就现跑。`level_up_frame_dump` 原先假定 `/tmp/m845` 已经存在（`/tmp` 空的机器上 `NotFound` panic），M871 起测试自己 `create_dir_all` 并认 `M845_DIR` |
| `/tmp/move_anim_audit.json`（`move_animation_differential.py --audit` 默认）| `move_anim` | 端口审计产物；脚本**本来就会**在缺文件时用 `cargo run -- --move-anim-audit` 现生成（M367 起如此），本轮没动 |
| `firered/assets/1636 … .gba`、`crates/firered-app/save.json`、`scripts/.debug-binary-sha` | 全部 | 仓库内文件（不是 `/tmp`），不进这张表 |

## 2. 各自怎么自供的

### 2.1 mGBA 驱动：`frlg.ensure_mgba()`

`scripts/frlg.py` 里新增一个函数（`scripts/` 下所有跑真机的脚本都从 `frlg`
拿它）：

* 默认 `/tmp/mgba-headless`（各脚本的 CLI 覆盖照旧：`visual_oracle --mgba`，
  `level_up` / `dex` / `field_move` / `evolution` 新加的 `--mgba` 也是
  "指一份现成的二进制"）；
* 不存在（或 `tools/mgba/headless.c` 比它新）就编译：

      clang tools/mgba/headless.c -o /tmp/mgba-headless \
        -I/opt/homebrew/include -L/opt/homebrew/lib -lmgba

* 编译失败：`RuntimeError`，正文里有完整命令、`brew install mgba` + Xcode
  命令行工具的提示、编译器最后 8 行；**没有 clang** 时另有一条只讲装工具的
  消息。**一律不静默跳过**；
* 重编失败但旧二进制还在：打印警告继续用旧的（旧的总比没有强，但要说出来）。

各脚本里的 `MGBA` 常量保留为默认值，`main()` 开头过一遍
`ensure_mgba()`（`global MGBA`），所以 `--help` 不会触发编译。

### 2.2 savestate：`visual_oracle.ensure_rom_state()`

复用 `visual_oracle.py` 里**已有的**那套 setup 驱动（`rom_setup_states`，就是
oracle 场景自己用来造 savestate 的 146 段 A 连打 + 走位那一段），没有复制第二份：

* `build_rom_states(work, mgba)`：拷一份 ROM 到 `work/rom.gba`（工作目录里那份，
  绝不碰 `assets/` 旁边的真 `.sav`），跑驱动，返回日志；
* `ROM_STATES_CACHE = /tmp/vo-states/states`：驱动的产物落在这里（`bedroom.ss1`、
  `battle_oaks_lab_rival.ss1`、`mail_text.ss1` … 一整套），一次 ~90 秒；
* `ensure_rom_state(name, state, mgba, out_dir)` 三级：**给的路径 → 共享缓存 →
  现造**；现造完还会把那一份拷进 `out_dir/states/`（阶段证据目录）留痕；
* 造不出来 → `RuntimeError`（带 setup 日志尾巴），**不会**退回旧帧或跳过
  ROM 侧比对。

`visual_oracle.py` 自己那条 setup 分支也改成调 `build_rom_states`（同一份实现，
少了三行重复代码）。

### 2.3 进化探针的 ROM 帧：`--capture` + 可执行报错

`evolution_compare.py` 新增：

* `--capture`：跑一次 M863 探针（`tools/mgba/evolution_probe.lua`）把 PNG 抓进
  `--rom`。驱动参数就是 M863/M864 那一次用的（`M863_FRAMES=24010
  M863_SHOT_EVERY=1 M863_POST_A=8`，savestate 走 `ensure_rom_state`）；
* 探针新加了 `M863_SHOT_FROM` / `M863_SHOT_TO`（**只收窄截图窗口**，窗口外的
  帧照样跑 —— 驱动的时间轴不能动，只是不落盘）：自抓从 `ROM_FADE_IN-2 = 22139`
  开始写盘，于是几千张 PNG 变成 ~1900 张；
* 缺帧且没给 `--capture`：exit 1，正文里是**完整可照抄的命令**（含
  `M863_STATE=… M863_DIR=… M863_SHOT_FROM=…` 与 `cwd = tools/mgba`），以及
  "或者直接 `--capture`"。

**电池里接了 `--capture`**（`scripts/battery.sh` 的 `evolution` 阶段）。原先的
估算是"自抓十几分钟、塞进电池不划算"，但 M863 探针那次 15 分钟几乎全花在
**截图**上（菜单连打那两万帧也每帧一张 PNG）：加了 `M863_SHOT_FROM/TO` 之后，
探针只写 22139..24010 这一窗，实测 **27 秒**（`time python3 scripts/
evolution_compare.py --capture …`）—— 于是自抓进电池是划算的，缺帧的机器第一次
跑多花半分钟，之后走 `/tmp/m863-rom` 缓存。默认（不带 `--capture`）仍然是
"缺帧 exit 1 + 可照抄命令"，给人一条不会偷偷跑十几分钟的默认行为。

## 3. 验收：把 `/tmp` 产物移走再跑那四个阶段

```
mv /tmp/mgba-headless /tmp/vo-082 /private/tmp/vo-m698b /tmp/vo-states \
   /tmp/m863-rom /tmp/m845 /tmp/m846 /tmp/m848 /tmp/m864  /tmp/m871-moved/
bash scripts/battery.sh --only level_up,evolution,dex,field_move --out /tmp/m871-fresh3
```

（第一次跑还多移了一个 `/tmp/m845` 的坑：`level_up_frame_dump` 那个 ignored 测试
写死了 `/tmp/m845/…` 却**不建目录**，`/tmp` 里没这一格就 `NotFound` panic —— 顺手
修了（测试自己 `create_dir_all`，并认 `M845_DIR`；`level_up_compare` 也先建目录再
调它）。这一条是本轮最有价值的意外收获：**阶段红的原因不止"输入在 /tmp"，还有
"输出目录在 /tmp"。**）

移完之后（`ls` 确认 `/tmp/mgba-headless`、`/tmp/vo-states`、`/tmp/m863-rom`、
`/tmp/vo-082`、`/private/tmp/vo-m698b`、`/tmp/m845|m846|m848|m864` 都不在）：

```
== M860 常规电池 ==
输出目录: /tmp/m871-fresh3
阶段: 4 个，预计 6 分 50 秒

level_up           PASS      40s  升级画面对照
evolution          PASS      26s  进化过场逐帧对照（M864 全场景）
dex                PASS      13s  图鉴登记对照
field_move         PASS     298s  野外招式对照

总时长 6 分 17 秒
PASS: 全部阶段通过（证据在 /tmp/m871-fresh3/）
```

**四个阶段全绿** —— 这是"要么全绿"的那条路。各自的日志（
`docs/regression-m871/acceptance_*.log`）能看到它们真的是现造的：

* `level_up`：`[ensure_mgba] /tmp/mgba-headless 不存在，编译：clang …` →
  `[setup] driving the ROM new-game intro + the Oak-lab chain (one-time, ~90s)...`
  → 40 秒后 `verdict: pass`，并且把 `states/battle_oaks_lab_rival.ss1` 拷进了
  `/tmp/m871-fresh3/level_up/states/` 当证据；
* `evolution`：`[capture] 抓 ROM 逐帧 PNG 进 /tmp/m863-rom（M863 探针，几分钟）…`
  → `[capture] 1872 帧（22139..24010）` → `verdict: pass`（那 26 秒里就含探针本身；
  `acceptance_evolution.log` 是整份报告。日志里"几分钟"是当时的估计，实测半分钟，
  代码里的措辞已改成"约半分钟"）；
* `dex` / `field_move`：直接吃 `level_up` 刚建出来的 `mail_text.ss1`
  （各自 `states/` 里也有副本），13 秒 / 298 秒，都 pass。

三次验收跑的账（前两次在这次修 `M845_DIR` 之前，留作过程证据）：

| 次 | level_up | evolution | dex | field_move | 说明 |
|---|---|---|---|---|---|
| #1 | FAIL（`level_up_frame_dump` NotFound）| FAIL（缺帧，可执行报错）| PASS | PASS | 暴露了 dump 测试不建目录 |
| #2 | PASS | FAIL（缺帧，可执行报错）| PASS | PASS | `--capture` 还没接进电池 |
| #3 | PASS | PASS（自抓 26 s）| PASS | PASS | 电池接了 `--capture` |

验完把 `/tmp` 的产物 `mv` 回了原位（`/tmp/vo-082`、`/private/tmp/vo-m698b`、
`/tmp/m863-rom` 的原 5242 帧、`/tmp/m845|m846|m848|m864`）；本轮自抓的那份
（22139..24010，1872 帧）留在 `/tmp/m871-selfcapture-rom` 当证据，`/tmp/vo-states`
（新的 savestate 缓存）留在原地给后续跑用。

## 4. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1318 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed** |
| `bash scripts/battery.sh --only level_up,evolution,dex,field_move`（`/tmp` 清空后）| **全绿**，6 分 17 秒 |
| `bash scripts/battery.sh`（全量，`EVO_ROM=/tmp/m863-rom`）| **全绿**，26 分 48 秒（`docs/regression-m871/battery.log`）|
| `python3 scripts/evolution_compare.py --capture --rom <新目录>` | **pass**，`time` 实测 **26.8 秒**（含探针 + 比对）|
| `ensure_mgba('/tmp/…')`（缺失路径）| 现编成功（编出来的二进制和原来那份**逐字节相同**）|

全量电池汇总（21 个阶段，含 47 场景 oracle、13/13 通关）：

```
阶段              结果      耗时  说明
app_tests          PASS      50s  firered-app 单测（0 failed 是硬要求）
data_tests         PASS       2s  firered-data 单测（0 failed 是硬要求）
web_check          PASS       3s  firered-web 编译检查
content            PASS      60s  内容回归（37/37）
oracle             PASS     269s  视觉 oracle：全 47 场景，严格模式
playthrough        PASS     743s  主线里程碑通关（13/13）
boot               PASS      25s  开机画面逐帧对照
title              PASS      70s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      39s  主菜单对照（no_save 报表层不门控）
field_move         PASS     294s  野外招式对照
level_up           PASS      10s  升级画面对照
dex                PASS      13s  图鉴登记对照
evolution          PASS      21s  进化过场逐帧对照（M864 全场景）
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       1s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 26 分 48 秒
PASS: 全部阶段通过（证据在 /tmp/m871-battery/）
```

（`level_up` 10 秒 / `evolution` 21 秒是**走缓存**的时长；`/tmp` 清空那次分别是
40 秒 / 26 秒 —— 差额就是自供的成本。）

## 5. 还欠的 / 不确定

* **`/tmp/vo-states` 没有版本戳**：那套 savestate 是"跑一次、用很久"的缓存，驱动
  本身（`rom_setup_states` 的 146 段按键 + 走位）改一次，缓存就该作废 —— 现在靠人
  记得 `rm -rf /tmp/vo-states`。要自动化就得给缓存记一个驱动/资产指纹（像
  `scripts/.debug-binary-sha` 那样），下轮再说。同理，`evolution` 自抓的帧号是
  **绝对帧**，也只对这套驱动成立（探针的比较常数 ROM_FADE_IN=22141 等写在
  `evolution_compare.py` 里）。
* **`--mgba` 只加在需要的脚本上**：`visual_oracle`（原本就有）、`level_up`、
  `dex_registration`、`field_move`、`evolution` 有；`boot` / `title` / `menu` 仍
  只有默认路径（它们没有别的 mGBA 变体诉求）。三者的 `MGBA` 常量现在都指向
  `frlg.MGBA_HEADLESS`。
* **自供失败的前景**：setup 驱动是确定性的、带 `require` 的（少一个 savestate 就
  抛），所以"造不出来"会红着报错；但它比的是"这批常数"，真出偏差时表现是阶段红
  （level_up 的 box 页、evolution 的门控段都不是 0 px），不是静默通过 ✓。
* **`ensure_mgba` 的重编触发条件**是 mtime（`headless.c` 比二进制新就重编）；
  `tools/mgba/*.lua` 的改动不触发重编（那些是脚本，本来就不编进二进制）。
* 本轮**没动** `playthrough` / `content` / `oracle` 的输入面：它们是自足的
  （oracle 自己驱 savestate、content/playthrough 只吃仓库内文件），盘点表里也没有
  它们的 `/tmp` 输入。
* 第一次验收的 `level_up` 红与第二次的 `evolution` 红都留了日志
  （`docs/regression-m871/`），是过程证据，不是遗留问题。
