# M366 — 招式动画语义修复：拆除校准 hack，按 decomp 移植真实生命期

日期：2026-09-13。范围：`crates/firered-app/src/move_anim.rs`、
`crates/firered-data/src/move_anims.rs`、`assets/move_anims.json`、
`scripts/move_animation_differential.py`、`tools/mgba/anim_*.lua`。

## 结论

1. **M365 的每招 delay 校准 hack 已拆除**（`move_anim_calibration.json`
   删除，`MoveAnimsDb::calibration()` 删除，`delay` 恢复 decomp 精确数学）。
   该 hack 是把解释器 delay 乘 0.3~3.0 去凑 ROM 帧数，同时把 Layer-1
   自测搞挂（Rust 有校准、Python 复算器没有，PAY_DAY/FIRE_PUNCH 等
   恒差 +7 帧）。
2. **v5r/v6 收敛指标（|delta|<=30 58%）作废**。其 rom_net 来自
   120 张 ×2 帧的像素差分窗口：280 招的 rom_net 全部挤在 89~117
   （PSYCHO_BOOST 这种数秒动画也被记成 39 帧）——测量在窗口尾部
   饱和，校准是在拟合这个垃圾常数。
3. **92% 的计划时长花在"等猜的生命期"上**（356 招 37975 帧里 34763 帧
   是 `waitforvisualfinish`/`end` 轮询帧）。本次把头部阻塞者按 decomp
   逐步移植为参数驱动的步进机，常量猜测只剩长尾 fallback。
4. **真机验证改用游戏自身状态量测**：定位 `gAnimScriptActive`
   （EWRAM `0x02037EE1`，`tools/mgba/anim_window_poll.lua` 的扫描过程见
   `anim_window_poll.txt`/`anim_hood.txt`，邻域字节证实 `0x02037EE2`
   为 `gAnimVisualTaskCount`）。14 招精测 + top50 全量（48/50 量到）：
   **14/14 与 ±45 内（SE 收尾等待未建模，上限 90 帧），其中 9 招 ±10 内；
   top50 中位差 +16**。数据：`anim_len_14moves.txt`、`anim_len_top50.txt`。

## 移植的语义（全部对照 decomp 源码）

- **调色板淡变单例**（palette.c `BeginNormalPaletteFade` /
  `UpdateNormalPaletteFade`）：deltaY=2、delay 每步等待、BG/OBJ 双趟
  步进、5 帧收尾计数。`gSimplePaletteBlendSpriteTemplate` 绑定单例存活；
  `gComplexPaletteBlendSpriteTemplate` 为 delay/numBlends 翻转机；
  `AnimTask_BlendColorCycle*` 按周期驱动单例（末周期归零）。
- **背景淡变**：`Task_FadeToBg` 不进 `gAnimVisualTaskCount` ——
  **不阻塞 `waitforvisualfinish`/`end`**，只有 `waitbgfadeout`（等淡出
  完成，state==2）/`waitbgfadein`（等全程完成，state==0）轮询它。旧模型
  把它当 25 帧阻塞任务（2125+ 轮询帧）是错的。
- **sprite 步进机**（按模板精确匹配，参数 = gBattleAnimArgs）：
  WaitAnimForDuration 家族（FistFoot/Electricity，args[2]+1）、
  StartAnimLinearTranslation 家族（Dirt/Mud/TealAlert/WeatherBallDown，
  args[2]+1）、TranslateSpriteLinear* 家族（FireSpread/SlideMonToOffset
  args[4]+1、SlideMonToOriginalPos args[2]+1）、Lunge/Dip（2×args[0]+2）、
  FlatterConfetti（31）、ParticleBurst（41）、FlashingHitSplat（13）、
  AnimSpriteOnMonPos 家族（动画表时长和：HealingBlueStar 22、Explosion/
  Scratch/ToxicBubble 21、Octazooka 16、Bell 106、OpeningEye 89、
  EclipsingOrb 43）、affine 结束家族（HitSplat 8、IceCrystal/AngerMark 17、
  PoisonBubble 21、LusterPurge/PsychUpSpiral 121、ThinRing 61）。
- **任务步进机**：BlendBattleAnimPal（a1+|a3−a2|×(a1+1)）、
  ScaleMonAndRestore（2×a2+1）、SwayMon（a3×32768/a2）、
  RotateMonSpriteToSide（a0×(a3==2?2:1)+1）、TranslateMonElliptical
  （a3×256/2^min(a4,5)）、BlendMonInAndOut（2×a2×(a3+1)×a4+1）。
- **即时销毁任务**：`AnimTask_SetPsychicBackground`（init 里
  `gAnimVisualTaskCount--`）、`StartSlidingBg`、`IsTargetPlayerSide`、
  `IsContest` —— 不入队、零阻塞。
- **createsprite 操作数布局勘误**（asm/macros/battle_anim_script.inc）：
  `[op, template, anim_battler, subpriority_offset, a0, ...]` —— 三个前导
  参数，ROM 的 flags 字节由宏合并（`ANIMSPRITE_IS_TARGET | subprio`）。
  旧模型的 `flags = arg(1) & 0x80` 永远不成立（side 符号值是 0/1），
  目标侧 sprite 全被锚到攻击者一侧（仅渲染受影响，已修复为按 operand1
  取 side）。argv 索引不变（operand 3 起）。

## 修复后的真机对照（`gAnimScriptActive` 窗口 vs 解释器计划）

