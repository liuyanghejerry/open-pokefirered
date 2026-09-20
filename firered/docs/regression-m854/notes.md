# M854 — 标题屏的 RESTART：静置 2700 帧之后的"演示循环"

## 缺口

标题屏安定的那条路（CRY 那一拍、主菜单、开新游戏那一拍）已经逐帧零像素差，但**自动
循环**没建：原作的 `Task_TitleScreenTimer`（src/title_screen.c:431-438）在标题屏上数
VBlank，到 **2700** 自毁，`Task_TitleScreenMain` 的 case 1 看见它没了就切
`TITLESCREENSCENE_RESTART` —— 淡黑、停 BGM、停掉 PRESS START 的闪动，然后
`SetMainCallback2(CB2_InitCopyrightScreenAfterTitleScreen)` 从版权页重来一遍。
端口原来会永远停在标题屏上；M839 第七节也记过这条（"RESTART / CRY / Timer 都没做"）。

## 一、原作的形状（都在手边，照抄）

### 1. 计时任务与那个 if/else

```c
static void VBlankCB(void) { ...; if (sTitleScreenTimerTaskId != TASK_NONE) gTasks[sTitleScreenTimerTaskId].data[0]++; }   // :427-428
static void Task_TitleScreenTimer(u8 taskId) { if (data[0] >= 2700) { sTitleScreenTimerTaskId = TASK_NONE; DestroyTask(taskId); } }   // :431-438
```
* 造在 `CB2_InitTitleScreen` 的 case 2（:386，优先级 **2**），和 `Task_TitleScreenMain`
  （优先级 4）同一格；case 0 先把 id 清成 `TASK_NONE`（:364）。
* `SetTitleScreenScene_Run` 的 case 1（:651-653）是 if/else 链：
  `KEYSTROKE_DELSAVE` → `KEYSTROKE_BERRY_FIX`(REV<0xA) → `JOY_NEW(A|START)` → **否则**
  `!FuncIsActiveTask(Task_TitleScreenTimer)` 才切 RESTART。计时任务排在主任务前面，
  所以"它没了"主任务**同一帧**就看得见。
* 启动幕里的 A/B/START"跳过"（:450-456）**不销毁**计时任务 —— 照抄，没有自作聪明。

### 2. `SetTitleScreenScene_Restart` 的五格（:667-706）

| 格 | 做什么 |
|---|---|
| 0 | `DeactivateSlashSprite(tSlashSpriteId)`；`tState++` |
| 1 | `if (!gPaletteFade.active && !IsSlashSpriteDeactivated(tSlashSpriteId))` → `FadeOutMapMusic(10)`、`BeginNormalPaletteFade(PALETTES_ALL, 3, 0, 0x10, RGB_BLACK)`、`SignalEndTitleScreenPaletteSomethingTask()`；`data[1]++` |
| 2 | `if (IsNotWaitingForBGMStop() && !gPaletteFade.active)` → `DestroyTask(FindTaskIdByFunc(Task_TitleScreen_BlinkPressStart))`、`data[2] = 0`；`tState++` |
| 3 | `data[2]++`，`>= 20` 再 `DestroyTask` 一次、`tState++` |
| 4 | `HelpSystem_Disable()`、`DestroyTask(FindTaskIdByFunc(Task_TitleScreenMain))`、`SetMainCallback2(CB2_InitCopyrightScreenAfterTitleScreen)` |

三点和 CRY 那一拍不同：淡出往**黑**（CRY 往白）、`delay = 3`（CRY 是 0）、等的是
`IsNotWaitingForBGMStop()` 而不是 90 帧。

### 3. 那 161 帧：`IsNotWaitingForBGMStop()` 才是长杆

