# M844 — 战斗经验条的动画（`Task_GiveExpWithExpBar` 的逐帧节奏）

## 缺口

M824 把经验的**账**搬进了战斗（`exp_awards` + `Growth::grant_exp`），但条还是静
态的：`docs/regression-m824/notes.md` 自己写着"经验条动画没做：现在只有消息与数字，
条还是静态的"。端口以前那条是每帧按 `(exp - 本级起点) / 本级的长度` 现算的浮点填
充，没有 ROM 的"先按住 13 帧、再一帧一格地爬"，也没有升级时"条先满、升级后清空、
再在新一级的区间里重爬"这一串拍子。

## ROM 的做法

发经验的是 `Cmd_getexp`（`src/battle_script_commands.c:3113-3230`），画条的是玩家控
制器里的一对任务：

1. case 2 印 `sText_PkmnGainedEXP`（`{mon} gained{N} EXP. Points!`，词尾带 `\p` 等按
   键），case 3 `BtlController_EmitExpUpdate(BUFFER_A, monId, gBattleMoveDamage)`。
2. `PlayerHandleExpUpdate`（`src/battle_controller_player.c:2513-2535`）：满 100 级直
   接交差；否则 `LoadBattleBarGfx(1)`、`CreateTask(Task_GiveExpToMon, 10)`，**这条任
   务从此占着这个 battler 的控制器**（脚本要等它）。
3. `Task_GiveExpToMon`（:1028-1071）：双打、或者领经验的不是场上那只 → **不动条**，
   经验直接落账（"Give exp without moving the expbar"）；否则转
   `Task_PrepareToGiveExpWithExpBar`。
4. `Task_PrepareToGiveExpWithExpBar`（:1073-1090）：`SetBattleBarStruct(battlerId,
   healthbox, expToNextLvl, exp - 本级起点, -gainedExp)`，`PlaySE(SE_EXP)`。
5. `Task_GiveExpWithExpBar`（:1092-1131）：`if (tExpTask_frames < 13) ++frames; else`
   ——**先按住 13 帧**，之后每帧一次 `MoveBattleBar(battlerId, healthbox, EXP_BAR, 0)`；
   `MoveBattleBar` 返回 −1 的那一帧条跑完（`m4aSongNumStop(SE_EXP)`）。
6. `MoveBattleBar`（`src/battle_interface.c:1857-1884`）给条算步长：
   `increment = GetReceivedValueInPixels(old, received, max, 8)`（这一趟要覆盖的像素
   数，0 时补 1），再 `increment = abs(receivedValue / increment)`——于是**每帧走的
   是"这一趟的 exp ÷ 这一趟的像素数"**，屏幕上就是约一像素一帧。
   `CalcNewBarValue`（:1960-2032）把 `currValue` 每帧加这么多，到 `newValue` 为止；
   本级区间比条还短（`maxValue < 64`）时走 Q_24_8 的分数分支，每帧加
   `Q_24_8(maxValue) / 64`（也是约一像素一帧）。
7. 条满且 `currExp + gainedExp >= 下一级门槛`：`SetMonData(EXP)` +
   `CalculateMonStats`（等级、HP 一起变）→ `BtlController_EmitTwoReturnValues(RET_VALUE_LEVELED_UP,
   余下)` → `Task_LaunchLvlUpAnim`（精灵闪白）→ `Task_UpdateLvlInHealthbox`
   （`UpdateHealthboxAttribute(HEALTHBOX_ALL)`：**等级文本与条一起重画，条在新一级的
   区间里归零**）→ 等文字打印机 → 脚本 case 4 推 `BattleScript_LevelUp`
   （`playfanfare MUS_LEVEL_UP` + "grew to level N!" + 升级框），case 5 带着余下的
   exp 回到 case 3 —— **一趟一级，条重新从 0 爬**。
8. 双打：`Task_GiveExpToMon` 的第一分支 + `UpdateHealthboxAttribute` 里那句
   `if (!isDoubles && …HEALTHBOX_EXP_BAR…)` 说明**双打根本画条也不用条**（双打的血
   条框里没有经验条这个元素）。

## ROM 自己的帧（本轮实测）

驱动器：`tools/mgba/exp_bar_probe.lua`（先找到落点）与
`tools/mgba/exp_bar_capture.lua`（逐帧截图，`M844_LO/HI/DIR` 三个环境变量），都从
`tools/mgba/visual.lua` 用的那份存档 `/tmp/vo-082/states/battle_oaks_lab_rival.ss1`
出发，走 `scripts/visual_oracle.py` 的 `battle_scene_lines` 那套输入（进战斗 39 个
A），之后每 74 帧一个 A 地打。**这是原作自己的第一场战斗**：CHARMANDER Lv5（exp 135，
本级区间 135→179 = 44）对 SQUIRTLE Lv5，玩家先手 SCRATCH 把它打死。