14 招精测（`anim_len_14moves.txt`）：

| move | plan | ROM | delta |
|---|---|---|---|
| SCRATCH | 25 | 29 | +4 |
| EMBER | 71 | 69 | −2 |
| GROWL | 75 | 70 | −5 |
| SOLAR_BEAM | 100 | 104 | +4 |
| PSYCHIC | 135 | 140 | +5 |
| SWORDS_DANCE | 56 | 66 | +10 |
| FIRE_PUNCH | 89 | 98 | +9 |
| POUND | 15 | 30 | +15 |
| TACKLE | 23 | 38 | +15 |
| LEECH_SEED | 115 | 140 | +25 |
| ABSORB | 174 | 202 | +28 |
| ICE_PUNCH | 157 | 179 | +22 |
| DIG | 216 | 194 | −22 |
| THUNDERBOLT | 217 | >320（窗口上限） | ? |

top50（48/50 量到，`anim_len_top50.txt`）：中位差 +16，±10 内 11 招、
±30 内 26 招、±45 内 31 招。FIRE_PUNCH 修复前后对照：plan 289→89
（ROM 98）——此前 `gFireSpreadSpriteTemplate` 的 args[4]=176 倒计时被
误读（布局勘误后正确的 args[4]=40，与 ROM 邻域字节的
`gAnimVisualTaskCount` 计数逐段吻合）。

## 残差与已知缺口（按影响排序）

1. **SE 收尾等待未建模**（`Cmd_end` 的 IsSEPlaying ≤90 帧）：全部招式
   带成正偏（+4~+30），audio backend 接线时随 SE 采样长一并解决。
2. **战斗上下文分支**：`choosetwoturnanim`（CURSE 幽灵/普通分支）、
   `AnimTask_GetWeather`、`AnimTask_IsMonInvisible`、
   `GetIsDoomDesireHitTurn` 等依赖对战状态（回合、天气、隐匿状态），
   解释器目前按中立默认走。NIGHTMARE/FAKE_OUT 的负离群源于此。
3. **未移植的复杂机器**（fallback 25 帧导致 plan 偏短，正离群
   +49~+117）：`AnimTask_MetallicShine`（decomp 结构 = 3×32 帧相位）、
   `AnimTask_Minimize`、`AnimTask_Withdraw`、`AnimTask_AcidArmor`、
   `AnimTask_CreateSurfWave`、`gPowderSnowSnowball` 等。下轮按需逐个移植。
4. MIRROR_MOVE/NATURE_POWER 计划帧数 =1 为正确行为（运行时复制
   前一招动画，M365 已挂账）。

## 验证

- `move_animation_differential.py --selftest`：三层全 PASS（Layer-1
  恢复 Rust/Python 逐帧一致——356 招帧数+SFX 完全相同）。
- `cargo test --release`：487+132 全绿（含新增 6 个机器测试：
  blend 单例存活、bg fade 不阻塞/阻塞语义、Lunge 双腿、FistFoot 计数、
  BlendBattleAnimPal 公式、即时任务）。
- `content_regression.py`：6/6 PASS。
- headless 渲染 sanity：`--move-anim EMBER` 71 帧正常产出。

## M367 续：视觉表现层追齐（真实图块渲染）

- **提取管线** `scripts/gen_move_anim_sprites.py`：从 pret 检出解析
  `src/data/battle_anim.h` 的 `gBattleAnimPicTable`（tag 序表）与
  SpriteTemplate（tileTag/oam 尺寸/动画表），图形源用
  `graphics/battle_anims/sprites/*.png`（16 色索引；整图或 `_0/_1` 分片
  皆支持，按 8×8 图块线性重排）。产物：
  `assets/move_anim_gfx.bin`（178 tag、424KB 线性图块）+
  `assets/move_anim_sprites.json`（每模板 OAM 尺寸 + 动画变体帧表）。
  覆盖 312/321 在用模板；缺的 9 个是 tag=0 的无图形工具 sprite
  （blend/mon-move/地形摇动类）。
- **渲染**：`firered-data::move_anim_gfx`（include_bytes/include_str，
  icons.rs 同款）；`battle.rs` 与 `--move-anim` 捕获渲染器共用
  `draw_anim_sprite`——按模板查表取真图块，动画帧按 age 在变体帧表
  上推进（循环表回绕、非循环表钳制末帧），支持 hFlip/vFlip，色 0 透明；
  无表模板回退色点。命中星不再手绘，用 ANIM_TAG_IMPACT 真图。
- **MonMove 位移**：`MoveAnim::mon_sprite_offsets()`——Lunge/Dip 步进机
  现在跟踪 decomp `x2/y2` 位移（`TranslateSpriteLinearById`：vel=args[1]，
  敌方攻击者取负；Dip 按 args[2] 选边），battle.rs 并入 mon 绘制偏移。
  TACKLE 验证：蓝锚点 +16px 冲出、回位，节奏与真机一致。
- **对比图更新**（同目录 compare_*.png）：FIRE_PUNCH t=20 螺旋火、
  t=40 命中星+火、t=60 火焰爆发——右列已是 ROM 提取的真图块；POUND
  的星形命中特效与真机同图。残余差异：ROM 的多精灵散布定位（锚点
  坐标系近似）、affine 旋转/缩放、FistFoot 等多变体模板的变体选择
  （现固定用变体 0）、第一段螺旋门槛仍早约 20 帧（未移植机器挂账）。
