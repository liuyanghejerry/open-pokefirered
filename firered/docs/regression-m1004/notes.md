# M1004 — 玩家与 NPC 重叠时谁压谁（绘制名次）

日期：2026-09-28。M1001 §5 留的那条：**玩家与 NPC 互相压谁**。端口此前是"NPC 一整块
按模板顺序画，玩家最后画"（`draw_npcs` → `draw_player`），原作是 `SortSprites`
（src/sprite.c:363-437）按 `(oam.priority, subpriority)` 排一队，名次小的在后画
（= 更靠前）。早期地图里玩家与 NPC 的精灵框会重叠（16x32 的对象站在相邻上下格），
所以这条在早期是**看得见**的。

本片：真机量出规则（四种几何 + 逐像素证据）、把端口的对象那一趟改成原作那一趟排序
（顺带把 M997/M1001 的"三层"模型换成同一个名次），加一张 `field_npc_rank` 逐帧
场景 + 三条单测。

## 1. 原作依据与实测

### 1.0 原作按什么排（读源码 + 真机对数）

```c
// src/sprite.c:363-437
void SortSprites(void) {
    for (i = 1; i < MAX_SPRITES; i++) {
        ...
        while (j > 0
            && ((sprite1Priority > sprite2Priority)
             || (sprite1Priority == sprite2Priority && sprite1Y < sprite2Y))) { swap; j--; ... }
    }
}
// gSpritePriorities[i] = sprite->subpriority | (sprite->oam.priority << 8)   (:363-372)
```

`SortSprites` 是**升序的稳定插入排序**：`gSpriteOrder` 里越靠前的越先被
`AddSpritesToOamBuffer`（:475-493）配上 OAM 条目，同优先级下 **OAM 号小的画在前面**，
所以列表头 = 最前。三条键：

1. `(oam.priority, subpriority)` **小的在前**（priority 在高位，先比它）；
2. 同优先级时 `oam.y` **大的在前**（屏幕更低的那个）；
3. 两者都相等时保持上一次的顺序 —— `gSpriteOrder` 只被 `ResetAllSprites`
   （src/sprite.c:855-864）重置过，所以这一档是**上一帧的相对顺序**（历史相关，见 §1.3）。

对象精灵与场地特效的 `oam.priority` **全是 2**（`gObjectEventBaseOam_16x32/16x16/16x8`，
src/data/object_events/base_oam.h），所以实际只有 subpriority 在排：

```c
// SetObjectSubpriorityByElevation（src/event_object_movement.c:8414-8430）
y = (sprite->y - sprite->centerToCornerVecY + gSpriteCoordOffsetY + 8) & 0xFF;
sprite->subpriority = sElevationToSubpriority[elevation] + ((16 - (y >> 4)) << 1) + subpriority;
```

对象走路人（`ObjectEventUpdateSubpriority` :8424-8430）传 `subpriority = 1`、晃动传
`animCmdIndex == 0 ? 4 : 0`、尘土的 `UpdateJumpImpactEffect`（src/field_effect_helpers.c:
1369-1380）传 0 —— 三者的高度项相同（同一 elevation），**抵消**，于是名次只差在行项与
那个小偏移上。

真机对数（本片的两个探针逐帧读 `gSprites` 的 `subpriority`（结构 +0x43）与硬件 OAM）：
`sub - 端口名次 = 115`（= `sElevationToSubpriority[3]`，src/event_object_movement.c:8364-8366）
**每一帧每一只都成立** —— 女主人、招牌小姐、玩家三只共 200..280 帧（M1001 的男孩那
3000 个采样本来就是同一条）。

### 1.1 实测表：四种几何（真机逐帧）

探针：`/tmp/m1004/probe/mom2.lua`（玩家之家 1F 的女主人，日志 `rom/mom_ranks2.log`、
逐帧 PNG `rom/mom2_shots/`）与 `/tmp/m1004/probe/lady.lua`（Pallet Town 的招牌小姐
——她的左边那格 (4,15) 空着，常磐市的老爷爷给不出这个几何，见 §6；日志
`rom/lady.log`、PNG `rom/lady_shots/`）。两张场景的**相机都停住**（房间比屏幕小，
玩家居中、NPC 跟着相机滑），所以 OAM 的屏幕坐标就是那两格的坐标。

