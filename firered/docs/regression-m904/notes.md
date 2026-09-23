# M904 — 开场那颗 Ⓐ 文字光标自己的钟：量准、建模、把两处 dock 去掉

日期：2026-09-24。范围：`crates/firered-app/src/game.rs`（`text_cursor_y2` 的常数、
新字段 `IntroScene::cursor_frames` + 它每一处 tick/重起、`text_cursor()`、`intro`
那条 debug 字段、两条单测）、`scripts/visual_oracle.py`（**删掉**
`SCENE_EXCLUDE["intro_guide_turn"]` 与 `SCENE_EXCLUDE["intro_guide_handoff"]`
那三带、`intro_guide_handoff` 驱动器加一条相位等、两处场景说明）、
`docs/regression-m904/`。

## 0. 结论

M902/M903 给这颗光标留了两笔账：`intro_guide_handoff` 量到相位 18、`menu` 那一档量到
19、源码数出来是 17；`intro_guide_turn` 里它的 bob 中间「少走一步」（一个值保持 18
帧）。两处都被 `SCENE_EXCLUDE` dock 掉了。这一片把那台钟量到底：

1. **两个谜是同一件事**：真机的**主循环**在 `Task_ControlsGuide_LoadPage`（以及
   `Task_PikachuIntro_LoadPage1`）那一趟里**停住**——一帧一格的主循环整整 9 帧没转，
   而 VBlank 中断照走。量法：拿 `gMain.keyRepeatCounter`（按住一个无关的键，主循环
   每转一圈它减一）逐帧读，它在那 9 帧里冻住；同一段里精灵的 `sDelay` 也冻在 0。
   `intro_guide_turn` 的「少走一步」就是这 9 帧；M902 §6.1 里那笔说不清的「11 帧」
   （载入晚 11）也是同一条机制，只是那一段在皮卡丘页载入之前（黑屏，看不见）。
2. **端口原来那条 19** 不是常数错，是**相位锚**错：`text_cursor_y2` 的入参原来是
   `guide_frames`/`pika_frames`（**皮卡丘那三块精灵的 `SpriteAnim` 钟**），19 里
   揉进了「端口的钟比真机早/晚一格」。这一片把光标拆成**它自己的一台钟**
   （`cursor_frames`），常数回到源码的真值 **17**，创建帧→第一次看得见的变化按
   「创建帧 + 17」钉住。
3. **两处 dock 都去掉了**：`intro_guide_turn` 46 帧、`intro_guide_handoff` 120 帧
   逐帧 0 px（含两颗光标各自那一格）。
4. **`menu` 那一档照旧 pass**（`worst_frame_diff = 0`）：它的栅格由白屏帧反推，
   那一档要的相位由 `NEW_GAME_CURSOR_HEAD_START = 2`（交棒帧的读数）+
   `TEXT_CURSOR_PORT_LEAD = 1`（真机那颗 OAM 是回调之后一帧才画上屏）一起对出来。
5. **皮卡丘那三块精灵的 `SpriteAnim` 钟没动**（`guide_frames`/`pika_frames` 的语义
   一字未改，只有光标不再读它们）。

## 1. 怎么量的

三条探针（都在 `probes/`，都**不**和 oracle / 别的 mGBA 驱动并行跑）：

| 工具 | 量什么 | 读法 |
|---|---|---|
| `probes/cursor_clock.py`（+ `cursor_clock.lua`）| 真机那颗光标**自己的钟** | 直接读 `gSprites[]` 的 `x/y/y2`（0x20/0x22/0x26）、`data[0]`（`sDelay`）、`data[1]`（`sState`）与 `gMain.keyRepeatCounter`（0x03003122）——**不受淡入淡出遮挡** |
| `probes/frame_pixels.py` | 真机/端口逐帧 PNG 里那颗箭头的 `y2` | 格子里最上面一行「红通道 > 0」（引导屏的底色是纯蓝、皮卡丘页的底图不是红） |
| `probes/port_clock.py` | 端口每条路径**逐帧的钟值** | 把 oracle 那几个驱动器逐字照抄，每抓一帧打一行 `get_state`（`cursor_frames` / `guide_frames` / `page` / `guide_flip` …）|

