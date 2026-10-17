# M729 — 训练家战开场的本体：`POKEBALLS_TRAIL`（五个球 + 五条 32 像素横带）

M728 把训练家战的开场时序接上了（灰闪 → 本体 → 压黑），但本体是空的：端口只播
32 帧灰闪就压黑进战斗。这一轮补上 `TRANSITION_TYPE_NORMAL` 行第一列的本体——五个
宝可球横扫画面，把场地按自己的 32 像素横带逐条抹黑。这是早期最常见的训练家战
（1 号道路到华蓝一路上的少年、短裤小子、捕虫少年）看到的那段动画。

## 一、原作是什么

`src/battle_transition.c:1100-1200`：

```
PokeballsTrail_Init    把 BG0 图块前两格换成 sliding_pokeball.bin
                       （tile0 全 0、tile1 全 0xF），清空 BG0 的整张 tilemap，
                       把 sliding_pokeball.pal 装进调色板 15（index 15 = 黑）
PokeballsTrail_Main    5 个球：x = {-16, 256}[side]，y = i*32 + 16，
                       delay = {0, 16, 32, 8, 24}，首球 side = Random() & 1、
                       之后逐球翻转
SpriteCB_...           延迟递减；x ∈ [0, 240] 时按 x>>3 得到球所在 tile 列，
                       列一变就写 4 格高的黑条（SET_TILE(ptr, posY-2, posX, 1)）；
                       x += ±8；x < -15 或 x > 255 时销毁自己
PokeballsTrail_End     等最后一个球消失，然后 FadeScreenBlack()
```

球自己的美术是 32x32 的 `sSlidingPokeball_Gfx`（`sliding_pokeball.png`），
`sSpriteTemplate_Pokeball` 用 `gObjectEventBaseOam_32x32`（OBJ，index 0 透明）、
调色板 `FLDEFF_PAL_TAG_POKEBALL_TRAIL`，并带一条仿射动画：
`AFFINEANIMCMD_FRAME(0, 0, ∓4, 1)`（`sSpriteAffineAnim_Pokeball1/2`，按 side 选），
ROM 自己的 `ApplyAffineAnimFrame` 会把命令左移 8（`src/sprite.c:1298`），也就是
每帧转 `4/256` 圈 —— 球是滚着走的（左右反向）。

### 两条容易看错的细节

- **场地不在 BG0**：`src/field_camera.c:79-81` 只滚 BG1HOFS/BG2HOFS，
  `HBlankCB_Slice` 也是滚 BG1/BG2/BG3。BG0 是过渡自己的图层，清空它不会抹掉场地，
  球留下的黑条才是画面上唯一变黑的东西。
- **球比自己的黑条快一列**：回调先写当前列再移动，所以帧末球在下一列、黑条还停在
  上一列；另外 `x <= DISPLAY_WIDTH` 这条检查让最右边那一列 tile（像素 240..247，
  本就在屏幕外）永远不写。两条都照抄，没有"修正"。

## 二、这一轮做了什么

- `scripts/gen_battle_transitions.py`（新）：从反编译仓库读
  `graphics/battle_transitions/sliding_pokeball.png`，按索引 0 透明写出
  `assets/battle_transitions/sliding_pokeball.bin`（32x32 RGBA，4096 字节）。
- `crates/firered-data/src/battle_transition.rs`：`PokeballsTrailState` /
  `TrailBall` —— Init / Main / 回调三段时钟、五个球各自的位置与延迟、左右交替、
  黑条的列集合（`black: Option<(x0, x1)>`）、每帧 `±4 << 8` 的自转，
  以及 `PokeballsTrail_End` 的"最后一个球消失"判定。
- `crates/firered-app/src/game.rs`：`TrainerIntro` 多一个 `trail`（按选段建，
  首球侧取 `self.play_frames & 1` —— 原作这里是 `Random() & 1`，端口改从游玩时钟取，
  理由见"四之二"）；tick 里本体没走完就不交棒；绘制侧加 `pokeballs_trail`
  （黑条按行涂黑 + `blit_rotated` 把 32x32 的球按自转角最近邻贴上去，index 0 透明）
  ——和 `slice_transition` / `clockwise_wipe` 一样是场地像素的后处理。
- 调试协议：`tintro` 在跑本体时多带 `balls`（五个球的 x），驱动脚本能看着球过屏。

## 三、测试

