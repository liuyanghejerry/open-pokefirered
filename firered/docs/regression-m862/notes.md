# M862 — 调色板淡入淡出统一到原作那条"BG/OBJ 两个 bank 交替"的模型

日期：2026-09-21。范围：新增 `crates/firered-app/src/fade.rs`、
`crates/firered-app/src/{lib,battle,game}.rs`、`scripts/dex_registration_compare.py`、
`docs/regression-m862/`（证据）。

## 0. 一句话

把"一帧混一半调色板"做成**一个模型**（`fade::PaletteFade`，照
`UpdateNormalPaletteFade` 一行一行实现）：一帧只混一个 bank（BG / OBJ 交替）、
`y` 在 OBJ 那趟之后才步进、`delayCounter` 只在 BG 那趟 —— 于是同一帧里
**BG 与 OBJ 的系数可以差一格**。图鉴登记的白闪与关闭两段改用它 + 各自按 bank
取色之后，`dex_registration_compare.py` 的**全部帧**都进了门控并且逐帧 **0 px**
（白闪 t=0..16、白保持、页面 39 帧、关闭 c=0..42 —— 包括此前只能"只报"的
白闪淡出与从黑淡入）。单测 **1299 passed / 0 failed**、`cargo test -p firered-data`
**313 passed**，全量 `battery.sh` **19 门控全绿 + `blocking` REPORT，exit 0**（§5）。

## 1. 模型（`crates/firered-app/src/fade.rs`，新）

* `PaletteFade::begin(delay, y, target, color, obj_first)`：`BeginNormalPaletteFade`
  （src/palette.c:151-190）——置好走位并**当场走第一趟**；`deltaY = 2`（负 delay
  并进 delta）。
* `tick()`：一次 `UpdatePaletteFade`（src/palette.c:391-467）——BG 趟查
  `delayCounter`；两趟交替；**只有 OBJ 那趟之后**才 `y ±= deltaY`；y 到 target 后
  再一趟 OBJ 才进 `IsSoftwarePaletteFadeFinishing` 的四次收尾。
* `bg_coeff()` / `obj_coeff()`：**两个 bank 各自"最后一次写进去的"系数** ——
  不是同一个 `y`：`y` 在 OBJ 趟之后就变成下一趟 BG 要用的值了，所以
  "BG 显示值"与"OBJ 显示值"必须分开记（这是本轮第一个坑：拿 `y` 当 BG 的显示值，
  关闭那一段的头两帧就会多混一格）。
* `blend5` / `blend_rgb`：`BlendPalette`（src/blend_palette.c:5-24）的算术
  `c + (((target - c) * coeff) >> 4)`，5 位通道、**算术前移**（朝 −∞ 取整）。
  `blend_toward_white` / `blend_toward_black` / `blend_frame` 都走它。

起步相位（`obj_first`）在 ROM 里是**全局单例** `gPaletteFade.objPaletteToggle`
的当前值，也就是"前面那些淡入淡出把 toggle 落在哪"——端口按每段淡的**实测相位**
固定：白闪 = BG 先（t=0 那一帧 BG 先走，OBJ 下一帧才跟上）、关闭的淡黑 = OBJ 先
（所以页面在 c=0 那帧还是本色、c=1 才暗一档）、两段"淡回来"都 = BG 先。
帧号与读数见 §3。

## 2. 取色（渲染侧按 bank）

`Battle::draw` 里取 `info.bg_coeff()/obj_coeff()` 两个系数，**每一层按自己那个混**：
背景图、消息框（BG0 的框 + 它的文字）走 BG；精灵、两只血条框（`gHealthboxSpriteIds`
是 OBJ）、血条/经验条/"HP"标签/名字与等级的字体、性别符号、我方与对手的 64×64
精灵图、重建那一屏里被捕那只的图，全部走 OBJ。实现走两条窄口子：
`blit_rgba_faded`（带 `mix` 的 blit）与 `blit_element_faded`，加上给
`draw_hp_bar`/`draw_exp_bar` 的 `mix` 参数、以及 `draw_text_small` 的 ink/shadow
在盒子里先混好。**页面**（`draw_dex_registration`）自己是一个 BG 面，所以它的
整体混色用的是 `bg_coeff`（`blend_frame(fb, color, bg_coeff)`）。

## 3. 逐帧数字（`docs/regression-m862/dex_registration.txt`）

```
white_out t=0..16          worst 0 px     ← 此前只能"只报"(4649..22425 px)
white hold t=17..37        pixel-exact
page frames 52..90         39 compared, 0 differ
close c=0..27              pixel-exact    ← 页面淡黑 14 帧 + 纯黑 13 帧
close c=28..42             worst 0 px     ← 此前最差 654 px（重建淡入）
white_run                  21 / 21        ← 此前 21/22
verdict: pass
```

白闪的起点相位差是关键：ROM 的 `UpdatePaletteFade` 在**起淡那一帧就走 BG 趟**，
所以 t=0/1 两帧画面不变、t=2 起 BG 才亮一档；`y` 又在 OBJ 趟之后步进，于是
BG 的显示值是 `0,0,2,2,4,…`、OBJ 的是 `0,0,0,2,2,…`（M861 当时的实测正是这两条）。

### 3.1 白保持那 21 帧："整屏纯白"是不是成立

单测 `the_registration_page_plays_its_beats_over_the_battle`（M861 改写）原来断言
白保持 t=17..37 **整屏纯白**，接上模型后它红了。先判定前提（两边都数过非白像素）：

