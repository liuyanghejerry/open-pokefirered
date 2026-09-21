# M875 — 招式动画的调色板淡入淡出真正渲染出来（String Shot 上门控）

日期：2026-09-22。范围：`crates/firered-app/src/fade.rs`（原始 RGB555 目标 + 收尾
一拍）、`crates/firered-app/src/move_anim.rs`（`ScriptFade`：选择器 + 掩码 + 两个
bank）、`crates/firered-app/src/battle.rs`（渲染接线 + 反击伤害的血条记账）、
`scripts/visual_oracle.py`（新场景 `battle_move_anim_stringshot`，47 → **48** 场景）、
`scripts/battery.sh` + `docs/TEST_REGRESSION.md`（场景数）、
`docs/regression-m582/lifetime_audit.json`（刷新）、`docs/regression-m875/`（证据）。

起点是 M874 §5/§7：String Shot 的抓帧差 **19087 px，差的全是屏幕亮度** —— 脚本开头
那句 `createsprite gSimplePaletteBlendSpriteTemplate, ANIM_ATTACKER, 5, F_PAL_BG, 2,
0, 9, RGB_BLACK` 在真机把整块场地压暗到 9/16，端口只把它记成 `fx`、不渲染。

## 1. 原作这一步到底是什么

* `gSimplePaletteBlendSpriteTemplate`（battle_anim_normal.c:73-82）的
  `AnimSimplePaletteBlend`（:302-310）：`UnpackSelectedBattlePalettes(args[0])` 把选择器
  展开成 `gPaletteFade_selectedPalettes`，`BeginNormalPaletteFade(mask, args[1] delay,
  args[2] startY, args[3] targetY, args[4] blendColor)`，精灵自己 `invisible = TRUE`，
  回调换成 `_Step`（:343-347）：`!gPaletteFade.active` 那一拍 `DestroyAnimSprite`。
* 选择器（battle_anim_normal.c:320-330 + `GetBattlePalettesMask`
  battle_anim_mons.c:1315-1355）：bit0 `F_PAL_BG` → **BG 调色板 1、2、3（掩码 0xE）**；
  bit1/2 攻击方/目标 → `1 << (battlerId + 16)`（**单打里 0 = 我方、1 = 敌方**，即 OBJ
  调色板 16/17）；bit3/4 搭档位要过 `IsBattlerSpriteVisible`，单打里永不选中；bit5/6
  `F_PAL_ANIM_1/2` → BG 调色板 8/9（battle_anim_mons.c:865-866）。
* **`BeginNormalPaletteFade` 是个单例**（palette.c:151-190）：`gPaletteFade.active` 为真时
  直接 `return FALSE`（不动已有的那次），否则武装 `y = startY`、`targetY`、
  `blendColor`（**RGB555 原值**，不是那三个命名色）、`deltaY = 2`（delay < 0 时
  `2 + (-delay)`），并立刻跑一次 `UpdatePaletteFade()`。`objPaletteToggle` **不重置**，
  所以每次淡入淡出开在哪一半是全 ROM 的相位。走完之后 `gPlttBufferFaded` **保持**
  最后一拍的系数（真机的调色板就停在被混过的值上），直到脚本下一次 Begin 再混回来。
* 收尾：`IsSoftwarePaletteFadeFinishing`（palette.c:757-777）——落地那一拍置
  `softwareFadeFinishing = TRUE`（**计数器还是 0**），之后的调用把 0 数到 4，第 5 拍才
  `active = FALSE`。

## 2. 端口怎么落：`ScriptFade`

`move_anim.rs` 里原来那份"简化版 `PaletteFade`"（只有 `y`、没有两个 bank、没有
选择器/颜色）换成 **M862 的走法 + 脚本自己的两样东西**：

```rust
pub struct ScriptFade {
    walk: crate::fade::PaletteFade,   // M862：一帧一个 bank，y 在 OBJ 拍之后才走
    mask: u32,                        // UnpackSelectedBattlePalettes 的结果
    target5: [i32; 3],                // blendColor 的 5-bit 通道
    pub selector: i32,
}
```

* `fade.rs` 加了 `begin_target5(delay, y, target, target5, obj_first)`：走法本身只用系数，
  颜色由调用方自己带着（`blend_rgb_target(c, target5, coeff)`）；命名色的
  `blend_rgb` 就是它 + `FadeColor::target5()`。