- data：`the_pokeball_trail_wipes_its_bands_and_ends`（五个球各自 32 像素横带、
  左右交替、68 帧后全消失、首球整条带被抹黑、34 帧 × 4<<8 的自转）；
  `the_trail_balls_blacken_their_bands_as_they_enter`（进屏第一帧才开写、
  每列 8 像素地长、side 1 从右往左写、球比黑条快一列）。
- app：`trainer_battle_intro_plays_the_pokeball_trail`（32 帧灰闪 + 68 帧本体 +
  一帧黑 = 101 帧；首球从左边缘出发、整屏穿过）；
  `the_pokeball_trail_draws_its_bars_and_balls`（后处理本身：带内黑、带外还是场地、
  球心白点在球上）。

## 四、电池

- `cargo test -p firered-app --lib`：**1182 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**297 通过**。
- content regression：**23/23**（`/tmp/cr-m729/report.json`）。
- playthrough：**11/11 pass**，469 战、8 次白屏、448.1s（`/tmp/pt-m729e/`；
  训练家战（含道馆）全程走新的黑幕本体）。
- 抽取器 5 个 `--check` 与 `verify_story_text.py` 与上一轮同（没动数据）。

## 四之二、跑电池时踩到的两件事（都记下来）

### 1. 训练家战多消耗一个随机数会把电池里的战斗流整体平移

第一次跑 playthrough 挂在了 Brock：`PokeballsTrail_Main` 在原作里要 `Random() & 1`
取首球侧，端口如果照着从 `self.rng` 取，**每场训练家战就多消耗一个值**，之后所有
战斗的判定（命中/会心/伤害）全部错位 —— 这一轮的 playthrough 因此在 Pewter 道馆被
Brock 打倒（上一轮是赢的），进而走进了一条平时走不到的路径。端口最终改从
`self.play_frames & 1` 取：可见行为（左右交替、场与场之间换边）一样，而战斗流保持
不变。等端口的随机数换成原作 LCG 之后再考虑照原样消耗。

### 2. 白屏醒来后按 A 会再拉起护士的询问（调试面 + harness 各一处）

顺着上面那条路径查下去，暴露出两个真问题：

- **调试面的模式**：护士的 YES/NO 是 `multichoice`，端口此前把模式报成
  `overworld`，于是 harness 里所有 `mode == "dialog"` 的翻页循环都够不到它，
  只能干等（协议里能看到 `mchoice` 已挂、`mode` 还是 overworld）。现在
  `dialogue.is_some() || multichoice.is_some()` 都算 `dialog`。
- **harness 的翻页**：玩家白屏醒来时就站在柜台那块砖上（`SetWhiteoutRespawnWarpAndHealerNpc`），
  `settle_whiteout` 翻完唤醒场景自己的几页之后再多按 A，就会把护士的常规询问拉起来，
  回答 YES 又治一次、再锁一次场地 —— 走得出去才怪。现在这一支用 B 回答（醒来时队伍
  已经治好了），脚本随后自己收尾。
- 端口的脚本本身没问题：`a_trainer_loss_whiteout_hands_the_field_back` 把"道馆里输给
  Brock → 白屏 → 唤醒语 → 治疗场景 → 醒来后再按 A 找护士"整条路径钉住了（两次白屏
  也覆盖了）。

## 五、还没做的（下一轮候选）

- 行表其余本体：`CAVE` 的 `SHUFFLE` / `BIG_POKEBALL`、`WATER` 的 `SWIRL` /
  `RIPPLE`、`FLASH` 的 `BLUR` / `GRID_SQUARES`，以及 `NORMAL` 第二列的
  `ANGLED_WIPES`（等级不占优时的训练家战会走到它）。
- 野生侧第二列的 `WHITE_BARS_FADE` / `GRID_SQUARES`。
- Elite Four / Champion 的 mugshot（`Transition::Mugshot`）。
- 视觉对照：训练家战开场还没有 oracle 场景（现有 `battle_intro` 是野生 SLICE），
  这一轮依然是"按原作代码 + 帧数"的证据，没有像素对照。


## 2026-10-12 后续修正

上文play_frames奇偶替代为历史实现，现已移除。Live field/battle使用共享原LCG，PokeballsTrail在Main(Init之后)消耗原Random & 1，不能为保持旧battery结果而跳过原draw。260组原Main指令与1300spawn rows对照、Game完整transition与native save-copy证据见../regression-trail-random-rom/README.md及assets/recreation-trail-shared-rng。
