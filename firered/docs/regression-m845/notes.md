# M845 — 升级闪白与 `drawlvlupbox`（升级那一串的逐帧对齐）

## 缺口

M844 做完经验条自己的拍子后，`docs/regression-m844/notes.md` 结尾留了两条：升级那 23
帧的**闪白**（27479–27501，条保持在满格）没做，`drawlvlupbox` 的**升级框**整块没做
（端口只印一行字）。还有一条尾巴：`SE_EXP` 的 `m4aSongNumStop` 在端口里没有对应动作。

## ROM 的做法

### 一、闪白 = `B_ANIM_LVL_UP`

条落地那一帧（`Task_GiveExpWithExpBar` 的 −1）→ `Task_LaunchLvlUpAnim`
（`src/battle_controller_player.c:1144-1151`）→
`InitAndLaunchSpecialAnimation(battlerId, battlerId, battlerId, B_ANIM_LVL_UP)` →
`LaunchBattleAnimation(gBattleAnims_Special, 0, …)`，也就是
`data/battle_anim_scripts.s:11034-11041` 的 `Special_LevelUp`：

```
playsewithpan SE_EXP_MAX, 0
createvisualtask AnimTask_LoadHealthboxPalsForLevelUp, 2
delay 0
createvisualtask AnimTask_FlashHealthboxOnLevelUp, 5, 0, 0
waitforvisualfinish
createvisualtask AnimTask_FreeHealthboxPalsForLevelUp, 2
```

`AnimTask_FlashHealthboxOnLevelUp`（`src/battle_anim_special.c:562-608`）把**血条精灵调色
板第 6 项**往 `RGB(20,27,31)`（5 位）逐帧混合：系数每帧 ±2，0→16→0，共 16 次调用；之后
`Task_UpdateLvlInHealthbox` 重画整个血条框（等级、HP 数字、条），`Task_UpdateLvlInHealthbox`
之后脚本才往下走。

### 二、框 = `Cmd_drawlvlupbox`

`src/battle_script_commands.c:5665-5765`。在战斗里 `IsMonGettingExpSentOut()` 为真，所以
滑入横幅（state 1/2）跳过，剩下：

- state 3：`HandleBattleWindow(18, 7, 29, 19, WINDOW_BG1)` —— 窗口框画在 BG1 的 (18,7)..
  (29,19)，内容区 (19,8)..(28,18) = 屏幕 (152,64) 80×88；框是**玩家设定的窗口花纹**
  （`LoadUserWindowGfx(2, 0x022, BG_PLTT_ID(1))`，`src/battle_bg.c:692-694` →
  `DrawTextBorderOuter` 的 9 块瓦片，`src/text_window.c:107`），档 1 的调色板
  (`user_frame_pal.bin`)：13 高光 (140,140,206)、14 暗环 (115,107,132)、11 亮环
  (222,214,222)、15 外描边 (41,49,49)。
- 文字用 **BG 调色板第 5 档**的 12..15 四项（`LoadBattleMenuWindowGfx` 当场写死，
  `src/battle_bg.c:696-700`）：12/13 = RGB(9,9,9)（正文 (74,74,74)）、14 = RGB(31,31,31)
  （窗口底 (255,255,255)）、15 = RGB(26,26,25)（阴影 (214,214,206)）。
- state 4：`DrawLevelUpWindow1()` = `DrawLevelUpWindowPg1`
  （`src/pokemon_special_anim_scene.c:1495-1526`）：六行，行高 15，名字在 x 0；第 1 页是
  **增量**：正负号（小字）在 x 56，数字在 x 68（一位）或 62（两位），且数字前带一个空
  格（`textbuf[0] = CHAR_SPACE`）——所以数字右对齐。
- state 5：等拷贝，`gBattle_BG1_Y = 0`（框现身）；state 6：**等按键** →
  `DrawLevelUpWindowPg2`（`:1528-1560`）第 2 页：同样的六行，值是**升级后的数值**，按位
  数右对齐（x 74 / 68 / 62）；state 8：再按一次 → 清窗口、收尾。
- 行序是 `MAX. HP, ATTACK, DEFENSE, SP. ATK, SP. DEF, SPEED`，`GetMonLevelUpWindowStats` 的
  存储序是 `HP, ATK, DEF, SPEED, SPATK, SPDEF`，两个 draw 函数都做
  `[0,1,2,4,5,3]` 的重排；第 1 页的增量 = 行内 `after - before`，其中 before =
  `gBattleResources->beforeLvlUp->stats`（`Cmd_getexp` case 3 抓的快照）。

### 三、`SE_EXP` 的"停"到底是什么

`Task_GiveExpWithExpBar` 的 −1 分支第一句是 `m4aSongNumStop(SE_EXP)`
（`src/battle_controller_player.c:1120`）；闪白自己的脚本又 `playsewithpan SE_EXP_MAX`。
把两份 midi 的记号挖出来看：