| 帧 | 真机（39809+t） | 端口 |
|---|---|---|
| t=16 | **6952** 个非白像素 | **6952**（逐个相同） |
| t=17 | **0** | **0** |
| t=18/20/37 | 0 | 0 |

也就是说：**"白保持整屏纯白"这个前提是对的**（M846 记的那 6952 px 是 t=16 那一帧、
也就是白闪自己的最后一格，`dex_registration_compare.py` 现在也把它门控在 0 px）；
t=17 起两边都是纯白。**红的是端口，不是断言**：那条测试的捕获用的是一只**睡着的
RATTATA**（`debug_set_enemy_status(Sleep)`），对手的**状态徽章**（SLP，
`draw_status_badge`）当时**没有接进淡色的 OBJ 半**，于是 (20,30) 起 138 个像素
在保持段仍是原色 —— 判据挂在证据上（真机那 6952 px 与 t=17 的 0 px），改的是
**端口**：`draw_status_badge_faded`（带 `mix`）接上 `obj_mix`，与血条/字体/精灵同一半。

顺带记一句：`dex_registration_compare.py` 抓到的那场战斗**没有状态**（真机捕获里
对手是满血无异常），所以这 138 px 它照不到 —— 是单测把它揪出来的。

那条断言现在写成"整屏纯白，失败时把非白像素列出来"（诊断信息留在 panic 里），
另外两处（`FADE_IN_END - 2` 的混色、`WHITE_OUT` 那一帧的 BG 白）也按模型的事实写了：
`WHITE_OUT` 那一帧 BG 是白、OBJ 还差一格（与真机同），`FADE_IN_END - 2` 是最后一格
真正会动的混色（`BlendPalette` 的算术前移在 y=1 时对 5 位值恒等）。

## 4. 还没收编的站点（如实记）

M862 只把**图鉴那两块屏**接到了新模型上（它们是这一轮的验收项）。其余用"整帧一个
系数"的地方**仍走旧路**，各自的行为**没有变化**（battery 全绿即证）：

* `title.rs` 的 `PaletteFade`（它自己已经实现了交替与 `obj_toggle` 的节拍，
  只是没有把两个 bank 的系数暴露出来）、`move_anim.rs` 与
  `battle_transition.rs` 各自的 `PaletteFade`、`boot.rs` 版权页那一段、
  `game.rs` 场地层的 `apply_palette_fade`（一个 float 斜坡）、M853 文本光标的
  局部补丁与 M854 RESTART 的"两端同时混"。
* 把 `fade::PaletteFade` 换到这些地方**下一轮要逐处重量相位再替换**（它们现在的
  相位是按旧模型校准的：`title_compare` / `main_menu_compare` / `boot_compare` /
  `field_move_compare` 这些门控都盯着它们那一帧）；`fade.rs` 就是那条唯一实现，
  接的时候删掉各自的副本。
* 还有一个脆弱点要一起收：ROM 的 `objPaletteToggle` 是**全局单例**，"这一段淡的
  起始相位"其实是前面所有淡的调用数的结果；端口现在按**每段淡的实测相位**固定
  （`obj_first`，见 §1），没有把"淡与淡之间的 toggle 传递"建成链。要建那条链就得
  把各段淡的调用数（含 `IsSoftwarePaletteFadeFinishing` 那四次收尾）精确重放，
  否则一次偏差会把后面所有段翻相位。

## 5. battery.sh

全量 `bash scripts/battery.sh --out /tmp/m862-battery2 --rom-sav /private/tmp/m851b/rom.sav`
（先 `cargo build -p firered-app --release`；日志 `/tmp/m862-battery2.log`）：
**19 个门控全 PASS + `blocking` REPORT，总时长 22 分 1 秒，`battery exit: 0`**。

```
阶段              结果      耗时  说明
app_tests          PASS      49s  firered-app 单测（基线 1293 passed / 0 failed / 8 ignored）
data_tests         PASS       2s  firered-data 单测（基线 313 passed）
web_check          PASS       1s  firered-web 编译检查
content            PASS      53s  内容回归（37/37）
oracle             PASS     240s  视觉 oracle：全 43 场景，严格模式
playthrough        PASS     523s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      68s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      39s  主菜单对照（no_save 报表层不门控）
field_move         PASS     290s  野外招式对照
level_up           PASS      10s  升级画面对照
dex                PASS      13s  图鉴登记对照
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       1s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 22 分 1 秒
PASS: 全部阶段通过（证据在 /tmp/m862-battery2/）
```

单测读数：`cargo test -p firered-app --lib` **1299 passed / 0 failed / 8 ignored**
（M861 的 1293 基线上加 M862 的 6 条 `fade::tests`）；
`cargo test -p firered-data --lib` **313 passed**。

## 6. 还欠的 / 不确定

* §4 那些站点还没换成新模型（行为未变，但没有统一）。
* `obj_first` 是按每段淡**实测**固定的常数：ROM 里它是全局 toggle 的历史值，
  端口没有把"淡与淡之间的 toggle 传递"建成链（那要按调用数精确重放，脆弱）；
  目前每段淡的相位都有真机帧为证（§3）。
* 重建那一屏（关闭后）里"哪些层回来了"仍是端口自己的取舍（M861 记的
  bg + 被捕那只 + 空文本框），本轮只把它按 bank 混色，没有动层的选择。