* `begin_script_fade()` 复刻单例语义：**active 时是 no-op**（不是无条件替换——这是
  String Shot 结尾那句"淡回去"以前被吃掉的原因），inactive 时新起一次，并把
  `obj_first` 接在上一次最后一拍留下的那一半上（`PaletteFade::next_is_bg`）。
  一次动画的**第一次** Begin 开在 BG 半边，见 §3。
* 渲染侧（`battle.rs::draw`）按掩码分层取系数：
  | 层 | 命名 | 取法 |
  |---|---|---|
  | 场地背景（terrain） | BG 1-3 | `field_coeff()`（`mask & 0xE`） |
  | 招式特效背景（anim bg 板） | BG 8/9 | `plates_coeff()`（`mask & 0x300`） |
  | 敌方正面图 / 我方背面图 | OBJ 17 / 16 | `battler_coeff(1)` / `battler_coeff(0)` |
  消息框、两个血条盒（及其文字/徽章）与**所有动画精灵**都不在掩码里，颜色照旧——这条
  被真机帧逐像素证明（§4）。系数在走完之后**继续用最后一拍的值**，这正是真机
  `gPlttBufferFaded` 的行为（String Shot 的"一直暗到结尾"）。
* 顺带修掉两处：
  * `fade.rs` 的收尾从 4 拍改成 **5 拍**（`finishing` 从 1 数到 5），与
    `IsSoftwarePaletteFadeFinishing` 的计数器一致；`AnimTask_BlendColorCycle` 那族
    之前也用同一处，所以这条对两边都生效。
  * 反击（recoil）伤害以前只改 HP、不让血条盒"停"住：`Step` 里给**挨自己反击的那一方**
    也 `hp_show.get_or_insert(受伤前的 HP)`，动画结束时两个盒子（先受害者、再攻击方）
    一起追上（`hp_anim` 只有一个槽，两个都变了时攻击方直接跳）。见 §4 的 9 px。

## 3. 真机自己的帧说了什么

`tools/mgba/stinger_probe.lua` 的 `M857_SHOT=<dir>` 会把每一帧都截出来
（`M857_MOVE=81 M857_PP=40 M857_FROM=0 M857_FRAMES=180`），量天空像素
（`docs/regression-m875/rom_field_levels.txt`）：

```
帧 13..16  (222,222,189)  → y = 2       帧 25..28  (123,123,107)  → y = 8
帧 17..20  (189,189,165)  → y = 4       帧 29..    (107,107,90)   → y = 9（一直到结尾）
帧 21..24  (156,156,132)  → y = 6
```

也就是 **BG bank 每 4 拍走 2 个系数**，从脚本第 13 帧起、第 29 帧落到 9/16 —— 与端口
自己的节拍（`a_script_fade_steps_its_bg_bank_every_fourth_call` 单测钉住的
0/2/4/6/8/9 每 4 拍一档）逐帧相同。两个 bank 的相位：真机第 13 帧就出现 2（不是 12 帧、
也不是 14 帧），只有 **obj_first = false（开在 BG 半边）** 给出这个序列；开在 OBJ 半边
会整体早两拍。这也是端口第一次 Begin 的默认（`begin_script_fade` 的 `None` 分支）。

同一个探针还量了另外两条：

* **线球/蛛网**：`M857_TAG=10180`（`ANIM_TAG_WEB_THREAD`）与 `M857_TAG=10179`
  （`ANIM_TAG_STRING`）——第一条线球在脚本第 36 帧、每 3 帧一条（端口同节奏），三条
  蛛网分别在 **130/136/142** 帧生成、活 51 拍（`AnimStringWrap_Step`）。修掉 §2 的收尾
  一拍之后，端口的生成帧**与真机逐帧相同**（在此之前端口整体早一帧——那次淡入以前只
  走 4 拍收尾，正是差的这一帧）。
* 蛛网**每三拍翻一次可见**（`++data[0] == 3`），三条相位相同，所以 138..140 三帧里
  两条都不可见 —— 场景就抓在这一段（§5）。

## 4. 差在哪：0 px 的那一帧，以及那 9 px

M874 的 19087 px 全是亮度：把两边的量化值（`(v>>3)<<3`）逐像素比对，**18789 个差分
像素正好等于"我方值 × 7/16"**（7 = 16 − 9），剩下 298 个是端口多画的蛛网精灵
（289 个）与两处无关的差异；消息框、两个血条盒与文字（共 1 万余像素）**两边完全一致**，
这正是选择器掩码 0xE 的含义——只有 BG 1-3 被混，OBJ 精灵（mon 图、血条盒）都不动。
实现落地后那一帧直接 **0 px**。

