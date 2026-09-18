# M736 — 训练家 CAVE 第二列：`BIG_POKEBALL`（大球淡入 + 抖动 + 圆遮罩）

训练家表里最后一格没做的本体。做完之后**两边八段/十六格全部有本体**，只剩
Elite Four / Champion 那一族自己的 mugshot 场景（`Transition::Mugshot`）。

月见山里"对手等级不占优"的火箭队小卒（比如带着 L5 御三家碰上 L6 的训练家）走的
就是它：一个铺满屏幕的大宝可球从场地里淡出来，抖一抖停住，再从圆里收掉。

## 一、原作是什么

`src/battle_transition.c:905-1000`，`Task_BigPokeball`（`sBigPokeball_Funcs`）：

```
InitPatternWeaveTransition（宏）  bldCnt = TGT1_BG0 | BLEND | TGT2_ALL
                                  bldAlpha = BLDALPHA_BLEND(blend2 = 0, blend1 = 16)
                                  winIn = WIN0 全开；winOut = 0；win0H/win0V 全屏
                                  tAmplitude = 0x4000、tSinIndex = 0、半径还没有
BigPokeball_Init    清空 BG0 的 tilemap、把 32x88 的球（44 块 8x8）拷进 BG0 图块、
                    调色板 15 = sFieldEffectPal_Pokeball（index 0 透明、15 黑）
BigPokeball_SetGfx  用 ROM 自带的 30x20 tilemap 铺满整屏（球之外是 tile 0 = 透明）
PatternWeave_Blend1 blend2 每帧 +1（原作注释自己说这段延时逻辑是坏的、条件恒真），
                    > 15 转下一段；同时 tSinIndex += 12、tAmplitude -= 384
PatternWeave_Blend2 blend1 每两帧 -1，到 0 转下一段；抖动继续收敛
PatternWeave_FinishAppear  抖动收到 0，然后把半径设成 160
PatternWeave_CircularMask  半径按 radiusDelta（每帧 +1，上限 8）收缩，
                    SetCircularMask 把每行窗口写成圆内的弦；半径归零 →
                    FadeScreenBlack + 销毁
```

窗口是"看得见"的那一侧（`winIn = WIN0 全开`、`winOut = 0`），所以球之外先是场地、
最后在黑幕里被圆遮罩吃掉；抖动则是写进 `REG_BG0HOFS` 的**逐行水平偏移**
（`SetSinWave(…, 132, amplitude, 160)` —— 频率 132 高到相邻两行符号相反，
原作注释称这是刻意的）。

## 二、这一轮做了什么

- 资产：`gen_battle_transitions.py` 再加一段 —— `big_pokeball.png`（32x88 索引图）
  → `assets/battle_transitions/big_pokeball.bin`（44 块 8x8 RGBA，走
  `sliding_pokeball.pal`，原作装的就是它）；ROM 的
  `big_pokeball_tilemap.bin`（30x20 条）原样拷进资产。
- data：`BigPokeballState` —— 五段逐字对齐（含 `blend2 > 15`、`blend1` 每两帧一步、
  抖动两次收敛、半径从 160 收到 0），给出 `alpha()`（球/场地各自的系数）、
  `weave()`（相位与幅度）、`radius()`；`big_pokeball_cell/tile` 两个查表助手。
  整段 **72 帧**。
- app：`TrainerIntro` 多一个 `big`；绘制侧 `big_pokeball` —— 按 ROM 的 tilemap 把
  球铺上去、按 `BLDALPHA_BLEND` 的比例与场地混合（球透明的地方就是场地乘自己的
  系数，与硬件一致）、逐行按抖动偏移取样、半径小于整屏时把圆外涂黑。

## 三、测试

- data：`the_big_pokeball_cross_fades_weaves_and_closes_its_circle`（球自己盖住
  224 格、球系数只升场地系数只降、72 帧、结束时 (16, 0)、抖动归零、半径归零）。
- app：`trainer_battle_intro_plays_the_big_pokeball`（月见山 L5 对 L6 → 第二列取
  `BigPokeball`、32+72+1 帧、球从 (0,16) 淡入）；`the_big_pokeball_draws_its_layer`
  （后处理：圆心里是球自己的像素、角落被遮罩成黑）。
- M728 那条"灰闪 + 交棒"的测试改用 Elite Four（`Mugshot` 仍是缺口），
  因为各表的本体现在都做完了。

## 四、电池

- `cargo test -p firered-app --lib`：**1195 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**305 通过**。
- content regression：**23/23**（`/tmp/cr-m736/report.json`）。
- playthrough：**11/11 pass**，582 战、9 白屏、538.8s（`/tmp/pt-m736/`）。
- 抽取器与 `verify_story_text.py` 未受影响（没动数据）。

## 五、还没做的（下一轮候选）

- Elite Four / Champion 的 mugshot（`Transition::Mugshot`：`mugshot_banner` 与
  四天王的背景色板，五个独立场景）。
- 视觉对照：过渡这一族始终没有 oracle 场景，证据是"按原作代码 + 帧数 + 几何"。