`gSprites` 的基址 0x02020284、`gMain` 的 0x030030F0 是 M855 的探针量的
（docs/regression-m855 §一），这一片的读数与它们的 `vbc`（`gMain.vblankCounter2`）
对得上（每帧 +1）。

**一帧的归属**（三处都要按这条读）：`shot f{i}` / 端口第 i 次 capture 展示的都是
「press 帧 + 1 + i」那一帧的**画面**；而真机那颗 OAM 是**回调之后一帧**才画上屏
（`BuildOamBuffer` → 下一帧的 VBlank 才搬 OAM）。所以「探针第 N 行的状态」= 「画面
第 N+1 帧」；下面所有表都按**画面帧号**（= 端口 capture 号）写。

## 2. 逐帧读数（真机）

### 2.1 `intro_guide_turn`（操作说明 1→2 页，46 帧）—— 那颗 Ⓐ 光标

探针（`rom_clock_turn.log` + `rom_clock_turn_stall.log`）与逐帧 PNG 两路一致：

| 画面帧 | 真机 `y2` | 真机 `sDelay`(d0)/`sState`(d1) | 主循环 `keyRepeatCounter` |
|---|---|---|---|
| 0（press+1）| 0 | 0 / 1 | 40 |
| 1 | **1**（抬起来）| 8 / 2 | 39 |
| 2..9 | 1 | 7..0 / 2 | 37..30 |
| 10 | **2** | 8 / 3 | 29 |
| 11..18 | 2 | 7..0 / 3 | 28..21 |
| 19 | 2 | 0 / 3 | 25（这一帧主循环还转了一次：`Task_ControlsGuide_LoadPage`）|
| 20..28 | 2（**冻住**）| **0 / 3 一直不变** | **25 一直不变**（这 9 帧主循环一步没转）|
| 29 | **1** | 8 / 0 | 25→24 |
| 29..36 | 1 | 7..0 / 0 | |
| 37 | **0** | 8 / 1 | |
| 38..45 | 0 | | |

* 步点（箭头动过的帧）：**1、10、28、37、46**（不是等距的 9）——中间那个 19 的位置
  少了一步，因为真机主循环在 20..28 那 9 帧里**一步没转**，`sDelay` 冻在 0。
  （端口照抄这 9 帧时把窗口摆在 capture 19..27 上 —— 也就是 `GuideFlip` 的
  `[BAR, LOAD]` 那 9 帧，位置差一格但整段都在淡出里，屏幕上逐帧 0 px。）
* 「创建帧」在这条路径上看不到（savestate 落在它出生之后），但从相位反推：真机的
  `y2` 在 0/1/2 三段上分别停 1/9/18/9/9 帧，与「创建帧 + 17 第一次抬起」一致。

### 2.2 `intro_guide_handoff`（操作说明第 3 页 → 皮卡丘第 1 页，120 帧）

**引导那颗光标**（`rom_clock_guide_handoff.log`）：它一帧一格地走，**没有**停过
（步点 5、14、23、32），到第 39 帧 `DestroyTextCursorSprite` 把它销毁（读数是
`none`）。

| 画面帧 | 0..4 | 5..13 | 14..22 | 23..31 | 32..38 | 39.. |
|---|---|---|---|---|---|---|
| 真机 `y2` | 2 | 1 | 0 | 1 | 2 | （销毁）|

**皮卡丘那颗光标**：精灵在第 **84** 帧建（读数里第一次出现 `x=229 y=149`，
`d0=8` 表示回调还没跑），它的步点是 92（第一步，写回 0，看不见）、**101、110、119**
（每个 9 帧）。主循环在 **73..83** 停了 11 帧（`keyRepeatCounter` 冻住），载入就在
停完之后那一帧 —— 这就是 M902 §6.1 里说不清的那 11 帧。

### 2.3 `intro_handoff`（皮卡丘第 3 页 → Oak 演讲，305 帧）

