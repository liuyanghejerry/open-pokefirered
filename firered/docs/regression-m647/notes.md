# M647 — 宝可梦中心的恢复动画（`FLDEFF_POKECENTER_HEAL`）从"跳过"改成真播

端口此前把 `FLDEFF_POKECENTER_HEAL` 当"已处理"（`run_field_effect` 直接收下，
`waitfieldeffect` 是空语句），所以护士流程里只有台词、没有机器上那一串球。本轮按原作
补上：素材、时序、音效、脚本等待。

## 一、原作（src/field_effect.c）

- `FldEff_PokecenterHeal`（:756-769）：`nPokemon = CalculatePlayerPartyCount()`，
  第一颗球锚在 **(93, 36)**、监视器在 **(128, 24)**。
- `PokeballGlowEffect_PlaceBalls`（:907-916）：**每 25 帧放一颗**（`sTimer = 25`，
  第一颗当帧就放），每颗 `PlaySE(SE_BALL)`；放完把 `sTimer = 32` 进下一态。
- `PokeballCoordOffsets`（:891-898）：`(0,0) (6,0) (0,4) (6,4) (0,8) (6,8)` —— 最多
  六颗，2x3 排在机器上。
- 监视器（:1036-1046）：**放球期间不可见**；最后一颗落下后可见并播放 `sAnim_Flicker`
  （帧序 1,2,3,2,1,0，时长 5/5/7/5/5/5，循环 3 次 ⇒ 96 帧），放完就释放。
- `PokeballGlowEffect_TryPlaySe`（:930）：32 帧的节拍之后 `PlayFanfare(MUS_HEAL)`；
  球本身还有四相闪烁（`sPokeballGlowReds/Greens = {16,12,8,0}` 的
  `MultiplyInvertedPaletteRGBComponents`，:934-1000）。
- `PokeballGlowEffect_WaitForSound`（:1013）：等 `IsFanfareTaskInactive` 才结束，
  `waitfieldeffect` 就是等这个任务。

## 二、端口实现

- 素材：`convert.py` 新增 `extract_field_effects` → `assets/field_effects/
  pokecenter.bin`（8x8 球 + 4 帧 32x16 监视器，1056 字节）与 `pokecenter.pal`
  （球自己的调色板，监视器共用）；`field_effects_gen.rs` 发 `POKECENTER_GFX` /
  `POKECENTER_PALETTE`。
- `game.rs`：新 `PokeHeal { frame, placed, total }`（常量 `BALL_EVERY = 25`、
  `BEAT = 32`、`BALL_OFFSETS`、`BALL_ORIGIN = (93,36)`、`MONITOR_AT = (128,24)`）；
  `run_field_effect("FLDEFF_POKECENTER_HEAL")` 启动它（total = 队首数，上限 6）；
  每帧推进：到 25 的倍数就放一颗球 + `SE_BALL`，到 `fanfare_frame()` 时
  `fanfare(MUS_HEAL)`，扇曲放完即结束。
- 绘制：球按 `(93,36)+偏移` 画在世界坐标（跟相机，与其它 field effect 一致）；监视器
  在球放齐后按上表的帧序/时长播一遍（三循环）再消失。
- 脚本：`waitfieldeffect` 改成真的等（新 `ScriptWait::FieldEffect`，效果结束才继续）
  —— 于是 `EventScript_PkmnCenterNurse_TakeAndHealPkmn` 里
  `dofieldeffect → waitfieldeffect → special HealPlayerParty` 的顺序与时长都跟原作。

## 三、验证

- 单测 `the_center_heal_places_balls_then_plays_the_fanfare`：第 1 颗球当帧落、
  第 2 颗在该效果的第 25 帧（不是 26）、2 只怪时扇曲帧 = 25*2+32 = **82**、扇曲在播、
  效果随扇曲结束。
- 既有 `pokecenter_nurse_heals_party` 按新行为改等待（等动画走完再看血量 18/18）——
  这正是本轮行为变化的证据。
- `cargo test -p firered-app` **1118 通过**（+1）。
- oracle 全电池 33 场景：**30 pass + 3 个既有 needs_review**（223 / 371 / 228 px，
  逐像素与上一轮相同）；playthrough **11/11**。

## 四、遗留（本轮未做，记下来）

