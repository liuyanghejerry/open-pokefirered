# M723 — 野生战斗的开场过渡：按地图选段 + SLICE 本体

端口原来的野生战斗开场是自己发明的一段"两次灰闪 + 渐黑"（33 帧），跟原作无关；
训练家战更是直接切。这一轮把**选择规则**和野生最常见的那个本体接上原作。

## 一、原作是什么

`src/battle_setup.c`：

```
CreateBattleStartTask(GetWildBattleTransition(), 0)          @ :254

sBattleTransitionTable_Wild[TRANSITION_TYPE_NORMAL] = { SLICE,            WHITE_BARS_FADE }
sBattleTransitionTable_Wild[TRANSITION_TYPE_CAVE]   = { CLOCKWISE_WIPE,   GRID_SQUARES }
sBattleTransitionTable_Wild[TRANSITION_TYPE_FLASH]  = { BLUR,             GRID_SQUARES }
sBattleTransitionTable_Wild[TRANSITION_TYPE_WATER]  = { WAVE,             RIPPLE }
sBattleTransitionTable_Trainer[NORMAL]              = { POKEBALLS_TRAIL,  ANGLED_WIPES }   @ :87-101

GetBattleTransitionTypeByMap()                               @ :517-540
    flash level > 0            → FLASH
    站在可冲浪的格子上          → WATER
    MAP_TYPE_UNDERGROUND       → CAVE
    MAP_TYPE_UNDERWATER        → WATER
    其它                        → NORMAL

GetWildBattleTransition()                                    @ :612-620
    若敌方的等级 < 我方队伍等级之**和**（不是平均，:542-559）取第一列，否则第二列
```

`B_TRANSITION_SLICE` 本体（`Slice_Init`/`Slice_Main`/`Task_Slice`，
src/battle_transition.c:2298-2387）：

```
tSpeed = 1 << 8; tAccel = 1
每帧:  tEffectX += tSpeed >> 8           （一开始 1 像素/帧）
       tSpeed  += tAccel                  （封顶 0xFFF）
       tAccel <<= 1                       （封顶 128）
       tEffectX ≥ 240 → Slice_End（FadeScreenBlack，销毁任务，战斗接手）
画面:  奇数行向右滚 tEffectX，偶数行向左滚 tEffectX，各自的窗口只留自己那一段
       ——观众看到的是横条一层层错开、缝隙露出黑底
```

## 二、这一轮做了什么

1. **新数据模块 `firered_data::battle_transition`**：
   - `Transition`（`B_TRANSITION_*` 全套 + `id()`，Mugshot 那几个只被联盟剧情点名）；
   - `Kind` + `kind_for_map(map_type, flash_level, surfing)`（照
     `GetBattleTransitionTypeByMap`，`is_surfable` 复用 battle_bg 里那张表，
     顺手把它 `pub` 了出来）；
   - `wild_transition` / `trainer_transition`（两张表 + 等级和规则）；
   - `SliceState`（`Slice_Init`/`Slice_Main` 的推进规则 + 到屏幕宽度就结束）。
2. **端口**：`encounter_intro` 从 `((String, u8), u32)` 换成 `BattleIntro`
   （待遇敌 + 本图名下的过渡 + 帧计数 + slice 自己的状态）。`pending_encounter`
   落地时按地图状态和等级和选段；`Slice` 走 `SliceState`，到宽度那一帧把画面压黑
   并交棒给战斗；**其余本体暂时仍走旧的灰闪**（记为缺口，每个本体各自是一段
   scanline 特效）。
3. **画面**：`slice_transition(fb, effect_x)` —— 在场景物画完之后、覆盖层之前对
   帧缓冲做逐行平移（奇数行右移、偶数行左移，空出来的那条带填黑），对应原作的
   `HBlankCB_Slice`。端口没有 scanline 硬件，所以是像素后处理，和已有的
   `apply_black_fade` / 洞穴黑暗是同一套路数。
4. **调试状态**：`enc` 现在带 `id` 和 `x`（过渡号与推挤像素），驱动/测试能直接读。

## 三、测试

- data：`the_map_state_picks_the_kind`（闪/冲浪/地下/水下/其它）、
  `the_level_rule_picks_the_first_or_second_body`（野生与训练家两表 + 等级和规则）、
  `the_slice_push_accelerates_and_end_at_the_width`（前几帧每帧 1 像素、tSpeed 与
  accel 的递推、封顶与结束）；
- app：`encounter_intro_plays_the_maps_transition` 改成新契约 —— Route 1 的野生
  遇敌必须是 SLICE（`id == 0x12`），推挤逐帧增长到接近 240（最后一帧跨过宽度、
  同帧建战斗，所以记录里看不到 240 本身），随后战斗建起来。

## 四、电池

- `cargo test -p firered-app --lib`：**1172 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**290 通过**（新增过渡表三条）。
- content regression：**23/23**。
- playthrough：**11/11 pass**，469 战、8 次白屏
  （`/tmp/pt-m723/first-clear-progress.json`）。
- golden trace 未变（两条脚本都不含野生遇敌的过渡帧）。

## 五、还没做的（下一轮候选）

- 其余过渡本体（`WHITE_BARS_FADE`、`CLOCKWISE_WIPE`、`WAVE`、`POKEBALLS_TRAIL`…）
  以及**训练家战**的开场：训练家表选了本体，但端口目前直接切；
- 双打的 `trainerslidein` 训练家立绘；
- 华蓝那三个菜单类 special（`ListMenu` 一族）。