`FadeOutMapMusic(10)`（src/sound.c:143-150）→ `FadeOutBGM(10)` →
`m4aMPlayFadeOut(&gMPlayInfo_BGM, 10)`；`FadeOutBody`（src/m4a.c:692-760）每 `speed`
帧把 `fadeOV` 降 4 个单位、从 64 个单位起 ⇒ **16 × speed** 帧后轨道全停、状态落成
`MUSICPLAYER_STATUS_PAUSE`，`IsBGMStopped()` 这才为真；`MapMusicMain`（src/sound.c:83-110）
挂在主循环尾巴上（**在 callback2 之后**），所以任务那一边再晚一帧才看见 —— 合起来
speed 10 ⇒ **161 帧**。淡黑（8 格 × 5 帧 = 40 帧 + 收尾）早走完了，等的是它。

## 二、落地

`crates/firered-app/src/title.rs`

* `TITLE_TIMER_FRAMES = 2700`、`BGM_FADE_STEPS = 64 / 4`、`MAP_MUSIC_STATE_DELAY = 1`
  三个常量，出处都写在注释里。
* `TitleScreen` 多了 `timer` / `timer_alive` / `restart` / `boot_restart`：
  * `update` 的帧首给 `timer` +1（VBlank 在每帧末尾跑，等价），到 2700 把
    `timer_alive` 清掉（计时任务自毁）；计时任务在 `startup.init >= 3`（`gMain.state`
    到 3 = case 2 办完）那一帧造出来 —— 启动幕里"跳过"不影响它。
  * `RestartScene`（新）：五格照抄，`bgm_stop = 161` 倒计时替代 `IsNotWaitingForBGMStop`。
  * 场景的**跑法**也照原作的任务优先级：闪动任务（0）→ 主任务（4，RESTART 那五格）→
    精灵的 `AnimateSprites`（slash 在 RESTART 的 case 0 停用、**同一帧**的回调就把
    `sState` 打到 2，所以 case 0 的 tick 排在 `slash.tick()` 前面）；RESTART 在场时
    `SetTitleScreenScene_Run` 的 case 1 不再跑（原作只认一个场景）。
  * 淡黑画在成片上：`Visible::restart_y` 与 CRY 的 `white` 是同一个落点
    （`Startup::draw` 里"往白/往黑"两选一），精灵那一层也过。
  * 闪动任务的 `data[15]`/`data[14]`（`SignalEndTitleScreenPaletteSomethingTask`，
    :815-822）补上了：它在淡出结束之后自毁。CRY 那一拍同样打了这一笔（原来没打）。
* 单测：`the_title_timer_hands_over_to_the_restart_at_2700`、
  `a_press_beats_the_restart_on_the_timers_own_frame`（if/else 顺序）、
  `the_restart_scene_walks_its_five_states`（含 `delay = 3` 的每 5 帧一格、161 帧、
  20 帧）、`the_restart_boot_starts_on_the_copyright_screen`（第二遍的版权页形状）。

`crates/firered-app/src/boot.rs`、`main.rs`、`crates/firered-web/src/lib.rs`

* `BootScreens::after_title(game)`：`CB2_InitCopyrightScreenAfterTitleScreen()` =
  `SetUpCopyrightScreen()`，从版权页**自己的第 1 帧**起 —— 没有开机那次的
  `LoadGameSave` / `Sav2_ClearSetDefault`（那些在 `CB2_InitCopyrightScreenAfterBootup`
  里，src/intro.c:1002-1010），也没有开机初始化那 11 帧。
* 交棒那一帧画的是**上一屏**（`SetMainCallback2` 只是换回调）：`inherited_frame` 让
  `after_title` 的第一帧画全黑，真机上就是标题屏那一帧（4346）。
* 三个调用点（`Root::update`、CLI 的 `--boot`、web 的 `WebGame`）都在交棒那一帧之后
  用 `after_title` 换掉屏幕；web 那边原来直接起 `TitleScreen`，现在多了一个
  `Boot` 分支（RESTART 之后一样走完整条开机链）。