```
se_exp.mid      markers: []
se_exp_max.mid  markers: []
se_low_health.mid markers: ['[', ']']      ← 只有低血量嘟嘟才是循环
mus_title.mid   markers: ['[', ']']
```

`mid2agb` 只在 `]` 标记处生成 `GOTO`（`tools/mid2agb/agb.cpp:473-486`），所以 **SE_EXP
不循环**：它是 0.402 s 的一次性音效（`assets/sfx/index.json`），条落地时它早放完了，
`m4aSongNumStop` 只是收尾动作——端口用一次性 `se(SE_EXP)` 就对。真正该加的是升级那一
声 `SE_EXP_MAX`（0.251 s，同样不循环），端口在闪白开始那一帧发。

## 实测（本轮的 ROM 帧）

驱动仍是 `/tmp/vo-082/states/battle_oaks_lab_rival.ss1` 那场原作第一战（`tools/mgba/`
里 M844 的 `exp_bar_probe.lua` / `exp_bar_capture.lua`），本轮看两段：

- **闪白**：条落地 27479；27479+5..27479+19 是系数 2,4,…,16,14,…,2 的调色板混合
  （27484..27498，能数出 (82,107,99)→(90,115,115)→…→(165,222,255)→…→(90,115,115)）；
  27502 重画（等级 5→6、HP 8/20→10/22、条归零）。**注意 27501（−1+22）那一帧 ROM 的
  *文字* 已经是新值**（"Lv6"、"10/ 20"）——窗口拷贝比血条瓦片的直写早一帧，端口的
  单帧渲染把这个 1 帧错位画在一帧里。
- **框**：27502 重画后 27508 开始印 "CHARMANDER grew to / LV. 6!"，打字到 27620；27631
  框现身（第 1 页）——因为 `printstring` 会一直等到打印机空闲
  （`PlayerHandlePrintString` 收尾用 `CompleteOnInactiveTextPrinter2`，
  `src/battle_controller_player.c:1096-1105`），所以框要等那句字打完；27697 按键翻第 2
  页（SE_SELECT）；27769 再按一次收框；27789 第二趟经验开始爬。

## 落地（端口）

- **`LevelFlash`**（新）：`t` 从条落地那一帧起算，`coeff()` 给出
  `0,0,0,0,0,2,4,…,16,14,…,2,0,0,0`（`LevelFlash::END = 23` 就是 ROM 的重画帧）；
  `blend5()` 复刻 `BlendPalette` 的 5 位算法；混合目标是 `RGB(20,27,31)`（5 位）。
  `tick_level_flash` 在 `tick_exp_bar` **之前**跑，所以落地帧的 `t` 还是 0。
- **闪白的像素范围**：`AnimTask_FlashHealthboxOnLevelUp` 混的是血条精灵调色板**第 6 项**，
  端口里就是 (82,106,98)——所以 `blit_rgba_tinted`（血条框本体）、`draw_hp_bar`、
  `draw_exp_bar`、`blit_element`（HP 字样）都带上 `flash: Option<u8>`，凡这个颜色的像素
  一起走（一开始只染了血条框本体，ROM 帧里经验条框、血条框都在闪，于是补齐）。
- **`Step::LevelUpBox { rows }`**（新）+ `LevelUpBox`：`grant_faint_exp` 每次升级都发一拍
  （用一份临时 `Mon` 跑 `recalc_stats` 拿"升级后"的六项，`level_box_rows` 做 [0,1,2,4,5,3]
  重排）；`apply_step_text` 起框（第 1 页）；`BattlePhase::Resolving` 里框存在时**只认按
  键**：一次翻第 2 页（`SE_SELECT`），再一次收框、脚本继续。
- **`draw_level_up_box`**：`draw_user_window(152, 64, 80, 88)` + 六行（`MAX.` 小字 +
  FONT_NORMAL 的 " HP"，第 1 页 ` + n` / `- n`，第 2 页按位数右对齐），墨色 (74,74,74)、
  阴影 (214,214,206)，画在留言框之后（ROM 里框是 BG1 优先 0、留言框 BG0 优先 1）。
- **`ExpPass::hp`**（新）：血条框印的 HP/上限。ROM 的账要到条落地才更新，所以爬升与闪白
  期间显示的是**旧值**（8/20），重画那一帧才 10/22；端口在 `ExpBar` 上带着这个数，条在
  时以它为准（M583 的受击保持属于另一段时间窗）。顺带把 HP 条的填充换成 ROM 的整除
  （`hp*48/max` 加"非空至少一格"），原来 `round()` 在 10/22 会多一格。
