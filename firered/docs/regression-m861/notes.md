# M861 — 图鉴登记页放回战斗之上（关闭那一段照原作走）

日期：2026-09-21。范围：`crates/firered-app/src/{battle,game}.rs`、
`scripts/dex_registration_compare.py`、`docs/regression-m861/`（证据）。

## 0. 一句话

登记页从"捕获结束后交还场地、由场地菜单画"改成**战斗自己的一屏**：`displaydexinfo`
成了战斗脚本里的一步（`Step::DexInfo`），战斗全程不结束 —— 白闪盖在战斗上（底下是
对手血条 + 玩家精灵 + 空消息框），关闭走 `DoClosePokedex` 的淡黑 + `case 2/3/4` 的
清屏 / 重建 / 从黑淡入，`case 5` 之后战斗脚本接着跑到起名问句。**对照全绿**：
`dex_registration_compare.py` PASS（页面 39 帧 0 px、白闪与关闭进了门控），
`cargo test -p firered-app --lib` 1293，`battery.sh` 全量见表。

## 1. 原作形状（`Cmd_displaydexinfo`，src/battle_script_commands.c:9662-9723）

| case | 做什么 |
|---|---|
| 0 | `BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_WHITE)` —— 战斗还在，往白里淡 |
| 1 | 等淡完 → `FreeAllWindowBuffers()` → `DexScreen_RegisterMonToPokedex(species)` |
| 2 | 等登记页任务结束且 `gMain.callback2 == BattleMainCB2` → `CpuFill32(0, VRAM, VRAM_SIZE)` + 换 VBlank |
| 3 | `InitBattleBgsVideo()` + `LoadBattleTextboxAndBackground()` + `gBattle_BG3_X = 256` |
| 4 | `CreateMonPicSprite_HandleDeoxys(species, …, TRUE, 120, 64, …)` + 清 `gPlttBufferFaded` + `BeginNormalPaletteFade(0x1FFFF, 0, 16, 0, RGB_BLACK)` + `ShowBg(0)/ShowBg(3)` |
| 5 | 等淡完 → `gBattlescriptCurrInstr++`（脚本继续） |

脚本里的位置（`BattleScript_SuccessBallThrow`，data/battle_scripts_2.s:73-91）：
"Gotcha!" → "…data was added to the POKéDEX." → **`displaydexinfo`** → 起名问句 →
`givecaughtmon` 那行 → `CaughtPokemonDone`。

## 2. 落地（端口）

* **`battle.rs::Step::DexInfo { species }`**：接在上面那行之后、起名问句之前
  （`caught_new_dex` 为真时）。
* **`battle.rs::DexInfo`**：页面自己的钟（`DexRegistration`）+ 关闭的钟
  （`DIM 14` / `BLACK 13` / `BACK_IN 15`；`black()` 给每帧的黑混合、
  `black_screen()` 给清屏那段、`rebuilt()` 给重建之后）。`Battle::dex_info` 持有它，
  `BattlePhase::Resolving` 里先跑它：`ready()` 之前吞键、之后 A/B 起关闭、
  `CRY_AT` 发叫声；关闭走完才 `script_pos += 1` —— **战斗没被拆掉**。
* **白闪**：`game.rs` 在画完战斗之后跑 `battle::draw_dex_info_overlay`
  （复用 M846 的 `draw_dex_registration`，它把整帧往白混 = 战斗被淡掉）。
  混色公式这一轮换成了原作的 `BlendPalette`（`c + (((target - c) * y) >> 4)`，
  算术前移 = 向 −∞ 取整）：M846 那版带 `+8` 取整，白闪的中段会整片差一档。
* **关闭**：整帧黑（`CpuFill32`）→ **重建** → `blend_toward_black` 从黑淡入。
  重建**只画 ROM 自己的三层**（`InitBattleBgsVideo` + `LoadBattleTextboxAndBackground`
  + `CreateMonPicSprite_HandleDeoxys(…, 120, 64, …)`）：背景（tileset 的头两行 +
  下面铺天空，**不是**地形的草堆）、被捕那只 64×64 的图（**中心**在 (120,64)，
  即左上 (88,32)）、以及空文本框；血条与玩家精灵那时都还没回来。