那颗光标在 press 的**下一帧**就被销毁了（`Task_PikachuIntro_Exit`），整条 305 帧的
窗口里 `none` —— 这一场对光标的钟**没有约束**（M901 的门控只判链身）。

### 2.4 `menu` 那一档（开机 → 标题 → 菜单 → 新游戏 → 操作说明第 1 页）

从开机一路读（`rom_clock_boot_menu.log`，`--rom` 放在没有 `.sav` 的拷贝上，与
`main_menu_compare.py` 的 (d) 档同一条路）：

| 计数（探针）| `gMain.state` | 精灵 | 说明 |
|---|---|---|---|
| 1890..1894 | 0..2 | none | 主菜单的压暗；case 2 = 1894（1895 起白屏）|
| 1895..1899 | 3..6 | none | case 6 只有 1 帧 |
| **1901..1905** | **7** | none | **case 7 占了 5 帧**（主循环在这里停 4 帧）|
| **1906** | 8 | **第一次出现**（`d0=8`，回调还没跑）| 精灵是这一帧建的 |
| 1907 | 9 | `d0=7` | 第一个回调 |
| 1908.. | 10→0 | `d0=6..` | 交棒 |
| 1915（d0=8）| | `y2` 写回 0 | 第 9 个回调，看不见 |
| **1924（d0=8）** | | **`y2` = 1** | 第 18 个回调 —— 画面在 **1923** 上抬起（M853 的一字不差）|

`shot_label` 的约定：`shot` 抓的是「标签 + 2」那一帧的计数器，而画面展示的是前一帧
的状态 —— 所以 label 1923 = 计数器 1925 = 计数器 1924 那一次回调的结果。

**这张表把三件事定死了**：

* 精灵建在 case 7 那一格的**末尾**（case 7 自己就占了 5 帧 —— 端口原来把这 5 帧记在
  case 6 上，`NEW_GAME_TILE_COPY_FRAMES`，两条路的**可见**结果一样、光标那一拍差一帧）；
* 第一次看得见的抬起 = 创建帧 + **17**（不是 18、19）；
* 端口的交棒帧是 1908、白屏帧与真机同一格（1895）—— 于是端口那台钟在交棒帧该读
  **2**（`NEW_GAME_CURSOR_HEAD_START`），画的时候再扣 **1**（`TEXT_CURSOR_PORT_LEAD`，
  真机那颗 OAM 是回调之后一帧才画上屏）。

## 3. 原作那台钟（逐行）

```
#define CURSOR_DELAY 8                       // src/text.c:11
static void SpriteCB_TextCursor(struct Sprite *sprite)   // :1282-1310
{
    if (sprite->sDelay) sprite->sDelay--;
    else {
        sprite->sDelay = CURSOR_DELAY;
        switch (sprite->sState) { case 0: y2 = 0; break; case 1: y2 = 1; break;
                                  case 2: y2 = 2; break;
                                  case 3: y2 = 1; sprite->sState = 0; return; }
        sprite->sState++;
    }
}
u8 CreateTextCursorSprite(...)  // :1313-1323：sDelay = CURSOR_DELAY（8）、y2 从 0 起
void DestroyTextCursorSprite(u8)  // :1325-1330
```

逐拍数（创建那一帧的 `AnimateSprites` 就跑一次回调）：

| 回调序号 | `sDelay` | 写下的 `y2` | 看得见吗 |
|---|---|---|---|
| 1..8 | 8→0 | 不动 | |
| **9** | 装回 8 | **0**（本来就在 0）| 看不见 |
| 10..17 | 8→0 | 不动 | |
| **18** | 装回 8 | **1** | **第一次看得见的变化** |
| 27 | | 2 | |
| 36 | | 1 | |
| 45 | | 0 | |

也就是「创建帧 + 17 抬起来」，之后每 9 帧一格、`[1,2,1,0]` 一个 36 帧周期 ——
与 §2.4 的读数、§2.1 的步点都一致。