- **`SE_EXP_MAX`**（新常量 84）：闪白开始那一帧发；`SE_EXP` 保持一次性（见上）。
- **消息两行**：`sText_PkmnGainedEXP` / `sText_PkmnGrewToLv` 自带换行，`Step::ExpBar` 的
  文字现在按 `\n` 拆成两行（此前端口把 "\n" 当普通字符，框里挤成一行）。
- **升级拍的节奏**：带爬升的那一拍（`pass.gained > 0`）现在是**动画驱动**——条和闪白跑完
  就进下一拍，不再叠加 60 帧等按键（ROM 的控制器一撒手脚本就走）。于是升级词落在
  落地 +23 帧（ROM 的重画帧；ROM 自己的 `printstring` 落在 +29，差的那几帧是 fanfare 与
  打印命令本身）。

## 与 ROM 逐帧比（`level_up_frame_dump`）

`cargo test -p firered-app -- --ignored level_up_frame_dump` 把端口这一段的每一帧写到
`/tmp/m845/port_*.rgba`（对局用的是 ROM 存档里那只喷火龙：性格 Naughty、IV 22/5/15/20/20/17，
六项 20/11/10/12/9/12 → 22/12/11/13/10/14；HP 8/20；exp 135；对 SQUIRTLE Lv5，训练家战
×1.5 得 70——与 ROM 帧里那行字一模一样）。逐像素比（都量化到 5 位；`python3 scripts/level_up_compare.py` 自己跑 ROM 抓帧、端口转
储与比对，9 秒一遍）：

| 窗口 | 帧 | 差异 |
|---|---|---|
| 闪白 24 帧（条落地 L 起） | ROM 27479–27502 ↔ 端口 201–224 | **29 px / 83736**，全在 L+22 那一帧——就是 ROM 窗口文字早一帧的错位 |
| 框第 1 页 | ROM 27640 ↔ 端口 286 | **0 px / 9588** |
| 框第 2 页 | ROM 27700 ↔ 端口 287 | **0 px / 9588** |

血条框整块（128×64 的不透明像素）除 L+22 外**逐帧全 0**：闪白的系数曲线、等级数字、
HP 数字、经验条、HP 条全都对上了。

## 测试

- `battle::tests::level_up_box_shows_the_roms_own_rows`（新）：ROM 那只的六行
  `[(2,22),(1,12),(1,11),(1,13),(1,10),(2,14)]`，以及"一按翻页、再按收框"。
- `battle::tests::exp_bar_matches_the_roms_own_frames`（M844，扩写）：拍子之后多了闪白的
  逐帧系数断言（`[0,0,0,0,0,2,4,…,16,14,…,2,0,0,0]`、条全程保持 64 px）与"升级拍落在
  +101"（13 按住 + 64 步 + −1 + 23 闪白）；升级词改成 ROM 的 `grew to\nLV. 6!`；框那一
  拍的两页也在这里按帧点过。
- `battle::tests::exp_gain_walks_the_bar_through_a_level_up`（M844，改）：多了一拍框，
  走帧时按框的出现按键。
- `battle::tests::level_up_frame_dump`（新，`#[ignore]`）：上面那张表的帧转储。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1260 passed / 0 failed / 6 ignored**（+1 测试，+1 ignored） |
| `cargo test -p firered-data --lib` | **310 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m845` | 54 帧全 0，`verdict: pass` |
| `python3 scripts/content_regression.py` | 35/35 |
| `python3 scripts/playthrough_frlg.py` | **13/13**（507.2 s，467 场战斗 / 6 次全灭重来） |
| `python3 scripts/level_up_compare.py --output /tmp/level-up-cmp` | flash 29 px / 83736（全在 L+22）、box 0 / 0，`verdict: pass` |

## 取舍与已知差异

- **文字晚一帧**：ROM 的窗口拷贝比血条瓦片直写早一帧（27501 就换了等级/HP 文字，27502 才
  换条），端口一帧画完，所以对齐在 27502；闪白窗口 24 帧里就这 29 px。
- **`SE_EXP` 的"停"**：ROM 那句 `m4aSongNumStop` 对端口没有对应动作——midi 记号显示它不是
  循环音（只有低血量嘟嘟循环），0.402 s 早放完了（见上）。真加上的只有 `SE_EXP_MAX`。
- **双打仍不动条/不闪**：ROM 的双打既没有经验条也不发条任务；双打的升级闪白（
  `gBattlerPartyIndexes[battlerId ^ BIT_FLANK]` 那一支）端口没做（双打引擎自己一套）。
- **空格推进**：第 1 页数字前的空格由 FONT_NORMAL 的宽度表推进（端口 `latin_widths` 与
  ROM 一致，框的两页逐像素为 0 就是证据）。
- **横幅（state 1/2）没做**：后备那只（EXP SHARE）升级时 ROM 会先滑出带名字/图标的横幅
  （`InitLevelUpBanner`/`SlideInLevelUpBanner`），端口只画框；战斗里在场那只本来就走
  state 3，不受影响。