* **`game.rs`**：捕获结束那条路不再开场地版登记页（`open_dex_entry` 留给仍用它的
  场景/测试）；页面起来那一帧把物种登记进图鉴（`trysetcaughtmondexflags` 在原作里
  就跑在 `displaydexinfo` 之前 —— 见 §3）；起名画面改由场地在战斗交还之后开。
* 顺手两处：被捕之后**不再画对手精灵**（`BattleScript_SuccessBallThrow` 那一刻它已经
  在球里）、**空消息框不画 ▼ 光标**（原作那一帧的框是空的）。

## 3. 根因：交接里那 46 px / 3323 px

交接里怀疑"页面底下现在是战斗"带出来的 —— **不是**。真正的根因是**图鉴登记晚了一帧**：

* 页面第一帧（t=52）在"新那一格"上画一个**精灵球标记**（`DexScreen_CategoryListGfx`
  的 registered 态），而端口那边物种还没进 `dex_caught` → 少了那个 11×11 的球
  = **46 px**，位置正好是精灵图左上（bbox (90,91)-(97,98)）；
* 条目页（t=90）画的是**未捕获**变体（没有球标记、底栏与名牌的态也不同）
  = **3323 px**（几乎整页）。

我原来把登记放在**场地 update** 里，而战斗期间那一段根本不跑 → 页面从头到尾都缺
登记态。改成在**战斗自己的 update 路径上**（`game.rs` 里 `b.dex_info` 一出现就
`dex_catch(species)`）之后：页面 39 帧 **0 px**，白闪/关闭也一起对上了。

## 4. `dex_registration_compare.py` 现在门控什么

（`docs/regression-m861/harness.txt`；ROM 侧抓取窗口本轮加到 `M846_SPAN=155`，
帧号仍是 t0=39810 / page0=39861。）

**门控（逐帧 0 px）**：

| 段 | 帧 | 结果 |
|---|---|---|
| 页面 | t 52..90（39 帧） | **0 px** |
| 白闪起点 | t=0（= 真机 39809，底下是同一场战斗、未混色） | **0 px** |
| 全白保持 | t 17..37（21 帧） | **0 px** |
| 关闭：淡黑 | close 1..14（= 真机 39910..39923） | **0 px** |
| 关闭：清屏 | close 15..27（= 真机 39924..39936） | **0 px** |
| 关闭：锚点帧 | close 0（= 真机 39909，A 按下但页面未动） | **0 px** |

beat 长度（`white_to_page` 15 / `fade_in` 14 / `cursor` 17 / `page_to_zoom` 33 /
`zoom` 5）与缩放左缘 `[11,9,7,5,3,1]` 也都一致；`white_run` 21 vs 22 仍是只报
（ROM 第一帧全白里还留着图鉴屏刚写进窗口的 6952 px 非白）。

**只报不门控（带数字）**：**真空调色板淡入是 BG/OBJ 两个 bank 交替更新的**
（`UpdatePaletteFade`），所以真机**正在淡**的那几帧里两个 bank 的 `y` 不同
（实测：BG `2·floor(k/2)`、OBJ `2·floor((k-1)/2)`），而端口是"把画完的整帧按一个
系数混"（这套模型从 M846 就是这样）——于是：

* 白闪的淡出帧 t=1..16：4649..22425 px（偶数帧只剩精灵那 ~4.6–7.0k px，
  奇数帧连背景也差一档）；
* 关闭的从黑淡入 close 28..42：最差 654 px（重建画面上那颗精灵图，OBJ bank 落后
  一档；背景完全一致）。

**锚点**：真机捕获在 t0+95..99 按住 A，页面在 **t0+100** 才吃下它（前 5 帧画面没动，
`DoClosePokedex` 自己的延迟）；脚本把它写成 `CLOSE_A_AT = 100`，`close 0` 就是
t0+99 那一帧（页面自己的最后一帧），和 M856 的 `NOSAVE_STEP_OFFSET` 一个做法。
端口侧还有一个对齐坑：页面的**淡入最后一帧**与页面自己的颜色只差一个量化档，
分类器会把它读成"页面"，所以端口不是靠分类器、而是靠**自己的钟**取锚
（`FADE_IN_END = 52`），并据此划出"页面压在白里"的那 14 帧。