1. **真机对照驱动：本轮已打通，逐像素比还没做**。驱动（`/tmp/fd/heal5.txt`，可直接
   搬进 `rom_setup_*`）：
   - 从 `viridian.ss1`（维里迪安市 (24,36)）走：`hold UP 96`（台阶把它停在 row 31）→
     `hold LEFT 40`（墙停在 col 22）→ `hold UP 64`（4 格到 row 27）→ `hold RIGHT 400`
     （到地图东缘 col 41）→ `hold LEFT 240`（15 格回到 col 26）→ `hold B 4`（关掉路上
     开的框）→ `hold UP 32`（踩上门垫进门，落点 (7,8)）；屋内 `hold UP 64` 到 (7,4)
     面朝柜台。
   - 之后**要按足够多次 A**：问候语 → YES/NO（YES）→ "Okay, I'll take your POKéMON
     for a few seconds." 这一句还要再按一次才会接 `applymovement` + `dofieldeffect`。
     本轮前两次都停在问句/那句提示上，第三次（连按 16 次 + 每 12 张补按一次）才把
     动画跑起来。
   - 已确认：机器上出现白+红的球像素（机器区白像素 41 → 74），队伍 1 只 ⇒ 1 颗球，
     与 `CalculatePlayerPartyCount` 一致。
   - 真机帧里球的像素团在 x 91..99 / y 33..39 附近（`sOamData_8x8` 的锚点与 `y2`
     未核）。

2. **端口走了同一条路，但一比对就发现更大的问题：宝可梦中心室内没有任何视觉验收**。
   端口侧驱动（`/tmp/fd/heal_ours_f*.png`）：`warp ViridianCity (24,36)` →
   `nav_to(26,27)` → 按上进门（落点 (7,8) ✓）→ `nav_to(7,4)` → 面朝柜台按 A 连到治完
   （帧里能看到 "Your POKéMON are fully healed!"）。与真机的同类帧拿去比，**机器区
   240x96 里 21k px 全差**（近乎每一行每一列都在差），而两帧肉眼看着是同一间屋 ——
   说明端口这间屋子的**调色板/BG 层**与真机不同，只是从来没被 oracle 覆盖过
   （33 个场景里没有宝可梦中心室内）。

   室内底图已经对齐了（M648 的 `pokecenter` 场景 0 px），所以可以回到球本身。

3. **球的锚点对照（本轮做到一半，方法已定）**：拿真机"带球帧"减去 M648 的
   `pokecenter` 基线（同一间屋、无球），再把游走 NPC 的带（16,32,64,80）与对话框
   （y≥112）排掉，得到两簇变化：
   - 球的放置区，约 (90..101, 33..42)——但 `PokeballGlowEffect` 的四相闪烁会**改
     OBJ 调色板**，所以这簇比 8x8 大，里面混着闪光扩散，不能直接当球的墨迹；
   - (116..127, 36..51) 那一簇是**护士**换了帧（`applymovement
     WalkInPlaceFasterLeft` → 她的 sprite 变脸）——端口走的是同一段脚本，应有同款。
   下一次要"干净"地量球的墨迹，应该取**第一颗球落地、闪光开始之前**那几帧（放置段
   前 25 帧内，`sState` 还是 0），那时只有球本身在变；拿到它的 8x8 墨迹后，再对比
   端口 `BALL_ORIGIN` 的 (93,36) 是否要按 OAM 惯例修正。

   **本轮又试了一次、判定"按帧差隔离"这条路走不通**：逐帧连拍 240 帧（每 24 帧补按
   一次 A）后，机器带的差值从 191 px 起**每约 20 帧涨 20 px**（191→211→231→251→
   271→295→317）——这不是"多一颗球"的台阶（一颗球是整块 ~60 px 同时出现），而是
   **四相闪烁在改 OBJ 调色板**：球与护士共用那格调色板，于是每相变化都会顺带改到
   别的精灵，帧差里永远混着调色板效应。
   结论：量球的锚点要靠**读精灵状态**（OAM/`gSprites` 里的 x/y 与 `sState`），而不是
   图像差分。`tools/mgba/` 里已有做过内存读取的探针（如 `dump_mem.lua`），下一次写
   一个读 `sSpriteTemplate_PokeballGlow` 那几个精灵 x/y 的小探针，就能把 `BALL_ORIGIN`
   与 OAM 惯例一次定死。
2. 球的四相闪烁（`MultiplyInvertedPaletteRGBComponents`，把球调色板按
   `{16,12,8,0}` 逐相提亮）还没做——现在球是静态贴图。
3. `HealPlayerParty` 的时机现在对齐了（扇曲结束），但原作的**护士转身两段
   `applymovement`**（左转 → 放球 → 转回）在端口是靠脚本执行的，未逐帧核。
