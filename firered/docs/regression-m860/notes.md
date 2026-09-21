# M860 — 把"常规电池"做成一条命令（`scripts/battery.sh`）

日期：2026-09-21。范围：新增 `scripts/battery.sh`、删 `scripts/battery_m590.sh`、
`docs/TEST_REGRESSION.md`（新增 §0.5）。**不改 Rust**（本轮没有红的阶段需要修代码）。

## 0. 一句话

M859 全跑一次 `visual_oracle.py` 才发现 `field_party` / `field_party_menu` 已经红了
八个里程碑（M848 之后），另外三处红也是那一次才浮出来——因为平时的电池只跑子集。
本轮把**全部门控**收进一条命令：`scripts/battery.sh`，一个阶段一行 PASS/FAIL + 耗时、
最后一张汇总表、**任一阶段失败 exit 1**；跑一遍确认全绿（汇总表见 §2）。

## 1. 落地

`scripts/battery.sh`（与既有脚本同层），用法：

```bash
bash scripts/battery.sh                        # 全量，~25 分钟
bash scripts/battery.sh --quick                # 快环，~3 分钟
bash scripts/battery.sh --only oracle,content  # 只跑指定阶段
bash scripts/battery.sh --out /tmp/mine --rom-sav /tmp/m851b/rom.sav
```

- **阶段（20 个，串行）**：`app_tests`、`data_tests`、`web_check`、`content`、
  `oracle`、`playthrough`、`boot`、`title`、`menu`、`field_move`、`level_up`、
  `dex`、`coverage`、`coverage_calibrate`、`story_text`、`pokemon_data`、
  `trainers_data`、`field_moves_table`、`move_anim`、`blocking`。
- **串行**是硬要求：mGBA 那一侧共用一个 `tools/mgba/visual_script.txt`，两个模拟器
  阶段并行会互相覆盖脚本。
- **每个阶段一个自己的空子目录**（`<out>/<id>`）：`visual_oracle.py`、
  `content_regression.py`、`playthrough_frlg.py` 三个驱动器都拒绝非空输出目录
  （它们不覆盖旧证据）；完整输出落在 `<out>/<id>.log`。
- **退出码真取**：`run_stage` 直接跑命令、立刻 `$?`，没有管道。M859 的电池日志里
  那句 `oracle exit: 0` 就是 `python3 … | tail` 拿到的 `tail` 状态——一次已经死掉的
  oracle 被记成 0。
- **`--quick`** 只跳过三个最慢的：`oracle`（~7 分钟）、`playthrough`（~8.5 分钟）、
  `field_move`（~2 分钟）。改一行代码时用它，**提交前跑全量**。
- **`--rom-sav`** 只透传给 `main_menu_compare.py`（其余对照脚本有自己的 setup/缓存）。
- **`blocking` 永远是 `REPORT`**，不参与 exit code（它是张报表，不是门控）。
- `title_compare.py` / `main_menu_compare.py` 里"只报不门控"的档（settled /
  no_save 报表）本来就不影响它们自己的退出码，电池按各自的退出码处理即可。
- 脚本开头印预计时长（按各阶段估时求和），`--help` 印用法。

**删了 `scripts/battery_m590.sh`**（M590 时代那份）：它只覆盖 content / oracle /
playthrough / 三个 verify 与两个 extract `--check`，没接 `boot_compare`、
`title_compare`、`main_menu_compare`、`field_move_compare`、`level_up_compare`、
`dex_registration_compare`、`move_animation_differential` 和两个 cargo 套件，也没有
退出码汇总（`set -x` + 一路往下跑）。两份电池并存只会让"该跑哪份"变成一个新的坑，
所以留一份新的、删掉旧的——它的历史留在 git 与 `docs/regression-m590/` 里。

## 2. 真跑一遍（汇总表）

命令（后台、串行；用了 m851b 那份 ROM 存档给 menu 阶段）：

```bash
bash scripts/battery.sh --out /tmp/m860-battery --rom-sav /private/tmp/m851b/rom.sav \
  > /tmp/m860-battery.log 2>&1
echo "battery exit: $?" >> /tmp/m860-battery.log
```

**全绿：19 个门控全 PASS，`blocking` 是 REPORT，总时长 21 分 29 秒，电池退出码 0**
（完整日志 `docs/regression-m860/battery.log`，逐阶段日志在 `/tmp/m860-battery/<id>.log`）。

```
阶段              结果      耗时  说明
app_tests          PASS      48s  firered-app 单测（基线 1293 passed / 0 failed / 8 ignored）
data_tests         PASS       2s  firered-data 单测（基线 313 passed）
web_check          PASS       1s  firered-web 编译检查
content            PASS      38s  内容回归（37/37）
oracle             PASS     245s  视觉 oracle：全 43 场景，严格模式
playthrough        PASS     508s  主线里程碑通关（13/13）
boot               PASS      23s  开机画面逐帧对照
title              PASS      69s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      39s  主菜单对照（no_save 报表层不门控）
field_move         PASS     287s  野外招式对照
level_up           PASS      10s  升级画面对照
dex                PASS      11s  图鉴登记对照
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 21 分 29 秒
PASS: 全部阶段通过（证据在 /tmp/m860-battery/）
```

比估时长的是 `field_move`（287 s，估时 120 s——它要重驱一场战斗；估时已按实测调成 290 s）
与 `playthrough`（508 s）。

## 3. 电池

这一轮**没有需要修的阶段**（真跑一遍全绿，见 §2）。顺带核对了各阶段的基线数字：
`app_tests` 1293 / `data_tests` 313 / `content` 37-of-37 / `oracle` 43-of-43 /
`playthrough` 13-of-13 —— 与 M859 收工时一致。

## 4. 还欠的 / 不确定

* **时间预算**：`--out` 下的证据（尤其 oracle / playthrough）不小，电池不做清理；
  长期用建议定期清 `/tmp/battery*`（`playthrough` 的协议 trace 只在失败时保留，
  绿的那次会自动删）。
* `field_move` 阶段的耗时波动大（取决于它要不要重驱一场战斗）：第一次全量实测 287 s
  （估时 120 s 偏短，已按实测改成 290 s），`playthrough` 实测 508 s。
* 电池**不自动跑**——没有 CI 挂钩，全靠人手跑；"提交前跑全量"是写在
  `docs/TEST_REGRESSION.md` §0.5 里的规矩，不是强制。
* `verify_*` 那几个脚本依赖 `/Users/liuyanghe02/develop/pokefirered` 那份原版仓库
  （它们各自的 `DEFAULT_DECOMP_REPO`），换机器要么放同一路径、要么给参数。