## 5. 单测

`cargo test -p firered-app --lib`：**1293 passed / 0 failed / 8 ignored**。

* `the_catch_asks_for_a_nickname_in_the_battle`（改写）：页面在问句**之前**、页面
  在**战斗里**（`g.battle.is_some()`）、NO 不开起名画面 / YES 在战斗交还后开。
* `the_registration_page_plays_its_beats_over_the_battle`（改写；原名
  `..._on_the_field`）：页面逐帧（白闪/淡入/光标/条目页/缩放/叫声）+ 关闭三段
  （淡黑、纯黑、重建）+ "**战斗没被拆掉**" + "`case 5` 之后脚本走到起名问句"。
* `dex_registration_frame_dump`（帧 dump，`--ignored`）改成驱一场与真机同形的
  野生 PIDGEY 捕获（Lv6 CHARMANDER 19/22、exp 205、RASH 那套 IV；对手 Lv3、♀、
  满血 —— 血条与性别都按真机帧对齐），并把关闭那 43 帧一起 dump 出来。

## 6. battery.sh

全量 `bash scripts/battery.sh --out /tmp/m861d-battery --rom-sav /private/tmp/m851b/rom.sav`
（日志 `/tmp/m861d-battery.log`）：**19 个门控全 PASS + `blocking` REPORT，总时长 21 分 34 秒，
battery exit 0**。

```
阶段              结果      耗时  说明
app_tests          PASS      46s  firered-app 单测（基线 1293 passed / 0 failed / 8 ignored）
data_tests         PASS       2s  firered-data 单测（基线 313 passed）
web_check          PASS       0s  firered-web 编译检查
content            PASS      39s  内容回归（37/37）
oracle             PASS     240s  视觉 oracle：全 43 场景，严格模式
playthrough        PASS     520s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      68s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      40s  主菜单对照（no_save 报表层不门控）
field_move         PASS     285s  野外招式对照
level_up           PASS       9s  升级画面对照
dex                PASS      13s  图鉴登记对照
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 21 分 34 秒
PASS: 全部阶段通过（证据在 /tmp/m861d-battery/）
```

跑之前修掉的一条红：`m08_route3` 的"抓第二只"在 `catch_partner` → `catch_mon` 里挂 ——
M861 之后**登记页在战斗里面**，而 `trysetcaughtmondexflags`（→ `dex_caught` 计数）跑在
`displaydexinfo` **之前**，`catch_mon` 一看到计数变大就以为战斗结束、去 `wait("control_ready")`
（页面与起名问句还要按键，等不到）。修法：计数变大后**用 A 把战斗内部那几屏翻完**
（登记页吞键到 `case 11`，起名问句按 A = YES），再等场地回来。修完 playthrough
单跑 **13/13、467 场战斗、519.6 s、exit 0**（`/tmp/m861-pt.log`）。

## 7. 还欠的 / 不确定

* **真空调色板交替这件事没有建模**：正在淡的那几帧里，端口是"整帧一个系数"，
  真机是 BG/OBJ 两个 bank 差一档。要逐像素对齐得起两层（精灵像素单独混），
  属独立工程；本轮把数字如实报出来（§4）。
* **重建那一屏的精灵图**（close 28..42 那 654 px）也是同一件事：ROM 的 OBJ bank
  落后一档。
* 关闭后真机把血条与玩家精灵收回去、直到战斗控制器自己重画；端口是把**整场战斗**
  画回来（背景那层已经照抄了），这个"哪些层回来了"的差异只在淡入那 15 帧里可见。
* 白闪那 16 帧的**长度**两侧一致（16 步），但真机每个 bank 一帧隔一帧地更新，
  所以"哪一帧看起来在第几档"两边最多差一档（§4 的数字）。
