# M910（量到并实现，未落地）— Oak 演讲的 NidoranF 现身：球 → 精灵 → 叫声

日期：2026-09-24。**这一片没有落地**：门控立起来了、链整条接上了、`playthrough`
13/13 —— 但 `intro_nidoran` 这一场**还有 32/72 帧残差**（7–537 px），按项目纪律
（红门控不提交）整片回退，成果与发现存档在 `/tmp/m910-attempt/`
（`m910-tracked.diff` = 回退前 5 个改动文件的完整 diff；其余证据同目录）。

## 0. 做出来了什么

* **门控 `intro_nidoran`**（69 → 70，逐帧严格）：真机 savestate 落在 setup 驱动的
  **迭代 31**（`INTRO_NIDORAN_ITER`，量出来的：从 `intro_typing.ss1` 按驱动逐帧
  重放，在 (94,60)-(106,72) 那块 12×12 的红第一次出现在 f639，而驱动的 press 栅格
  是 `f20 + 44k`），窗口 **72 帧**（现身那一帧起）。
* **链整条接上**：`Nidoran` 结构（球建在 (100,66)、`sDelay = 32`、球开、精灵从球
  位置飞向 (96,96)、`sTrigIdx` 每帧 +4 的插值与 `sine/8` 的 `x2/y2`、缩放 12 帧
  +18/256、`tTimer` 的 32/96/58、收回那一段的起手），叫声走 M909 的 sfx 总线；
  **NidoranF 的图端口早就有**（`assets/battle_fronts.bin` 的 `nidoran_f`），
  没有新转资源。
* **真机逐帧读数**（探针 `rom_nidoran_scan.py` + 场景 PNG）：

| 窗口帧 | 真机帧 | 是什么 |
|---|---|---|
| 0 | 639 | 球建在 (100,66)、`sDelay = 32`、精灵摆到球上但 `invisible` |
| 1..31 | 640..670 | 球不动 |
| **32** | **671** | `sDelay == 0`：球开（anim 1）+ 粒子 + 精灵现身 + 同格打印「…is inhabited…」+ `PlayCry` |
| 33..65 | 672..704 | 精灵飞出（`sTrigIdx` 每帧 +4，缩放 12 帧 +18/256）|
| 33→47/48 | | 那条**白**：BG 每 2 帧走 2、OBJ 慢一帧，47/48 全白 |
| **65** | **704** | `sTrigIdx == 128`：精灵落 (96,96)、球 sprite 销毁 |
| 55..71 | 694..710 | `Task_FadeMon_ToNormal` 那条回程 |
| 96 | 735 | `tTimer >= 96` ⇒ 换任务（窗口外）|

* 改后 `playthrough_frlg.py` **13/13（467 战 / 6 白屏）**、单测 1388/0/10、
  `intro_oak` / `intro_gender` / 其余 intro 场全绿。
* 改前判别性读数：f0..f32 端口**连球都没有**，f33..f71 每帧 ≈28,000 px（整屏）。

## 1. 为什么没落地：32/72 帧的残差，两条都查到了根

**残差分布**（`probes/probe_port_only_final.log`）：f0..f32 = **0 px**（球那 33 帧
逐字节相同）、f48..f54 = **0 px**（全白那 8 帧）；**f33..f47** = 7…409 px（精灵
飞出那一段）、**f55..f71** = 43…307 px（回程那一段）。

### 1.1 f55..f71：那条「白」是**图层混合**，不是调色板淡（结构性）

翻原作：`CreateFadeOutTask` / `CreateFadeInTask`（`src/oak_speech.c:2097-2115` /
:2050-2094）干的是

```c
SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT1_BG2 | BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_BG1 | BLDCNT_TGT2_OBJ);
SetGpuReg(REG_OFFSET_BLDALPHA, BLDALPHA_BLEND(0, 16));
taskId2 = CreateTask(Task_SlowFadeOut, 0);   // tBlendTarget1 0→16、tBlendTarget2 16→0
```
—— 是 **BG2（立绘那一层）与 BG1|OBJ 的 BLDALPHA 交叉淡化**（`Task_SlowFadeIn/Out`
按 `tFadeTimer` 每帧走一步），**不是** `gPaletteFade`。端口的 `Nidoran` 用的是两个
`PaletteFade`（往白再回来），所以回程那一段：

* 真机 f55..f71 在立绘/平台那一带的像素仍是 **≈(247,247,247) 的白**（那是 BG1/OBJ
  被淡化之后露出的白底/白闪的尾巴）；
* 端口已经回到正常色（立绘的橙、平台的色），于是每帧 43–307 px 的稀疏残差，
  bbox 落在 (61,16)-(146,111) —— **正是立绘/平台那一带，不是精灵**。

**修法**：把那两趟换成 BLDCNT/BLDALPHA 的**图层系数**模型（端口已经有这套：皮卡丘
翻页的 `eva()`、`objPaletteToggle` 那族），并且 `tBlendTarget` 的步进要按
`Task_SlowFadeIn/Out` 的 `tFadeTimer`（delay = 2）逐帧走。

### 1.2 f33..f47：精灵的仿射缩放采样 + 开球粒子的相位

* 精灵那张 64×64 的缩放：端口现在用 `size = 64 * scale` + `((px + 0.5) / s)` 的浮点
  中心采样；**试过 GBA 那套 8.8 定点反查**（`((PX - 半宽) * 256) / scale + 32`，
  向零截断）—— 中段更差（f41 400→493、f42 286→536），所以浮点中心那版更近，
  但两版都不全绿。**没定论**：要么是采样点还差半格（GBA 的 `>>8` 前后有没有加
  `0x80` 的舍入、以及 `x2/y2` 是加在目的还是源上），要么是缩放值本身差一帧。
* 开球粒子（`AnimateBallOpenParticlesForPokeball` 的 16 个）每个的动画帧相位：
  端口把「相位」与「半径」两件事共用同一个 `age`，真机那两件事的起始格可能差一帧。

## 2. 回退后的状态

* 改动文件全部 `git checkout --` 回退（`game.rs` md5 回到 **`3ba648dd50fe91c2d143b27b2781eb43`**
  = M909 交付态）；回退后 `cargo test -p firered-app --lib` → **1387 passed / 0 failed / 10 ignored**。
* 存档：`/tmp/m910-attempt/m910-tracked.diff`（5 个文件的完整 diff）、
  `notes.md`（本文件）、`probes/`（三个探针）、`oracle_8scenes.log`、`playthrough.log`。

## 3. 下一步（重做时的顺序建议）

1. **先做 §1.1 的图层混合模型**（它是结构性的，做完 f55..f71 应当整段归零）——
   注意它是**立绘/平台那一带**的机制，可能连带影响 `intro_gender` 那一场（性别
   问题也用 `CreateFadeOut/InTask` 换立绘）。
2. 再做 §1.2 的精灵采样与粒子相位（都是逐帧拟合，用 `probes/nidoran_probe.py`
   一轮 40 秒）。
3. 然后才是 `battery.sh` 全量（70 场景）+ 与 M909 的 69 场景逐场比。

> 记账：这一片的链已经把「页面 6 → 7 那一格仍是等最后一次 A」这条（M908 的交棒
> 语义）与「精灵收回后要销毁」两处回归修掉了，重做时**别忘了**这两处 ——
> 留在 `m910-tracked.diff` 里。