**它为什么能「一个值保持 18 帧」**：`sDelay` 只在回调里动，而回调挂在
`AnimateSprites` 上；真机主循环在那一趟里停了 9 帧（§2.1），于是那 9 帧它一格没走。
端口那台「每帧 +1」的钟要复现它，就必须同样在这 9 帧里停 —— 这就是新字段
`cursor_frames` 与 `guide_frames`/`pika_frames` 唯一的差别。

**主循环为什么停**：没查到（§7 第 1 条）。量到的是「主循环没转、VBlank 中断照来」
（`keyRepeatCounter` 冻住、`vblankCounter2` 每帧 +1），停的帧数按场合不同（4/9/11），
端口只把操作说明翻页那 9 帧照抄进了光标的钟。

## 4. 改了什么

`crates/firered-app/src/game.rs`：

1. `text_cursor_y2`（:1249 起）：常数 19 → **17**，doc 换成 §3 那台钟的账；
   `t = frames − 17`、`[1,2,1,0][((t)/9) % 4]`（`frames < 17` 一律 0）。
2. 新常量 `NEW_GAME_CURSOR_HEAD_START = 2`（:5185 起）与
   `TEXT_CURSOR_PORT_LEAD = 1`（:5193 起），标注来处（§2.4 的两行读数）。
3. `IntroScene` 新字段 `cursor_frames: u32`（:5370 起，注释写明它与另两台钟的来路）。
4. 交棒那一帧（:67496）`intro.cursor_frames = NEW_GAME_CURSOR_HEAD_START`。
5. `update` 里这台钟的 tick：
   * 翻页链在手上时（:6179 起）：`GuideFlip::[BAR, LOAD]` 那 9 帧**不走**，其余照走；
   * 引导页其余帧（:6204 起）：与 `guide_frames` 同步 +1；
   * 皮卡丘那三页（:6272、:6233）：与 `pika_frames` 同步 +1；
   * 皮卡丘第 1 页载入那一帧（:6303）：归 0（`CreateTextCursorSprite` 就在那一格）。
6. `text_cursor()`（:6551 起）：`let age = cursor_frames.saturating_sub(TEXT_CURSOR_PORT_LEAD)`，
   两颗光标都读它；`guide_frames`/`pika_frames` 不再喂给光标。
7. `intro` 的 debug 字段多一个 `cursor_frames`（驱动器靠它对相位）。
8. 单测：`the_text_cursor_bobs_on_its_own_clock` 按 17 重排相位；新增
   `the_text_cursor_steps_first_on_its_eighteenth_callback`（创建帧 → 第一次看得见
   的变化）。

`scripts/visual_oracle.py`：

9. **删掉** `SCENE_EXCLUDE["intro_guide_turn"]` 那一带与
   `SCENE_EXCLUDE["intro_guide_handoff"]` 那两带（三带都不再有 dock）。
10. `intro_guide_handoff` 的驱动器加一条**相位等**（`INTRO_GUIDE_HANDOFF_CURSOR_PHASE`
    = 29、周期 36，读 `intro.cursor_frames`）—— 与 `intro_guide_turn` 原来那条同一
    套做法：真机的 press 落在它自己那台钟的固定相位上，驱动器得等同一格。**这是这一
    片唯一一处「为了对齐而等」的改动**：两场之间的历史不同（真机在那两段里还停过别
    的帧），端口的模型不可能同时把两场的相位都对上，只能让驱动器等（M902 §6.8 那笔
    「两场的相位约定没有统一过」的账）。
11. 两处场景说明（模块头 + `introm_guide_turn`/`intro_guide_handoff` 的注释）按新
    读数改写。

## 5. 门控读数（最终树）