* **CLI 的 `--title`**（复核时补的）：这条路原来只 `ts.update()` 到 `--frames` 为止，
  交棒没人接管 —— 第 2700 帧之后会停在黑屏上。现在与 `--boot` 同形（`ts`/`boot` 两个
  `Option` 互相交棒，交棒那一帧由 `after_title` 画），`--title --frames 2900/2950/3000`
  与 `--boot --frames 4358/4408/4458` **逐帧 0 像素**。

`crates/firered-data`、`assets/` 没动。

## 三、顺带修掉的：版权页开头那 89 帧

新层的窗口正好压在版权页的头上，一量就露馅：端口的版权页"整片白"原来是 12 帧
（`COPYRIGHT_SETUP_FRAMES`），而且淡出是**每帧**降 1 —— 真机是白 3 帧（版权页自己的
钟）、之后 14、12、10…**每两帧一格**（`objPaletteToggle`：一帧 BG、一帧 OBJ，`y` 在
OBJ 那趟之后才步进）。开机那一路之所以看着对，是因为它把开机初始化的 11 帧也算进了
白：真机开局第 1..14 帧全白、第 15 帧起才是 223/191/…（量出来的）。

改成：`Bootup { t }`（`BOOTUP_FRAMES = 11` 帧，屏幕全白，只有开机那一路有）+
`COPYRIGHT_WHITE_FRAMES = 3` + `COPYRIGHT_DESCENT_FRAMES = 16`（每两帧一格）。改完
开机第 1..30 帧与真机**逐帧 0 像素**（横跨白 14 帧、223/191/159… 的淡出与安定画面），
RESTART 那一路白 3 帧、第 4 帧 222/真机 223.0（均值）。`boot_compare` 的 54 帧、
`title_compare` 的 startup 54 帧都还是 0（那些帧在 90 与 1465 之后，没被这段波及）。
开机那 1..30 帧原来不在任何门控里（`boot_compare` 的第一帧是 90），这一轮只做了
一次性核对，没有加进门控。

## 四、第二遍与第一遍的差异（本切片的核心问题）

* **原作**：RESTART 只调 `SetUpCopyrightScreen()`，**没有**开机那次的
  `ResetMenuAndMonGlobals` / `Save_ResetSaveCounters` / `LoadGameSave` /
  `Sav2_ClearSetDefault` / `SetPokemonCryStereo`（:1002-1010）；`SetMainCallback2`
  会把 `gMain.state` 归零，所以每一屏（版权页、GF 幕、开场电影、标题屏）都从自己的
  状态 0 起；**存档/旗标/RNG 一个都不复位**。
* **端口**：每一屏的状态本来就是当场新造的（`Startup::new`、`Scene1::new`、
  `TitleScreen::new` 的 `rng = 30840` …），`FireRedGame` 原样带过去 —— 和原作一个
  口径。逐条对过：
  * `TitleScreen`（含余烬）是新建的：`TitleScreen_srand(taskId, …, 30840)` 与新造的
    `rng` 一致，所以**余烬的相位也是重来的第一遍那条**；
  * `Startup::new` 把 `BgStates` 拉回 `black()`、`win = None`，`CB2_InitTitleScreen`
    的 case 0/1 再装一遍；
  * `FireRedGame` 里的存档/旗标/RNG 原样（原作也不复位）。
* **验证**：新层里加了一条**端口侧**的"第二遍 == 第一遍"：RESTART 的第一帧就是开机
  那一路的第 12 帧（版权页自己的第 1 帧），位移固定 **4335**；拿 26 个采样帧
  （版权页含淡入淡出、GF 幕、开场电影的头尾、标题屏启动幕的头尾、安定后的
  1600/1726/1800/2200 —— 余烬在内）逐帧比：**26/26 全 0 像素**（`replay_worst: 0`）。
  也就是说第二遍没有任何屏需要额外复位；真要不一样，这条会立刻红。

## 五、对照层（`scripts/title_compare.py` 新增 restart 档）