逐帧读屏幕上的条（x 158..221、y 107-108 两行的填充色 (66,206,255)，与
`assets/battle_interface/elements.bin` 里 `exp_bar` 的填充色一致）：

| 帧 | 条（像素） |
|---|---|
| 27380–27400 | 0（**gain 之前的条**：倒下那几句还在放） |
| **27401** | 0 —— 经验那一拍（此时框里是 "CHARMANDER gained 70 EXP. Points!"） |
| 27402–27414 | 0（**按住 13 帧**） |
| **27415–27478** | **1,2,3,…,64：一帧一像素，64 帧** |
| **27479** | 队伍里那只的等级字节 5→6（就是这一趟的 −1 帧） |
| 27479–27501 | 64（**23 帧**的升级闪白动画，条保持满） |
| **27502** | 0（升级后重画：条落到新一级的区间） |
| **27789–27817** | 1,2,…,29 一帧一像素（余下 26 exp：26 × 64 / 57 = 29） |

奖金数字也在帧里：框里写的是 "CHARMANDER gained **70** EXP. Points!"。70 = SQUIRTLE
的 FRLG `expYield` 66 × 5 / 7 = 47，再 ×1.5（训练家战）——和 `exp_awards` 一步步截断
的算法对得上；44 那一趟把条填满、升到 6 级（179），余 26 在 6 级区间 179→236（57）
里爬。

对照的读条脚本（把上表按帧数出来）：`/tmp/m844` 里 201 + 399 张 `rom_*.png`，
python 三行数像素。**没跑第二份 mGBA 并行**，两次抓取串行（先 probe 定位、再
capture 取窗）。

## 落地（端口）

- **`firered_app::battle::ExpBar` / `ExpPass`**（新）：`battleBars[]` 的一趟
  （`old`/`gained`/`max` + 条上要印的等级）与它自己的时钟。`EXP_BAR_PIXELS = 64`、
  `EXP_BAR_HOLD = 13` 两个常量直接对 ROM 的 `B_EXPBAR_NUM_TILES`、`tExpTask_frames < 13`。
  - `ExpBar::start`：`MoveBattleBar` 的步长规则（`GetReceivedValueInPixels` → `abs(received
    / increment)`）、`CalcNewBarValue` 的 `currValue == -32768` 播种（区间 < 64 时
    进 Q_24_8，`q_seed`）、以及"第一调用就 −1"的判定（一趟没有可走的量时，就是升级
    后那次重画本身）。
  - `ExpBar::tick`：按住 13 帧 → 每帧一次 `CalcNewBarValue`（两个分支照抄，含
    Q_24_8 的 `incrementInQ` 与 `(curr & 0xFF) == 0` 收尾条件）→ 返回 −1 置 `done`。
  - `ExpBar::filled_pixels`：`CalcBarFilledPixels` 的整数运算（含"不足一像素也点第一
    格"的 `filledPixels[0] = 1`）与 `MoveBattleBarGraphically` 的满级清零。
  - `ExpBar::bank`：经验落账那一刻就把这趟"存"到条上——端口在倒下时就结算（M824），
    而 ROM 的框在"倒下那几句"期间还是 gain 之前的样子，所以条得先替它站着（见上表
    27380–27400 的 0 px）。
- **`Step::ExpBar { text, pass, level_up }`**（新步）：一趟一条拍子——首趟带 ROM 那句
  经验词、升级那一拍带 "grew to level N!"（`level_up` 同时决定放
  `MUS_LEVEL_UP` fanfare）；`pass: None` 表示没有条可动（后备那只吃 EXP SHARE）。
- **`grant_faint_exp`**：把整份奖金按"一级一趟"切成拍子（`Task_GiveExpToMon` 的循环），
  于是奖金的**消息、条、升级词、余下的 exp 的顺序**与 ROM 一致；每趟的 `old/gained/max`
  取自落账**前**的记录（那正是每趟 `SetBattleBarStruct` 读的东西）。
- **`apply_step_text`**：ExpBar 那一拍落消息、起条、排队 `SE_EXP`；**其它步一律把条交
  还给实时记录**（ROM 换人、出场、任何元素更新都会重画整个血条框），只有"已存但拍子
  还没到"的条留着。