| 门控 | 读数 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1385 passed / 0 failed / 10 ignored**（基线 1384，多的一条是新单测）| §4 第 8 条 |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** | |
| `visual_oracle.py` 八场（`bedroom` + 七场 intro）| **exit 0，八场全 pass** | `oracle_8scenes.log` / `oracle_8scenes_report.json` |
| `intro_guide_turn`（46 帧）| **46/46 帧 0 px**（`SCENE_EXCLUDE` 那一带去掉了）| 同上 |
| `intro_guide_handoff`（120 帧）| **120/120 帧 0 px**（那两带也去掉了，两颗光标都在门槛里）| 同上 |
| `main_menu_compare.py` | **verdict pass**、`handover.worst_frame_diff = 0`（`rom_x` 1891 / `ours_x` 1889，`offset = -2` —— 与 §2.4 推出的 Δ 一致）| `menu.log` / `menu_report.json` |
| `playthrough_frlg.py` | **13/13 里程碑、467 战、6 白屏**、776 s | `playthrough.log` |
| `content_regression.py` | **37/37 pass** | `content_regression.log` / `content_report.json` |
| `battery.sh` | **全 21 阶段 PASS**：`oracle` 全 **67 场景严格模式 PASS**（631 s）、`playthrough` 同前、其余同基线 | `battery.log`、`battery/oracle/report.json` |

**电池读数**（`battery.log`）：21 阶段全 PASS、总时长 34 分 19 秒 —— `app_tests` /
`data_tests` / `web_check` / `content`（37/37）/ `oracle`（67 场严格模式，631 s）/
`playthrough`（13/13，785 s）/ `boot` / `title` / `menu` / `field_move` / `level_up` /
`dex` / `evolution` / `coverage` / `coverage_calibrate` / `story_text` /
`pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` 全绿，
`blocking` 是报表层。

**67 场景逐场比（与 `docs/regression-m903/oracle_67scenes_report.json` 比）**：
公共场景 67 个，只有 `intro_guide_turn` 与 `intro_guide_handoff` 两场有变 ——
变的只是 `excluded_bands`（那三带去掉了），两场的 `diff_pixels` 与
`diff_pixels_no_exclude` 都是 **0 → 0**；其余 65 场的三项读数逐场一字不差
（`probes/compare_oracle.py`）。

改**前**（同一台机器、同一条命令）：`oracle_pre_fix_8scenes.log` —— 八场也 pass，但那
两场是靠 `SCENE_EXCLUDE` 把那三带 dock 掉的（当时 `intro_guide_turn` 46/46 与
`intro_guide_handoff` 120/120 的 0 px 都不含那两格）。

## 6. 判别性

`probes/revert_probes.py`（每一组都是对**当前树**做一处最小回退，再用 oracle 那两条
驱动器在两场上逐帧比；`--work` 用最终那次 oracle 的目录）：

| 组 | 回退 | `intro_guide_turn` | `intro_guide_handoff` |
|---|---|---|---|
| 基线 | （无）| 0 帧红 | 0 帧红 |
| A | `text_cursor_y2` 常数 17 → 19（旧的相位）| **6 帧红**（各 29 px）| **29 帧红** |
| B | 翻页那 9 帧不冻（少走的那一步没了）| **16 帧红** | **9 帧红** |
| C | 交棒读数 2 → 3（旧的 head start）| **4 帧红** | **18 帧红**（51 px）|
| D | 画的时候不扣那一格（lead 1 → 0）| **4 帧红** | **21 帧红** |
| E | 皮卡丘页载入不重起这台钟 | 0 帧红（这一场没有皮卡丘光标）| **46 帧红**（51 px）|
| F | 去掉 `intro_guide_handoff` 的相位等 | —— | **20 帧红**（见下）|

每一处语义单独退回去都至少红一场 ✓（E 在 `intro_guide_turn` 上本来就不该红 —— 那
一场没有皮卡丘那颗光标，这正是它红的**位置**在 `intro_guide_handoff` 的原因）。
F 那一组让探针自己跑会撞上「锚串找不到」（那一段在探针第一轮里被中断过一次），
它的读数是单独跑的：把驱动器里那三行相位等去掉、重跑一场 oracle，读数
**20 帧红**（f0..f7、f14..f25，51/29 px —— 与修好之前一模一样的形状），见
`oracle_verify_handoff.log` 之前的 `revert_probes.log` 第 781-782 行（那一跑的基线
就是「没 pin」的树）。