* ROM 侧一发连拍（4090..4400），端口侧一帧一次 CLI；
* 余烬期 ROM 的扫描索引会漂（M839-M843 的老账：每 ~19 帧吞一帧），所以**两侧各自
  找自己的 X**（淡黑第一格）与 **W**（版权页第一帧），从 W 起逐帧门控；
* 淡黑那八格不门控（余烬的相位是 settled 档的事），但要比**格数**（8）、**帧距**
  （端口每 5 帧一格、ROM 5..7 = 5 + 漂移）与**每格的整屏均值**。

实测（2026-09-21）：

| 项 | 数字 |
|---|---|
| 淡黑第一格 X | ROM **4169** / 端口 **4169** |
| 版权页第一帧 W | ROM **4348** / 端口 **4347**（标号差 = 漂移 **1**） |
| 淡黑→版权页 | ROM 179 标号 / 端口 178 帧（差的 1 就是那一个重复索引） |
| 淡黑八格 | ROM 帧距 `[6,5,5,5,6,5,5]`、端口 `[5,5,5,5,5,5,5]`；格数都是 8 |
| 每格均值 | ROM `[73.6,62.7,51.4,42.2,30.4,20.9,9.7,1.2]` / 端口 `[72.9,61.5,50.4,41.3,30.1,19.5,8.1,0.0]`（差 ≤ 1.6，全是余烬那点相位） |
| 从版权页起 24 帧逐帧 | **最坏 0 像素** |
| 第二遍 == 第一遍（端口侧 26 帧） | **全 0**（位移 4335） |

淡黑那八格的**像素**没法门控：那一段余烬还在场，而端口的余烬场到 4160 已经漂了
（同索引比 2200-3600 px；M843 在 2290 那会儿还只有 2-137 px）—— 这是标题屏安定期
自己的老账（settled 档只报不门控），本切片没动，如实记在下面。

## 六、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1281 passed / 0 failed / 8 ignored**（+4：计时、if/else 顺序、五格、第二遍的版权页） |
| `cargo check -p firered-web` | ok（web 那侧多了一个 `Boot` 分支） |
| `cargo test -p firered-data --lib` | **311 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m854` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/title-cmp-m854` | verdict: **pass**（startup 54 帧全 0；**restart 最坏 0、replay 全 0**；settled 2188 / 2903 只报） |
| `python3 scripts/main_menu_compare.py --output /tmp/m854-menu --rom-sav /private/tmp/m851b/rom.sav` | verdict: **pass**（menu 两态各 0；no_save 报表；handover 35 帧 0） |
| `python3 scripts/content_regression.py` | **37/37 pass** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m854-playthrough` | **pass**（13/13 里程碑、467 场战斗、6 次白屏、498 s） |

## 七、还欠的 / 不确定

* **余烬场在 4160 一带的漂移**：同索引 2200-3600 px（M843 在 2290 时是 2-137 px），
  说明端口那套 `Task_FlameSpawner` 移植在长跑（2400 帧）之后会偏出 1 帧上下。
  淡黑那八格的像素门控要等这个查清楚（不在本切片范围）。
* **黑屏段的 1 帧**：ROM 从"最后一格黑"到"版权页第一帧"是 141 个标号（含读不出的
  重复索引），端口是 142 帧；标号差在版权页那头量到 +1，所以两边差在 ±1 帧之内。
  `IsNotWaitingForBGMStop()` 的 161 是按 `FadeOutBody` 的 16 × speed + `MapMusicMain`
  那一帧推出来的，真机黑屏上量不到第二根锚，这一段的口径**没有被像素验证**。
* **半透明与 OBJ 那一半的调色板**：RESTART 的淡黑是 `PALETTES_ALL`，端口的成片
  混合在两端（BG/OBJ）同时生效；真机的淡出是每帧只混一半（`objPaletteToggle`），
  所以精灵那半在 1 帧的尺度上会差一点点（端口在 RESTART 这一段没建那一帧的差）。
  本层的门控从"版权页第一帧"起，正好避开它。
* `title_compare.py` 的 settled 档（余烬相位）仍旧只报不门控。