| # | 几何 | 玩家 OAM/sub | NPC OAM/sub | 框重叠 | 谁在前（像素裁决） |
|---|---|---|---|---|---|
| 1 | 玩家在 NPC **正上方**（女主人 (8,4)，玩家 (8,3)） | idx 1、sub 136 | **idx 0、sub 134** | 256 px（16x16） | **NPC 赢 13..15 px、玩家 0..1 px** |
| 2 | 玩家在 NPC **正下方**（玩家 (8,5)） | **idx 0、sub 136** | idx 1、sub 138 | 256 px | **玩家赢 9 px、NPC 0 px**（Pallet 的招牌小姐那一组是 16:0） |
| 3 | 玩家在 NPC **左一格**（招牌小姐 (5,15)，玩家 (4,15)） | idx 2、sub 136 | **idx 1、sub 136** | **0 px**（两块 16 宽的框只有公共边） | 无像素可看 |
| 4 | 玩家在 NPC **右一格**（玩家 (6,15)） | **idx 1、sub 136** | idx 2、sub 136 | **0 px** | 无像素可看（序号与 #3 **相反** ⇒ 那是历史，不是规则，§1.3） |

三行结论：

* **名次由 subpriority 决定**（`oam.priority` 两边都是 2；sub 差 2 = 屏幕差一行）；
* 站位上**相邻上下**（行差 1）时：**屏幕更低的那个在前**（sub 更小），这条与"玩家"还是
  "NPC"无关 —— 玩家在下 ⇒ 玩家压住它的头顶（#2），玩家在上 ⇒ 被它的头顶压住（#1）；
* **左右一格根本不重叠**（两个 16x32 的对象精灵横向只有公共边），所以"谁压谁"在这两
  种几何上**看不出来**；#3/#4 的 OAM 序号甚至互相颠倒（见 §1.3）。

**还有一件 M997 就记过的事**：subpriority 的 y 项吃的是**屏幕**坐标
（`gSpriteCoordOffsetY`），所以同一只 NPC 在不同相机下的 sub 值不同（女主人：玩家在
她上面时 134、在她下面时 138）—— 两两比较时相机抵消（除非跨过 `& 0xFF` 的绕回），
端口照抄这条公式、每帧用当前相机算。

### 1.2 逐像素证据（谁的不透明像素在屏幕上）

口径照 M1001 的 `rustle_vs_npc_pixels`：**只在两边都不透明、且两边颜色不同**的地方
数，再看屏幕上是哪一边的颜色。真机（`mom_ranks2.log` 的 shot 帧 ↔ `mom2_shots/`）：

| 帧 | 几何 | 重叠 | 玩家赢 | NPC 赢 | 同色（不裁决） |
|---|---|---|---|---|---|
| f0118..f0139 | 玩家正上方站着（走进去停下） | 256 | 0..1 | 13..15 | 4..5 |
| f0103..f0117 | **跨进**那一格的过程中 | 16→256 | 0 | 2..13 | 0..4 |
| f0237..f0249 | 玩家正下方站着 | 256 | 9 | 0 | 0 |
| f0188 | 玩家右侧一格站着 | 0 | — | — | — |

（"跨进去"的那一串是框从 1 列长到 16 列的过程，每一帧 NPC 都赢：玩家在她**上面**。）

### 1.3 顺带查明：同一行的并列是**历史**，不是规则

`gSpriteOrder` 只在 `ResetAllSprites` 里被重置成恒等（src/sprite.c:860-863），之后
每帧的 `SortSprites` 是**在上一次的顺序上做稳定插入排序** —— 所以"键完全相同"的一对
精灵，谁在前取决于**上一帧**谁在前。真机抓到两次互相颠倒的例子：

* 招牌小姐那组：玩家在**左**一格时 OAM 号是小姐 1 / 玩家 2（小姐在前）；玩家在**右**
  一格时是玩家 1 / 小姐 2（玩家在前）**——同一对精灵、同一个键**。
* 玩家自己的精灵号是 0（`gSprites` 的 0 号），但他在上面那次排到了 2 号。