- **`update`**：`tick_exp_bar()` 每帧走一次；`Resolving` 那一支在条爬完之前**不接受
  按键跳步**（`PlayerHandleExpUpdate` 把 battler 交给经验任务，脚本必须等它）。
- **`draw`**：条有 bar 时画 bar 自己的像素、没有时按记录的整数填充（顺带修掉原来那条
  `round()` 的浮点填充——它和 ROM 的整除能差 1 px）；等级文本也跟着 bar 的等级走
  （ROM 是升级那次重画一起换的）。

## 测试

- `battle::tests::exp_bar_holds_thirteen_frames_then_crawls_a_pixel_a_frame`（新）：
  手算一遍 CHARMANDER Lv12 收 39 exp（288 exp 一级）：`increment = 39 / 8 = 4`，13 帧
  按兵不动，然后 `1,1,2,3,4,5,6,7,8,8`，第 24 次 tick 收在 −1 上。
- `battle::tests::exp_bar_at_rest_is_done_at_once`（新）：没有可走的量时第一调用就是
  −1（升级后重画的那种条），含 `max < 64` 的分数分支。
- `battle::tests::exp_gain_walks_the_bar_through_a_level_up`（新）：跨级那一份奖金的三
  拍（跨级前 287/288 + 1、升级重画 0/57、余下 38 在 351 里爬到 6 px），并逐帧读屏上
  的条与等级文本。
- `battle::tests::exp_bar_matches_the_roms_own_frames`（新，**对 ROM 实测帧**）：原作的
  第一场战斗——CHARMANDER Lv5(exp 135) 收 70 exp、升 6 级、余 26；拍子
  `(5,0,44,44) → (6,0,0,57,升级) → (6,0,26,57)`；屏上（以经验那一拍为 0）：拍子之前
  0 px（存着的条）、13 帧按住、`1..64` 一帧一像素、升级拍归零、第二趟 `1..29`——条自己
  的序列与上表的 ROM 帧逐条相同；升级拍落在 **+78 帧**，正是 ROM 的 27401 → 27479
  （再往后 ROM 要等按键翻升级框，端口是步子的 60 帧，那一段不按绝对帧比）。
- `battle::tests::exp_bar_is_not_skippable`（新）：一边狂按 A 一边等条爬完，脚本不许
  提前走。
- `battle::tests::exp_share_award_moves_no_bar`（新）：后备那只的 EXP SHARE 只有词没有
  条（`Task_GiveExpToMon` 的第一分支）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1259 passed / 0 failed / 5 ignored**（+6） |
| `cargo test -p firered-data --lib` | **310 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m844` | 54 帧全 0，`verdict: pass` |
| `python3 scripts/content_regression.py` | 35/35 |
| `python3 scripts/playthrough_frlg.py` | **13/13**（507.5 s，467 场战斗 / 6 次全灭重来） |

（playthrough 比 M824 的 444.9 s 慢 63 s：每份经验现在要多走"13 帧 + 一像素一帧"那
串拍子，条爬完之前按键也不跳步。）

## 取舍与已知差异

- **升级动画与升级框没做**：ROM 在条满之后有 23 帧的 `B_ANIM_LVL_UP` 闪白（上面表里
  27479–27501），再重画血条；端口只有消息 + fanfare，重画那一拍挂在步子的钟上。
  ROM 的升级框（`drawlvlupbox` 的横幅 + 两页属性框）同样还没画。**拍子的顺序**是对
  的（条满 → 升级词 → 条归零 → 余下的 exp）。
- **账还是提前落的**：M824 让经验在"倒下那一刻"进记录，所以数值上条的一串拍子是在追
  认账。屏幕上的条已经用 `ExpBar::bank` 修正到 ROM 的样子（gain 之前 = 0 px），但战
  斗外的界面（比如队伍页）看到的仍是最终值。
- **`SE_EXP` 没有停**：ROM 在条落地的帧 `m4aSongNumStop(SE_EXP)`，端口的音效队列只
  记不播，没有"停"这个动作可加。
- **步子自己的钟**：ROM 每句词等按键（`\p` + `waitmessage`），端口是 60 帧或按键。
  条本身的节奏（13 帧 + 一像素一帧 + 收尾帧）是逐帧照 ROM 的。
- **双打维持原样**：ROM 在双打里既不画条也不动条（见上），端口 `double_battle.rs` 的
  血条框本来就没有经验条元素。多级连升时的**消息**也仍是单打一条一级、双打一条（只写
  最终等级）——双打的结算还是战后一次性的（M824 的既有取舍），本轮没动它。
