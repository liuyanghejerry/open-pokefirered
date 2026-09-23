# M906（尝试后回退）— 按住 A/B 加速打字（`canABSpeedUpPrint`）

日期：2026-09-24。**这一片没有落地**：实现与门控都做出来了（下面全部有读数），
但把整条 playthrough 带红，按项目纪律**整片回退成绿**，把成果与发现存档在这里，
供下一片直接用。代码 diff、证据与探针都在 `/tmp/m906-attempt/`
（`m906-tracked.diff` = 回退前 9 个改动文件的完整 diff；`regression-m906/` =
当时的探针与读数；`content_regression.py.m906` = 驱动那一处改动）。

## 0. 为什么值得做

原作 `src/text.c:638-651`：**一按（`JOY_NEW`）只「上膛」并当场多打一个字，上膛之后
按住才是每帧一个字**；`gTextFlags.canABSpeedUpPrint` 按路径取值 —— 场地消息框
（`field_message_box.c:104` 的 `AddTextPrinterDiffStyle(TRUE)`）、对战 `B_WIN_MSG`
（`battle_message.c:2778-2789`）、Oak 演讲（`oak_speech.c:762`）、命名屏、菜单那类
都是 **TRUE**。端口原来的语义是「按一下把本段剩下的字一次打完」，与真机不是一回事
（M898 §6.2 / M900 §6.4 各挂过一次）。**这条机制是所有文本路径共用的底座**，
也是 M898 §6.1「对战消息逐字」那片的前置（有它才能让驱动器按住 A 把 467 场战斗
打完而不爆炸）。

## 1. 做出来了什么（全部实测）

* **门控 `field_hold_a`（67 → 68，逐帧严格）**：自家 1F 那台电视的文本，驱动改成
  **按住 A**。真机逐帧读数（`/tmp/m906-attempt/pre_fix_table.txt`，改前自差/跨侧
  两张表）：按键帧 42 画面不动、按住期间 43…51 **每帧一个字**、52 松手、55 恢复
  四帧一个字的节拍、59 窗末。**改前跨侧 18/18 帧红（1050…839 px）**；改后
  `/tmp/m906/oracle10e/report.json` 里 `field_hold_a` **18/18 帧 0 px**
  （同场 oracle 十场全 0、`strict_ok`、无 `needs_review`）。
* **端口侧**：`Dialogue`、`IntroScene`、对战消息打印机三处各加「上膛」(`sped_up`)
  + 每台打印机复位 + 各路径的 `canABSpeedUpPrint` 取值；对战那台还补了
  `pad_prev`（端口这一帧画的是真机上一帧那次 copy 的落点，所以打印机的 A/B 也
  晚一帧看）。
* **调试协议**：新增 `hold_button`（跨帧按住；第一帧是上升沿、之后是 held-only、
  下一条命令的第一帧呈现松手）——`drive` 那种「每帧一个全新 `InputState`」的表
  达式做不到按住。
* **单测**：1392 passed / 0 failed / 10 ignored（基线 1386，新增 6 条）。
* **驱动**：`hold_advance()`（点一下 + 按住 34 帧）+ 各处「读盒子」的调用点改用它
  （a tap 现在只上膛，读不完一段）。

## 2. 为什么回退：playthrough 一条条撞在**别的**账上

改完第一件事跑 playthrough，逐条修、逐条撞（每次重跑 30 s–18 min）：

| # | 失败点 | 诊断 | 处理 |
|---|---|---|---|
| 1 | `m02_starter` 「scene never gave the field back」 | `page_scene` 还在用 `tap("a")`（新语义下一次只上膛）；且 `hold` 之后**必须有一个 `step`** 才呈现松手帧，否则下一次按住没有新的 `JOY_NEW`，停等永远解不开 | 驱动改 `hold_advance()` + `step(1)` |
| 2 | `m06_forest` `nav_to(42,22)` 失败 @ (42,21) | 皮卡丘…不，**向导的触发排**：`(42,21)/(42,22)/(42,23)` 都是 `coord_event`，踩上去就 `lockall`，而他的脚本会**自己把玩家挪走**——`nav_to` 因此永远差一格 | 从西侧 `nav_to(41,22, extra_blocked={另外三个触发格})` + 原生一步进中排 |
| 3 | `m12_bill_ticket` `no path (7,4)->(51,5)` | 白屏的 warp 抢在读地图与走路之间（M901 那一族竞态的新形状） | m12 的重试梯子加一条：`no path` + 人在精灵中心里 → 交给同一梯子重试（成功，run 继续到 m13） |
| 4 | **`m13_captain_hm01` 卡在 `mode: menu`** | 见 §3 —— **不是这一片的账，是端口既有的菜单账** | 没解，于是整片回退 |