这条**在画面上看不见**：两个键相同的精灵必然在同一屏幕行上，而 16 宽的对象精灵横向
只有公共边（#3/#4 的 0 px），所以 §2 里端口用"创建序"（玩家 0、NPC 按对象事件序、
场地特效最后）当并列的兜底，与真机的差别没有像素后果；这一档记录在案是给以后的探针
留个坐标。

### 1.4 顺带查明：腿跨的相位是**精灵动画索引**，不是全局计数器

`SetStepAnimHandleAlternation`（src/event_object_movement.c:4747-4764）按精灵**当前**
的 `animCmdIndex` 选这一腿的两帧（`stepTable->animPos[0] -> [3]`、`[1] -> [2]`），
所以"下一次迈哪条腿"带的是**这只精灵自生成以来的走路历史**。端口的 `walk_parity` 是
每只对象自己的布尔量、换图（`enter_map`）时归零 —— 于是从 savestate 起跑的场景里，
两边的腿可能正好反着。

这条在 `field_npc_rank` 上撞到了：不加处理时，窗口里每段动作的**头七帧**（= 走步 /
转向 beat 的"步"相那八帧）会在玩家与 NPC 重叠的地方差 15..41 px
（`/tmp/m1004/dev2` 的逐帧表），而站立帧全 0 —— 差的正是两条腿（走路人的上半身两帧
一样，只有腿会动）。场景驱动因此多转三次（`left`/`right`/`up`：三次转向 = 奇数个腿跨
事件、朝向还原、位置不动），把端口的相位翻回 savestate 那一条：之后 136 帧逐帧
**0 px**（`/tmp/m1004/dev5`）。这是一条**按场景调**的常量，性质同 `field_grass` 的
`SCENE_GRASS_SETTLE`（§5）。

## 2. 端口改动

### 2.1 从"三层次"回到原作那一趟排序

M997/M1001 把晃动的层次答案落成 `RustleLayer::{BehindNpcs, Under, Over}`：因为端口的
NPC 是一整块（`draw_npcs` 按模板顺序画完再画玩家），给不回"单只精灵的名次"，只能回答
"画在哪一块之前/之后"。M1004 把玩家、NPC、晃动、尘土并进**同一趟名次**
（`FireRedGame::field_sprite_order`），`RustleLayer` 整个删掉 —— 那只 NPC 自己接住的
晃动现在天然落在它身后，别的 NPC 与玩家的相对位置也不用再近似。

都在 `crates/firered-app/src/game.rs`：

| 位置 | 改动 |
|---|---|
| `:174`-`:187`（新） | `enum FieldSprite { Player, Npc(usize), Rustle(usize), Dust }` 取代 `enum RustleLayer` |
| `:33212`（新）`field_sprite_order` | 把玩家（号 0）、在场 NPC（号 1+i）、每只晃动（`rustle_rank`）、尘土（`subpriority_row_term(ty*MT+12-cam_y, -4)`）按 `(subpriority, -box_top, sprite_index)` **升序**排出来 —— 这就是 `SortSprites` 的 `gSpriteOrder`，列表头 = OAM 0 号 = 最前 |
| `:33318`（新）`draw_field_sprites` | 把上面那张表**反着**遍历（端口没有 OAM 硬件，靠覆盖：先画最后的），逐个分派 `draw_player` / `draw_npc(i)` / `draw_rustle(i)` / `draw_dust` |
| `:33276` `draw_rustle` | 由 `draw_grass_rustles(layer)` 改写：只画一只，层次判断整段删掉 |
| `:33590` `draw_npc` | 由 `draw_npcs` 改写：只画一只（隐藏 / 眨眼 off 帧直接 return） |
| `:79278` `draw` 的 Pass 2 | 原来六行（`BehindNpcs` → `draw_npcs` → `draw_dust` → `Under` → `draw_player` → `Over`）换成一行 `self.draw_field_sprites(fb, cam_x, cam_y)` |

`scripts/visual_oracle.py`：

* 新场景 `field_npc_rank`：`SCENE_NPC_RANK_FRAMES = 136`、`SCENE_NPC_RANK_TAPS`（十次
  tap 落在哪一张 shot/capture 上）、`rom_field_npc_rank_scene_lines`（真机驱动）
  + `rom_scene` 的分派 + 端口侧那段驱动（`warp` 到 (10,5)、五个 tap 走进 (9,3)、三条
  原地转向对齐腿跨、窗口里按 `SCENE_NPC_RANK_TAPS` 一次 tap 一张 capture）；
