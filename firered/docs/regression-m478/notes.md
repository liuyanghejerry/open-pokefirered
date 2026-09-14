# M478 — 昵称流程（`Mon::nickname` + 孵出后的取名提示 + 全界面印昵称）

M477 的孵化演出把原作 `CB2_EggHatch_1` 做到了 state 7 就收工（当时本端口还没有昵称数据模型）。
这一轮补上昵称：数据字段、全界面印名字、以及孵出后的 YES/NO → 命名画面。

## 原作

`Mon` 的昵称是 `MON_DATA_NICKNAME`（10 字符 + 结束符），印名字的地方一律走
`GetMonNickname`：有昵称印昵称，否则印种族名。孵出的那一条链（daycare.c）：

| state | 做什么 |
|---|---|
| 5 | `DayCare_GetMonNickname(&gPlayerParty[…], gStringVar1)` → `gText_HatchedFromEgg`（"X hatched from the EGG!"，speed 0xFF 立刻打印） |
| 8 | 昵称进 `gStringVar1`；`gText_NickHatchPrompt`（"Would you like to nickname the newly\nhatched X?"）以 **speed 1** 打印 |
| 9 | `IsTextPrinterActive` 结束后 `LoadUserWindowGfx2` + `CreateYesNoMenu(&sYesNoWinTemplate, FONT_NORMAL_COPY_2, 0, 2, 0x140, 14, 0)`（6×4 tile，tilemap (21,9) = 像素 (168,72)，默认光标在 YES） |
| 10 | `Menu_ProcessInputNoWrapClearOnChoose()`：0 = YES → `DoNamingScreen(NAMING_SCREEN_NICKNAME, gStringVar3, species, gender, personality, EggHatchSetMonNickname)`；1 / -1 → 跳过 |
| 11/12 | 淡出、清场、`CB2_ReturnToField` |

命名画面（naming_screen.c）：`sMonNamingScreenTemplate` = `maxChars` = POKEMON_NAME_LENGTH (10)、
标题 `gText_PkmnsNickname`（"'s nickname?"，名字接在宝可梦名后面）、默认键盘页大写字母、
带性别图标；`EggHatchSetMonNickname` 用 `SetMonData(…, MON_DATA_NICKNAME, gStringVar3)` 写回。
`AddTextPrinterParameterized4` 的 x/y 是**像素**偏移（窗口 (2,15) 起点 (16,120)）：消息 (0,3) =
(16,123)，提示 (0,2) = (16,122)、第二行 122+15 = 137（`maxLetterHeight 14 + lineSpacing 1`）。

## 本端口

1. `firered-data::Mon` 新增 `nickname: String`（serde default，空 = 用种族名）与
   `display_name()`；构造路径默认空，老存档读进来也是空。
2. 全界面印名字改走 `display_name()`：摘要页 `PageText.name`、队伍页每格的名字行、战斗里的
   消息与血条框名字标签、双打同款（昵称为空时与种族名逐字节相同，画面不变）。
3. 孵化场景补 state 8/9/10：提示逐字打印（4 帧/字符，与战斗消息框同一条约定）、
   标准 YES/NO 窗（(168,72)，抽成共用的 `draw_yes_no_window`，野外对话也走它）、
   YES → `NameEntry::new_nickname`（标题 "X's nickname?"、上限 10、预填当前名字）→ END 写
   `mon.nickname`；NO/B → 直接淡出。
4. 窗格裁剪：原作的 `CopyGlyphToWindow` 把每个字形裁在 `window.width * 8` 处（提示第一行
   37 字符 ≈ 238px > 窗口 208px，实测宽度见下），本端口按同样的窗口右边界裁行。
5. 顺带订正 M477 的消息位置：`EggHatchPrintMessage(…, 0, 3, …)` 的 3 是像素不是 tile，
   正确位置是 (16,123)（M477 曾按 tile 放在 (16,144)），并把 m477 的截图重抓。

## 自测截图（`ours-nick-*.png`）

debug server：`give_pokemon {TOGEPI, egg, cycles_left:1}` → `daycare_step 255` → 逐帧驱动：

| 帧 | 状态 | 看到什么 |
|---|---|---|
| `ours-nick-1-prompt` | phase 6, prompt 5 | 提示刚开始逐字打（"Would"） |
| `ours-nick-2-prompt-full` | phase 6, prompt 52 | 两行提示打完（第一行被窗口右边界裁掉） |
| `ours-nick-3-yesno` | phase 7 | YES/NO 窗开在 (168,72)，光标在 YES |
| `ours-nick-4-naming` | phase 8 | 命名画面：标题 "TOGEPI's nickname?"、输入框预填 TOGEPI |
| `ours-nick-5-keyboard-typed` | phase 8 | DEL 四次后输入框是 "TO"，光标在 END |
| `ours-nick-6-party` | overworld | 队伍页那一格印的是昵称 **TO**（Lv5 / HP 18/18） |

## 电池

- `cargo test` **744 全绿**：app **575**（新增 `the_hatch_offers_to_name_the_newborn`、
  `battle_messages_print_the_nickname`，M477 那条改成走完提示 + NO 分支）+ data **169**
  （新增 `display_name_prefers_the_nickname`）。
- visual oracle **十六场景全部 pass**（15×0px + `summary_flip` 26px / 0.0677%）、校准 3/3；
  内容回归 11/11、playthrough m01–m05。昵称为空 ⇒ 所有画面逐像素不变，这是这轮改动的硬门槛。

## 已知缺口（下一刀）

- [ ] 改名流程本身（Name Rater / 队伍页的改名入口）还没接；本端口只有孵化这一条能起名。
- [ ] 命名画面是引擎自己的键盘（M349 的 `NameEntry`），不是 ROM 那张带宝可梦立绘/性别图标的
      完整画面；`copyExistingString` / 键盘页切换等细节按本端口既有约定。
- [ ] 敌人（训练家）宝可梦的昵称：数据模型已通，但 NPC 队伍构造不设昵称，所以战斗里仍是种族名。
- [ ] 血条标签的 UNOWN 后缀（`-A`）仍由 `species` 查表：将来"有昵称的 UNOWN"会显示成 `昵称-A`，
      decomp 的 `UpdateNickInHealthbox` 只印昵称（口径待定）。
- [ ] 提示行按窗口右边界整字形裁切（原作会画一半被裁的字形），差至多一个字形的像素。
- [ ] 这一整场没有 ROM 侧 oracle 帧（存档里没有蛋）：上面所有位置/时序都来自 decomp 与自测截图。