余下 9 px 是另一回事，顺带查清楚并修掉：端口在**招式播放期间**把对手血条画成了
18/19（45 px）而真机是满格（48 px）。原因是那次回合里对手没招可出、用了 **Struggle**，
它的**反击**先把对手自己打掉 1 点 HP，但反击这条路径没有 `hp_show` 记账，血条盒就直接
读到了当前的 HP；真机的血条要等"… is hit by recoil!"那一拍才更新。给反击也上
`hp_show.get_or_insert(受伤前)` 之后，帧内显示的是回合开始时的 19/19（满格），动画结束
再把两个盒子一起追上（`hp_anim` 单槽的限制见 §7）。改完 `battle_move_anim_sting`
（同一场战斗、同一批血条盒）仍是 0 px。

## 5. 新场景：`battle_move_anim_stringshot`

照 `battle_move_anim_sting` 的体例：ROM 侧 `set_move 0 81 40` + `hold A 4` +
`wait {127 + frame}`，端口侧同一套 FIGHT/列表/选招推进，然后轮询
`anim["frame"] >= MOVE_ANIM6_FRAME and label == "Move_STRING_SHOT"`。

* `MOVE_ANIM6_FRAME = 138`、`MOVE_ANIM6_PRESS_OFFSET = 127`（探针的
  `first anim-active dump index`）、`MOVE_ANIM6_MOVES = ["STRING_SHOT", "GROWL"]`。
  这一帧在**两条蛛网的闪烁空档**里（§3），所以整屏就是：压暗到 9/16 的场地 + 两只 mon
  + 两个血条盒 + 消息框 —— 没有别的精灵，抓的就是这次调色板淡出本身。
* 结果：`bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,
  battle_move_anim_watergun,battle_move_anim_stringshot` **五张全 0 px**
  （`oracle_5scenes.json`，对比图在 `frames/`）。
* 场景数 47 → **48**：`SCENES`、`scripts/battery.sh:83`、`docs/TEST_REGRESSION.md:75`
  一起改。

## 6. 单测钉住了什么

| 单测 | 钉住的 |
|---|---|
| `fade::a_raw_rgb555_target_mixes_like_the_named_ones` | `blend_rgb_target` 就是 `BlendPalette`：5-bit 通道、算术右移、coeff 0/16 是两端；命名路径 = 原始目标 + `FadeColor::target5()` |
| `fade::begin_target5_carries_the_raw_colour` | 原始 RGB555 目标能带进走法，`begin` 自己吃掉第一拍（BG 半边），`obj_first` 决定下一拍 |
| `move_anim::unpack_selected_palettes_is_the_decomps_bitfield` | `F_PAL_BG` → 0xE；攻击方/目标的位随**脚本里的**攻击方走（16/17 互换）；`F_PAL_ANIM_1/2` → 位 8/9；搭档位恒 0（单打没有搭档）；全选时的并集 |
| `move_anim::a_script_fade_names_its_layers_and_keeps_its_coefficient` | `F_PAL_TARGET` 只动对手那张图（场地/特效板/我方都为 0），走完**系数留着**（原语单例比精灵活得久） |
| `move_anim::a_script_fade_steps_its_bg_bank_every_fourth_call` | delay 2、0→9 的节拍：BG bank 每 4 拍 +2，落点 9；OBJ bank 不领先、最多落后一拍 |
| `move_anim::simple_palette_blend_lives_while_fade_active`（既有） | `FadeBound` 的精灵活到淡出结束那一拍才死（收尾改 5 拍后仍是最初的 15 帧） |
| `move_anim::grass_whistle_runs_its_notes_out`（既有，期望值改） | GRASS_WHISTLE 163 → **180**：结尾那句淡回去（`F_PAL_BG, 4, 4, 0`）以前被单例吞掉、`waitforvisualfinish` 立刻过，现在按原作等它走完 |

`cargo test -p firered-app --lib`：**1331 passed / 0 failed / 10 ignored**
（1326 + 5 条新单测）；`firered-data` **313 passed**。