* 挂进 `SCENES`、`SEQUENCE_SCENES`、`SCENE_SEQ_FRAMES`、`SEQUENCE_EXACT_SCENES`
  （§3.1：这条差在 192 px 的判决盲区里，必须逐帧钉）。

名次键与 M997 的模型完全一致（`walker_subpriority` / `rustle_rank` / `subpriority_row_term`
原样复用），所以 M997/M1001/M1002 校过的那些数字（`+4` 窗口、`+2` 的顶、11 帧的第一条
命令、`& 0xFF` 的绕回）一个都没动。

### 2.2 单测

| 测试 | 钉住的东西 |
|---|---|
| `the_player_above_an_npc_is_drawn_behind_it`（新） | 玩家在女主人正上方：名次上 NPC 在前（`drawn_in_front(Player, Npc) == false`）、逐像素断言 NPC 赢 > 0 且玩家 0（真机 f0122 的 136/134 + "13..15 : 0..1"） |
| `the_player_below_an_npc_is_drawn_in_front_of_it`（新） | 正下方：玩家在前、玩家赢 > 0 且 NPC 0（真机 f0242） |
| `the_player_beside_an_npc_shares_no_pixel_and_ranks_by_creation_order`（新） | 左右各一格：两块框的**重叠像素 = 0**、两边的名次**同一个数**、并列落到创建序（真机 #3/#4 + §1.3） |
| `drawn_in_front`（新，测试用） | 由 `field_sprite_order` 回答"a 是否画在 b 前面" |
| `player_vs_npc_pixels`（新，测试用） | 玩家与 NPC 的逐像素裁决（口径同 M1001 的 `rustle_vs_npc_pixels`） |
| `an_npcs_own_step_rustle_goes_behind_it_then_moves_in_front`（M1001，改） | 三层断言换成 `drawn_in_front(Rustle, Npc)`（语义不变：`+4` 窗口内草在人后、窗口外草在人前） |
| `an_npc_below_the_rustle_covers_it_even_with_the_player_on_the_scene`（M1001，改） | 同上；NPC 消失那一支改成断言"他不在这趟名次里" |

## 3. 逐帧账（改前 / 改后）

### 3.1 场景 `field_npc_rank` 抓不抓得住这条

把 `field_sprite_order` 里玩家的名次强行拉到最前（`sub - 1000`，= 改前"NPC 一整块
之后画玩家"的效果）再跑同一条场景：

| 帧 | 改前（玩家永远在最前） | 改后 |
|---|---|---|
| f009..f041（走进她正上方、停住、转向她、再走开） | **2, 5, 9, 11, 14, 15, 15, 15, 15, 26, 26, 26, 18, 18, 18, 18, 18, 18, 22, 22, 22, 15, 15, 15, 15, 15, 15, 19, 15, 10, 8, 6, 2 px** | **0** |
| 其余 103 帧（她在玩家上面、玩家在下面那些） | 0（改前在"玩家在上"那一段错、其余本来就同序） | **0** |

合计：改前 **33 帧非零、最坏 26 px**（`/tmp/m1004/before2/`，日志 `before2.log`）；
改后 **136 帧逐帧 0 px**（`/tmp/m1004/dev5/`）。

**这条 26 px 的差正好落在 0.5% 判决（192 px）的盲区里** —— 所以 `field_npc_rank`
必须进 `SEQUENCE_EXACT_SCENES`（逐帧逐字节），否则场景会"看着过"却什么都没钉住。

（`/tmp/m1004/before/` 那一跑是把玩家推到**最后**画的，那是"玩家在最前面"的**反面**，
数字反而更小 —— 留着当反例：改前的错误方向是"玩家在最前"。）

### 3.2 单测与前后门控

| 门 | 改前 | 改后 |
|---|---|---|
| `cargo test -p firered-app --lib` | 1462 passed / 0 failed / 10 ignored | **1465 passed** / 0 failed / 10 ignored（+3 条 M1004 单测） |
| `cargo test -p firered-data --lib` | 313 passed / 0 failed | **313 passed** / 0 failed |
| `field_grass`（M1002 起逐帧 0 px） | 0 px | **0 px**（40 帧） |
| `field_bump`（M999 起逐帧 0 px） | 0 px | **0 px**（73 帧） |
| `field_npc_rank`（新） | — | **0 px**（136 帧，§3.1） |

