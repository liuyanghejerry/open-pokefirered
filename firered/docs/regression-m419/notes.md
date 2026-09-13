# M419 — 开场帧归零：对手名从存档取、采样帧对齐、消息框 ▼ 光标

M418 之后 `battle_intro` 只剩 137px，全在消息框第二行。本轮查清并全部修掉，
**628px → 0px**（八场景里七个 0px，只剩 `battle_moves` 的 4px）。

## 一、对手名：原作从存档取，我们从训练家表取

ROM 帧的行首是 `RIVAL AAAAAAA would like to battle!`，我们是
`RIVAL EARLY TERRY would like to battle!`。两处独立偏差：

1. **类名字符串**：`B_TRAINER1_CLASS` 取 `gTrainerClassNames[trainerClass]`
   （battle_message.c:2048），两代对手类都是 `"RIVAL"`（trainer_class_names.h:83/91）；
   我们却把常量名去掉前缀当显示名 ⇒ `RIVAL_EARLY`。顺带发现 `LEADER` 类被特判掉了
   类名（原作会打 `LEADER MISTY`），一并按 decomp 修正。
2. **名字**：对手类（RIVAL_EARLY / RIVAL_LATE / CHAMPION）走
   `GetExpandedPlaceholder(PLACEHOLDER_ID_RIVAL)`（battle_message.c:2074）= 存档里的
   对手名；我们一律用训练家表的 `.trainerName`（`TERRY`）⇒ 存档里那个名字打不出来。
   注意训练家表的 `.trainerName` 仍要喂 `CreateNPCTrainerParty` 的个性值哈希
   （trainers.rs 的既有测试没动）。

**实现**：转换器从 `src/data/text/trainer_class_names.h` 抽出 `class_display`
（742 行全量，`{PKMN}` = charmap 的 PK+MN 连字，用例处展开）；`class_uses_rival_name()`
给出三类判定；`game.rs` 的 `trainer_display()` 统一单打/双打两条路径。
`verify_trainers_data.py` 独立重解析同一张表并逐行比对（0 diffs）。

oracle 侧：新增调试命令 `set_name {who, value}`，战斗场景把对手名钉成存档里的
`AAAAAAA`（与"喂 IV 钉住个性值"同一理由：让两侧可观测状态一致）。

## 二、采样帧：ROM 的开场帧是 tray age 218，不是 120

M416 把"我方帧 240"（= 我们的 tray age 120）当作 ROM 的同一时刻。本轮用单次 ROM
运行 + 1 帧分辨率抓帧量了驱动自己的时间线（`/tmp/intro2`，脚本见 notes 末尾）：

| 绝对帧 | 事件 |
|---|---|
| f=21125 | 战斗画面转场结束、消息框画出（空框，s0088..97） |
| ~f=21193 | 两侧立绘到位（s0160） |
| **f=21249** | **球条第一颗开始滑入，同一帧第 1 个字母打出**（s0208） |
| f=21384 | 34 字符打完（= 21249 + 135，4 帧/字符 ✓，s0343） |
| ~f=21389 | ▼ 光标出现（s0348） |
| **f=21467** | 驱动自己的截图帧（9 tap + wait 42 + wait 120 + shot，s0426） |

⇒ ROM 的截图在 **tray age 218**；我们改成 `g.step(338)`（= 我们的 tray age 218）。
这一项纯属采样对齐：两边"球条出现即开始打字、4 帧/字符"的规则本来就一致
（M414/M415），差的是采样点。

## 三、消息框的 ▼ 光标（原作有，我们没有）

ROM 在 `EXT_CTRL_CODE_PAUSE_UNTIL_PRESS` 等按键时每帧重画光标
（text.c `TextPrinterDrawDownArrow` → `graphics/fonts/down_arrows.png`）。量到的形状与节奏：

```
row 0  #########·        ·  = 描边（窗口框色 (41,49,49)，不是文字阴影的浅色）
row 1  ·#######··        每行左右各缩 1px；描边压在左腰、右腰各 1（顶行 1）px、
row 2   ·#####··         最后一行在尖端下方补 2px
row 3    ·###··
row 4     ·#··
row 5      ··
```

- 位置 = 最后一行文字末端 +0px（顶点行与文字基线的关系：文字顶 +3）；
- **浮点节奏**：四个相位 0/-1/0/+1（`sDownArrowYCoords` 0/16/32/16 的行偏移），
  每相位 **9 帧**；相位钟从"打字结束后 8 帧"起算（量的）；
- **不闪烁**：500 帧窗口内一直可见（不是 on/off，只有上下浮动）。

`battle.rs` 里新增 `message_waits_for_a()` / `arrow_dy()` 与绘制块（在消息文字之后、
行动菜单之前）。

## 四、复测（`scripts/visual_oracle.py`）

| 场景 | M418 | 本轮 |
|---|---|---|
| battle_intro | 137px | **0px** |
| battle_moves | 4px | 4px（余量：空槽 PP 条末端一列） |
| 其余六场景 | 0px | 0px |
| 校准 | 3/3 | 3/3 |

其余电池：`cargo test` 682 全绿（app 530 + data 152）、内容回归 11/11、
playthrough m01–m05。

## 附：本轮的测量脚本骨架

```text
load states/battle_oaks_lab_rival.ss1
wait 30 / hold DOWN 32 / wait 30 / hold LEFT 64 / wait 30 / hold DOWN 16 / wait 90
6 × (hold A 4, wait 84)
3 × (hold A 4, 88 × shot)      # 后三次 tap 逐帧抓，跨过球条出现与打字
240 × shot                     # 过掉驱动截图帧
```
探针：`y 125..151, x 14..228` 的浅色像素数 = 已打出的字数（避开框边）；
球条/光标/渐黑分别取对应色彩窗口。逐帧图存在 `/tmp/intro2`（时间线）与
`/tmp/intro3`（光标相位），本目录的 `rom_intro_timeline.png` 是抽帧拼图。