## 7. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1331 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed** |
| `cargo build -p firered-app --release` | 通过 |
| `visual_oracle.py --scenes bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,battle_move_anim_watergun,battle_move_anim_stringshot` | **五张全 0 px，exit 0**（`oracle_5scenes_final.json`：`strict_ok: true`、`needs_review: []`） |
| `visual_oracle.py`（全 48 场景，严格模式，电池 `oracle` 阶段） | **exit 0**（288 s） |
| `scripts/dex_registration_compare.py`（M862 的图鉴登记，收尾改拍的直接受害人） | **verdict: pass**（white-out/close/rebuild 全 0 px） |
| `python3 scripts/content_regression.py` | **37/37** |
| `bash scripts/battery.sh --out /tmp/m875/battery`（全量，21 阶段） | **全绿**，28 分 32 秒（`battery.log`） |

全量电池汇总（21 个阶段，含 48 场景 oracle、13/13 通关）：

```
阶段              结果      耗时  说明
app_tests          PASS      48s  firered-app 单测（0 failed；日志里 1331 passed / 10 ignored）
data_tests         PASS       2s  firered-data 单测（0 failed；313 passed）
web_check          PASS       4s  firered-web 编译检查
content            PASS      47s  内容回归（37/37）
oracle             PASS     288s  视觉 oracle：全 48 场景，严格模式
playthrough        PASS     841s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      68s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      45s  主菜单对照（no_save 报表层不门控）
field_move         PASS     292s  野外招式对照
level_up           PASS      10s  升级画面对照
dex                PASS      13s  图鉴登记对照
evolution          PASS      22s  进化过场逐帧对照（M864 全场景）
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 28 分 32 秒
PASS: 全部阶段通过（证据在 /tmp/m875/battery/）
```

门控一条没放宽：48 个场景照旧在 `SCENES` 里严格比对（`--strict` 已是默认，`--lax`
没被用过），新场景走的是同一套判定（0 px、`offset=[0,0]`）。

审计表前后（`lifetime_audit_before/after.json`）：

```
$ ./target/release/firered-app --move-anim-lifetime-audit /tmp/m875/lifetime_final.json
wrote lifetime audit: 356 moves, 364 fallback names, 16 model-dominated (>0.5)
$ python3 scripts/blocking_dependencies.py --out docs/regression-m875/blocking_dependencies.md
```

* 兜底名字 **364 → 364**、`model_dominated_gt50` **16 → 16**（`gSimplePaletteBlendSpriteTemplate`
  本来就是已建模的模板，这次改的是它"淡成什么样"，不是它的寿命）。
* **30 条招式的时长变长**（都是结尾那句淡回去现在被等完），例如
  `STRING_SHOT 195 → 220`、`GRASS_WHISTLE 163 → 180`、`PERISH_SONG 211 → 256`、
  `HYPER_BEAM 224 → 277`；其余 326 条不变。
* 阻塞依赖表逐行**内容相同**（脚本层/special 两张表一字未变，只有两个模板的
  `covered_frames` 排名因为上面那 30 条时长换了位置）。

## 8. 还欠的 / 不确定

* **`gComplexPaletteBlendSpriteTemplate` 那一族没动**（`AnimComplexPaletteBlend` 的两段
  式两色来回）：它有自己的 `ComplexBlend` 机器，本轮只保证没碰坏（`FadeBound` 与
  `ComplexBlend` 都还读同一个单例的 `active`）。它的两段往返要落在同一个 `ScriptFade`
  上才算真的建模。
* **双打**：`F_PAL_ATK_PARTNER` / `F_PAL_DEF_PARTNER` 的位端口恒为 0（单打里
  `IsBattlerSpriteVisible` 就是假），端口也没有双打的招式动画。
* **`obj_palette_toggle` 的全局相位**只在这**一次动画内部**串起来（第一次 Begin 钉在
  BG 半边，之后的 Begin 接上一次最后一拍）；战斗里更早的那些淡入淡出（开场、送出球）
  各自钉自己的相位，没有跨动画地串。
* **动画总时长仍比真机短**：`STRING_SHOT` 端口 220 / 真机 225（`anim=1` 从
  24129 到 24353 共 225 帧），差 5 帧在结尾附近；`GRASS_WHISTLE` 180 / 真机 220。
  这两条都不在门控的那一帧上（门控帧在前 1/3），留着以后按帧对齐。
* **`hp_anim` 只有一个槽**：一个回合里攻守两边的血条都要追时，只有受害者的会"爬"，
  攻击方（自己反击受伤）直接跳到新值；真机两条同时爬。
* `gFlashingHitSplat` 的闪（M874 §7 记的）仍未做，与本次无关。