第 1–3 条都是驱动器自己的健壮性（性质与 M901/M902 那两次一样：**没有放松任何门控**）。

## 3. 真正的拦路虎：满四招的「替换招式」提示退不出去（**新账，建议单独一片**）

m13（S.S. 安妮号）里，对手战后的升级让 CHARMELEON 学 SMOKESCREEN，而它已有四招，
端口打开**summary 的 `PSS_MODE_SELECT_MOVE`**（状态 dump 原文）：

```json
"mode": "menu", "menu": {"age": 0, "state": "summary", ...},
"notice": "CHARMELEON wants to learn SMOKESCREEN!\nBut CHARMELEON already knows\nfour moves.",
"locked": true, "locked_all": true, "script": "SSAnne_2F_Corridor_EventScript_RivalTriggerLeft"
```
驱动每 6 帧按一次 B（`SE_SELECT` 声每 6 帧都在响，说明按键**进得去**），40 次之后
状态仍是 `menu`/`summary`、`age` 每次读都是 0（像是在**反复重建**）。

端口那两条路看起来是通的（`battle.rs:21459-21536` 的 B → `request = SkipLearn`；
`game.rs:69927` 的 `SkipLearn` → `advance_pending_learns` → 队列空则 `menu = None`），
所以最可疑的是**「关了又被重开」**：`announce_learn_ask` 会把 `swallow_input = 1`
（那一下按键被吞掉），如果队列/exp 那侧每一轮都把同一个待学招式重新排上，
就会变成「按一下 → 被吞 → 重开」的死循环。

**建议下一片（M907）先做这笔**：写一个最小的单测/探针把「满四招的升级学招 + B 退
出」这条路复现出来（不依赖 mGBA），修好它——这是一条**玩家可见**的账（在对战之后
无法谢绝学招）。它修好之后 M906 那片可以直接重放（`/tmp/m906-attempt/` 里的 diff）。

> 试过的**错误**绕法（记下来免得再试）：让驱动在 3 次 B 之后改用 A（答应替换第一个
> 招式）。结果是队伍越打越弱 —— 那一跑变成 **698 战 / 33 白屏**，m10 就断了。
> 「用 A 答过去」不是解法。

## 4. 回退后的状态

* 改动文件全部 `git checkout --` 回退（`game.rs` md5 回到 **`907e23cda0560cf4d9c31ee81f579dc1`**
  = M905 交付时的那一份），`docs/TEST_REGRESSION.md` / `scripts/battery.sh` /
  `scripts/visual_oracle.py` 里的场景数也回到 68。
* 回退后复验：`cargo test -p firered-app --lib` → **1386 passed / 0 failed / 10 ignored**；
  `playthrough_frlg.py` → **13/13、467 战 / 6 白屏**（与 M905 一字不差）。

## 5. 还欠 / 下一步

1. **M907（首选）**：满四招学招提示的「退不出去」——玩家可见，且是 M906 的前置。
2. 前置修好之后，`/tmp/m906-attempt/m906-tracked.diff` 直接重放即可（那一版
   门控/单测/oracle 都是绿的，只有 playthrough 卡在第 4 条）。
3. 另外两条这一片顺手量到的、值得记账的：
   * **驱动读盒子要用「按住」**（M906 的语义下），凡是还在 `tap("a")` 读盒子的地方都要跟改
     （这一片改了 `frlg.py` / `playthrough_frlg.py` / `content_regression.py` 三处）；
   * **`hold` 之后必须 `step(1)`** 呈现松手帧，否则下一次按住没有上升沿。