## 4. 门控

（四道门，mGBA 驱动的三道**串行**跑；没有跑 `scripts/battery.sh`——那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1465 passed / 0 failed / 10 ignored**（基线 1462 ＋ 3 条新测试） | — |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** | — |
| 视觉 oracle（全 **73** 场景，严格） | **73/73 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**逐张 0 px**（`comparisons` 里 `diff_pixels` 非零的条目为空）。777.8 s（M1003 的 72 场景是 733.1 s，本片多一张 136 帧）；新场景 `field_npc_rank` **0 px / 0.0%、`worst_frame` 0、无排除带** | `/tmp/m1004/oracle/report.json`、`/tmp/m1004/oracle.log` |
| 内容回归 | **37/37 pass**（`results` 全 `status: pass`） | `/tmp/m1004/content/report.json`、`/tmp/m1004/content.log` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑；`battles: 459`、`whiteouts: 8`、`wall_seconds: 1058.6 s` —— 与 M1003 的 459/8/1055.9 s 一致，说明端口时序/RNG 未受影响） | `/tmp/m1004/playthrough/first-clear-report.json`、`/tmp/m1004/playthrough.log` |
| 电池 21 阶段（提交前那一轮） | **全部 PASS，40 分 42 秒**（证据 `/tmp/m1004/battery/`，日志 `/tmp/m1004/battery-run.log`）—— app_tests 1465 passed / 0 failed / 10 ignored（47s）、data_tests 313（2s）、web_check、content 37/37（51s）、oracle **73 场景严格**（755s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，**非零场景为空**）、playthrough 13/13（1060s，459 战 / 8 白屏）、field_move（316s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控。顺带同步了 `scripts/battery.sh` 的 oracle 说明（72→73）与 `docs/TEST_REGRESSION.md` 的 oracle 行/app_tests 数字（1456→1465） | `/tmp/m1004/battery-run.log` |

## 5. 遗留

* **并列那一档（同一行、同一个键）端口用创建序兜底**（§1.3）：真机是上一帧的顺序。
  两个键相同的精灵横向不共享像素（16 宽的对象精灵），所以这条现在没有像素后果；
  但**如果有 32 宽的对象精灵**（自行车、冲浪板）或者以后加了"影子/反射"这类附着
  精灵，这条要重新量。
* **腿跨（`SetStepAnimHandleAlternation`）在场景之间要凑一次相位**：原作的腿跨线索是
  精灵自己的 `animCmdIndex`（:4747-4764），它带着 savestate 之前整段走路历史的相位；
  端口 `enter_map` 会把 `walk_parity` 归零。`field_npc_rank` 的场景驱动因此多转了三下
  （见 §4 的说明）——这是一条**按场景调**的常量，和 `field_grass` 的 `SCENE_GRASS_SETTLE`
  同一类。哪天端口的腿跨模型改成"从精灵动画索引推"就不需要它了。
* **这一趟排序没有把"亚像素与跳跃"算进名次**：M997 起 `walker_subpriority` 吃的是走路
  人的**格子** py（`actor.py().round()`），而原作的 sub 是每帧从精灵的**连续**位置
  （含 `y2` 的跳跃位移）算的。水平/垂直的走步里两边的**行项**只在跨 16px 边界时才会
  差，本片没有量到差帧（`field_grass`/`field_npc_rank` 都是 0 px），但这条仍是模型上
  的近似（M997 §5 记过）；`draw_actor` 画 NPC 时加的 `npc.jump_z` 同样没有进名次。
* **尘土的名次用的是端口自己画的那个框**：`FldEff_Dust` 的精灵中心在
  `SetSpritePosToOffsetMapCoords(..., 8, 12)`、c2c 是 (-8,-4)，框顶应是 `ty*MT + 8`；
  端口 `draw_dust` 画在 `ty*MT + 12`（M810 起如此）。M1004 只按端口自己的框排名次
  （保证"玩家压住尘土"这条老行为不变），没有去动那个 4px；要动它得先有一张能看见
  尘土的场景（现在没有）。