> 一个坑：`frlg.ensure_binary` 的「旧不旧」是按 mtime 比的，回退与还原在同一秒里
> 发生就认不出来，第一轮读数全是 0 帧红就是它；脚本现在每组前都让 cargo 按内容
> 判一次（`revert_probes.py` 的 `run()`）。

## 7. 还欠的 / 不确定

1. **主循环为什么停**没有查到（只查到「停了」）：`Task_ControlsGuide_LoadPage` /
   `Task_PikachuIntro_LoadPage1` 那一趟之后，`gMain.keyRepeatCounter` 与精灵的
   `sDelay` 一起冻住、而 `gMain.vblankCounter2` 照走 —— 主循环没转、VBlank 中断
   照来。ROM 那几行（窗口系统的 `CopyWindowToVram`、`FillBgTilemapBufferRect`、
   `BlendPalettes`）里没有能挡住主循环的东西；RC 上 `WaitForVBlank` 只会等一个已经
   会来的标志。**这一片按量到的帧号建模，没有给出机制**。
2. **停的帧数按路径不同**：case 7 是 4 帧、操作说明翻页是 9 帧、皮卡丘页载入前是
   11 帧。端口只把**翻页那 9 帧**（它自己模型里是 `[BAR, LOAD]`）照抄进光标的钟；
   另两处只体现在「载入/交棒的帧号」上（那两处本来就在链的常数里，且都在黑屏里）。
3. **`intro_guide_handoff` 的驱动器现在多一条相位等**（§4 第 10 条）：这是**对齐
   手段**，不是模型 —— 如果哪天把真机那两段里别的停滞也归了因，这条可以撤。
4. **`INTRO_GUIDE_TURN_CURSOR_PHASE` 仍是 16**（`guide_frames` 的相位）：新钟下它
   正好也对（46 帧 0 px），但它现在读的是**另一台钟**的相位 —— 语义上该改成
   `cursor_frames` 那条，只是改它等于同时改驱动器，风险比收益大，留着。
5. **皮卡丘页自己的翻页（`Flip`）那一段**真机的钟没单独量过（窗口里没有它）：
   端口按「与 `pika_frames` 同步」走，`intro_pikachu` 那一场 0 px 说明这一条在
   那一屏上是对的。
6. 光标**画出来**的位置/素材这一片没动（M853 定过的 (225,145)/(221,141) 与
   `down_arrow_3` 素材）。

## 8. 主线收尾复核

这一片的验收（§5 那张表）是作者自己跑的；主线在**冻结的同一棵树**（`game.rs` md5
`34e2e833e1876d8d6e94fc638d234640`、`visual_oracle.py` md5
`020e26612c1c1046769452c7129ab541`）上抽了最关键的几档复跑，读数一致 ——
证据 `verify_mainline_notes.txt` / `verify_oracle_8scenes_report.json`：

| 检查（主线自跑） | 结果 |
|---|---|
| `md5` 两侧 | 与 `game_rs_md5_final.txt` / 报告里的值逐字相同 |
| `cargo test -p firered-app --lib` / `-p firered-data --lib` | **1385 passed / 0 failed / 10 ignored** / **313 passed** |
| `visual_oracle.py`（八场）| **exit 0**；`intro_guide_turn` **46 帧逐帧 0 px**、`intro_guide_handoff` **120 帧逐帧 0 px**（两场的 `excluded_diff_pixels` 都**不存在** = dock 确实去掉了）、其余与 M903 基线同（`intro_gender` 6）|
| `main_menu_compare.py` | **verdict: pass**，`handover` 的 `worst_frame_diff = 0` |
| `SCENE_EXCLUDE` 字典 | 只剩 `battle_typing` / `field_page` / `pallet_outdoor` / `pokecenter` / `summary_flip`（开场那三带没了）|

全量电池（21 阶段 / 34 分 19 秒 / exit 0、oracle 全 67 场景严格模式）是这一片
自己在最终树上跑的（`battery.log`）；主线抽的这三档与它互为独立证据。