* **`oam.priority` 被当成常数 2**：本片量到的走路人（elevation 3）都是 2，但原作按
  elevation 给优先级 —— `sElevationToPriority`（src/event_object_movement.c:8368-8370）
  对 elevation 4/6/8/…/12 给的是 **1**（"在玩家精灵之上"，同文件的
  `sElevationToSubspriteTableNum` 注释），`UpdateObjectEventElevationAndPriority`
  （:8378-8390）每帧写进 `sprite->oam.priority`。端口现在不区分，等于把这些对象按
  subpriority 排 —— 桥面/高台那类对象一旦和玩家重叠就会露出来。现在没有场景盖到
  （73 张全 0 px），记在这里。
* **NPC 的精灵号模型**：端口按 `self.npcs` 的顺序给号，原作是 `CreateSprite` 的创建序
  （懒惰生成，见 `TrySpawnObjectEvents` src/event_object_movement.c:1790-1820）——同一
  地图里先后生成的 NPC 得到的号可能不按模板序。同样只在并列那一档有影响（§1.3）。
* **玩家的 OAM 号是 0** 是实测（`mom_ranks2.log` 每帧 `player idx=0` 与
  `lady.log` 的例外都在案），端口把它写成"创建序 0"；`warp_anim` 藏玩家那一支照旧。

## 6. 证据清单（都在 `/tmp/m1004/`）

| 路径 | 内容 |
|---|---|
| `probe/discover.lua`、`oe_raw.lua`、`mapheader.lua`、`templates.lua` | 找场地：savestate 里的对象事件、`gMapHeader` 的地图模板（FRLG 的 `MapHeader` 布局：events 在 +0x04、`ObjectEventTemplate` 0x18 字节） |
| `probe/viridian_npc.lua` | 查明**常磐市的 9 个对象事件在该 savestate 里一个都没生成**：`TrySpawnObjectEvents` 只在对象进入视野 ±2 格时才 `TrySpawnObjectEventTemplate`（src/event_object_movement.c:1790-1820），玩家在南口 ⇒ 城里的 NPC 都还没生成（所以"常磐市没人"是正常的，不是数据错） |
| `probe/mom2.lua` + `rom/mom_ranks2.log` + `rom/mom2_shots/` | **主探针**：玩家之家 1F 的女主人，280 帧逐帧（对象事件、精灵 OAM/sub/pri/tile/hflip、8 个 tile 的 VRAM、调色板、硬件 OAM）+ 每帧 PNG |
| `probe/lady.lua` + `rom/lady.log` + `rom/lady_shots/` | Pallet Town 的招牌小姐（左/下/右三种几何 + 中轴的对齐） |
| `probe/oldman.lua` + `rom/oldman.log` | 常磐市的老爷爷——**走到 (22,11) 被一次性触发（`ViridianCity_EventScript_RoadBlocked`）挡住**，没走成；记录在案（这条路线要先把那段剧情过掉） |
| `analyze.py`、`analyze2.py` | 把探针日志变成名次表 + 逐像素裁决（PIL，纯数字，没有看图） |
| `dev3_run.py`、`dev3/` | 把 oracle 自己的 `field_npc_rank` 磁带（`rom_field_npc_rank_scene_lines` 现生成）在真机上重放，逐帧 dump 两个走路人的（cur/face/OAM/sub/tile/anim/cmd/x2/y2） |
| `port_frames.py`、`dev3/port_frames.log` | 端口同一驱动的逐帧（x,y,dir,NPC） |
| `dev1/`..`dev5/` + `dev*.log` | 场景的逐次 dev（改前 / 加相位翻转前后 的逐帧表；`dev5` 是最终那次，136 帧 0 px） |
| `before2/` + `before2.log` | §3.1 的"改前"那一跑：把玩家的名次强行拉到最前（`sub - 1000`）后同一条场景的逐帧表 —— f009..f041 非零、最坏 26 px |
| `before/` + `before.log` | 反例（把玩家推到**最后**画），说明"改前"的错误方向是"玩家在最前" |
| `oracle/` + `oracle.log` | §4 的全 73 场景严格跑（777.8 s） |
| `content/` + `content.log`、`playthrough/` + `playthrough.log` | §4 的另两道门控 |
