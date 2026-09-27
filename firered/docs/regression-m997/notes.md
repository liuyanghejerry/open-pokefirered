# M997 — 草丛顶到走路人身前：补上 `UpdateGrassFieldEffectSubpriority` 的第二段

日期：2026-09-27。M996 建的 `field_grass` 逐帧场景（40 帧）当时只能做到判决级通过：
40 帧里最大 106 px，差异像素全是"ROM 侧是草叶色、端口侧是走路人"。根因是 M995 只
移植了 `UpdateGrassFieldEffectSubpriority` 的第一段（`SetObjectSubpriorityByElevation`），
漏掉了它下面那趟把晃动对着走路人重排的遍历。这一片补上它。

## 1. 原作依据与被修的缺口

`UpdateGrassFieldEffectSubpriority`（src/field_effect_helpers.c:1390-1421）两段：

```c
static void UpdateGrassFieldEffectSubpriority(struct Sprite *sprite, u8 z, u8 offset)
{
    SetObjectSubpriorityByElevation(z, sprite, offset);          // 第一段：M995 已移植
    for (i = 0; i < OBJECT_EVENTS_COUNT; i++)                    // 第二段：本片补的
    {
        objectEvent = &gObjectEvents[i];
        if (!objectEvent->active) continue;
        linkedSprite = &gSprites[objectEvent->spriteId];
        xhi = sprite->x + sprite->centerToCornerVecX;
        var = sprite->x - sprite->centerToCornerVecX;
        if (xhi < linkedSprite->x && var > linkedSprite->x)      // 对象精灵的 x 落在晃动的 x 跨度内
        {
            lyhi = linkedSprite->y + linkedSprite->centerToCornerVecY;
            var  = linkedSprite->y;
            ylo  = sprite->y - sprite->centerToCornerVecY;
            yhi  = ylo + linkedSprite->centerToCornerVecY;
            if ((lyhi < yhi || lyhi < ylo) && var > yhi
                && sprite->subpriority <= linkedSprite->subpriority)
            {
                sprite->subpriority = linkedSprite->subpriority + 2;   // 重排：命中即 break
                break;
            }
        }
    }
}
```

调用点是 `UpdateTallGrassFieldEffect` 每帧一次：`z = sprite->data[0]`（生成时记下的
走路人 `previousElevation`），`offset = sprite->animCmdIndex == 0 ? 4 : 0`
（src/field_effect_helpers.c:320-332——那里的注释自己写着 "This variable is misused"）。
对象事件数组按下标遍历，**玩家是 0 号**（`gPlayerAvatar.objectEventId`），所以玩家总是
第一个被比、命中就 `break`——端口因此只需要为玩家回答这个问题（NPC 那一半还表达不
了，见 §5）。

**名次怎么定（本片实测校对的）**：`SetObjectSubpriorityByElevation` 给场上的精灵算

```
y = (sprite->y - sprite->centerToCornerVecY + gSpriteCoordOffsetY + 8) & 0xFF;   // :8414-8422
subpriority = sElevationToSubpriority[elevation] + (16 - (y >> 4)) * 2 + sub;
```

两边用的 `elevation` 是同一个（晃动 `data[0]` 就是走路人的 `previousElevation`），所以
这一项相消；`gSpriteCoordOffsetY` 是相机的像素偏移（`gTotalCameraPixelOffsetY -
sVerticalCameraPan - 8`，src/field_camera.c:526-527），它和精灵自己的世界坐标也相消——
把 `oam_y = sprite->y + y` 那几项代进去，这一趟实际读的是**精灵画出来的 OAM 顶边**：
`(oam_top - 2 * centerToCornerVecY + 8) & 0xFF >> 4`。`SortSprites`（src/sprite.c:
363-437）按 `(oam.priority, subpriority)` 升序排进 `gSpriteOrder`、`AddSpritesToOamBuffer`
按这个顺序填 OAM（src/sprite.c:474-491），而硬件上同 priority 时**OAM 下标小的画在上
（前）面**，所以**值小的在前**。

**真机实测校准**（探针 `/tmp/m997/probe/ranks.lua`，只读；同一个 `route1_grass.ss1`
跑 `field_grass` 的 42 个内容帧）：逐帧读走路人与两个晃动精灵的 `subpriority`
（结构偏移 0x43）与 `oam.y`。用上面那条公式把三者的名次算出来，与 ROM 自己给出的
`subpriority` 排序**逐帧零分歧**（42 帧 × 2 个晃动）。三条判据的实际取值也由此钉死：

* 走路人站在晃动那一格上时 `var > yhi` **不成立**（`walker.py == ry`），所以不重排，
  名次由基础值决定：晃动 `+0/4`、走路人 `+1` ⇒ 同一格时晃动在前（草叶盖在人腿上）；
* 走路人走到那格**下面**（`walker.py > ry`）且 x 跨度仍相交时，重排生效 ⇒ 晃动到人
  **身后**（人盖住草叶，俯视读法上正确）；
* 晃动的**第一条命令**（头十帧）带 `+4`：同一格上时基础值反而是 `4 > 1`，落在走路人
  身后——这正是那 4 点加成的意义（换图那一帧草叶"退到人后面"）。

## 2. 端口改动（`crates/firered-app/src/game.rs`）

* `subpriority_row_term(box_top, center_to_corner_y)`（`:32812`）：上面那条行项，
  `(16 - ((box_top - 2 * ctcv_y + 8) & 0xFF >> 4)) << 1`。
* `rustle_subpriority(r, cam_y)`（`:32833`）：晃动自己的值——`offset = !spawn &&
  frame < GRASS_RUSTLE_FRAMES ? 4 : 0`（出生版从第五条命令起播，吃不到那 4 点）。
* `walker_subpriority(py, cam_y)`（`:32846`）：对象事件精灵的值（`+1`，16x32、
  `centerToCornerVec` (-8,-16) ⇒ 画出来的顶边是 `py - MT`）。
* `walker_hands_rustle_to(r, px, py)`（`:32868`）：照抄那三组判据（x 跨度、
  `(lyhi < yhi || lyhi < ylo) && var > yhi`）。
* `rustle_in_front_of_the_player(r)`（`:32929`）：把两段合起来——先算晃动的基础名次，
  再按"命中且 `<=` 就重排到 `walker + 2`"，最后按"值小在前"回答；值相等时用
  `SortSprites` 的第二关键字（OAM y 小的在前）。
* `draw_grass_rustles(fb, cam_x, cam_y, layer)`（`:32952`）多带一个层参数：`Under`
  的照旧画在 NPC 之后、玩家之前，`Over` 的画在玩家之后（`:77790-77805` 两个调用点）。
* `RustleLayer`（`:191`）与重写后的 `draw_grass_rustles` 文档注释。

**测试**（`cargo test -p firered-app --lib`：**1451 passed / 0 failed / 10 ignored**）：

| 测试 | 钉住的东西 |
|---|---|
| `the_rustle_is_drawn_over_the_walker_standing_in_it`（改；原名 `…_under_…`） | 人站在自己刚晃起来的那格草上时**草叶在前**（差异像素逐点验）；旧测试钉的是错的行为 |
| `the_rustle_goes_behind_a_walker_standing_below_it`（新） | 人走到那格**下面**时重排生效、人盖草叶（逐点验） |
| `the_rustle_carries_the_four_point_offset_on_its_first_command_only`（新） | `+4` 只在第一条命令那头十帧；出生版没有 |
| `the_rustle_ranks_against_the_walker_frame_by_frame`（新） | §1 那份 42 帧校对的复现：三个 tap 里每个晃动逐帧的名次 |

## 3. 逐帧表（修前 / 修后）

`field_grass` 40 帧、`diff_stats` 的逐帧 `diff_pixels`（偏移全部 [0,0]）：

| 帧 | 修前 | 修后 | diff bbox（修后） | | 帧 | 修前 | 修后 | diff bbox（修后） |
|---|---|---|---|---|---|---|---|---|
| f00 | 13 | 13 | 113,80–128,86 | | f20 | 45 | **0** | — |
| f01 | 10 | 10 | 113,79–128,84 | | f21 | 45 | **0** | — |
| f02 | 7 | 7 | 114,79–128,83 | | f22 | 45 | **0** | — |
| f03 | 6 | 6 | 125,79–128,82 | | f23 | 45 | **0** | — |
| f04 | 7 | 7 | 125,78–128,81 | | f24 | 50 | **0** | — |
| f05 | 7 | 7 | 113,77–128,80 | | f25 | 47 | **0** | — |
| f06 | 5 | 5 | 113,77–128,79 | | f26 | 43 | **0** | — |
| f07 | 5 | 5 | 113,76–128,78 | | f27 | 38 | **0** | — |
| f08 | 3 | 3 | 126,75–128,77 | | f28 | 34 | **0** | — |
| f09 | 4 | 21 | 113,73–128,85 | | f29 | 30 | **0** | — |
| f10 | 30 | 7 | 113,70–128,75 | | f30 | 25 | **0** | — |
| f11 | 43 | 10 | 113,69–128,74 | | f31 | 12 | **0** | — |
| f12 | 57 | 12 | 113,68–128,73 | | f32 | 7 | **0** | — |
| f13 | 83 | 22 | 113,67–128,72 | | f33 | 3 | 36 | 116,76–123,87 |
| f14 | 106 | 30 | 113,66–128,71 | | f34 | 42 | **0** | — |
| f15 | 76 | **0** | — | | f35 | 48 | **0** | — |
| f16 | 68 | 2 | 116,81–122,82 | | f36 | 53 | **0** | — |
| f17 | 68 | 2 | 116,81–122,82 | | f37 | 57 | **0** | — |
| f18 | 57 | 4 | 116,81–122,82 | | f38 | 58 | **0** | — |
| f19 | 45 | **0** | — | | f39 | 58 | **0** | — |

合计：修前 **1485 px / 40 帧有差异 / 单帧最大 106 px**；修后 **209 px / 19 帧有
差异 / 单帧最大 36 px**（0.094%，判决线 192 px）。**没有一帧到 0 的差异全部来自
§3 末尾那类 1 px 亚像素残留**。

* **修好的**：所有"走路人盖住草叶"的帧（f15-f23 那一整段 beat + f39）归零
  ——那正是原作那趟遍历的效果（走路人站在草上时草叶在前）。
* **剩下的**：19 帧、每帧 2..36 px（合计 209 px，最大 36 px = 0.094%，判决线 192 px），
  差异像素仍是"ROM 侧是草叶色、端口侧不是"（或反过来），**全部落在晃动那 16x16 框
  的一条像素边上**，与走路人自身的像素无关（走路人、地图、相机逐帧完全一致）。

**剩下这一类的定位（不是名次）**：把 ROM 的晃动 `oam.y` 逐帧读出来（探针
`ranks.lua`）与"该格的屏幕框"对比，**走路中每一帧 ROM 的晃动都比格子框低/高 1 px
（依帧而异），相机停下的那一帧正好落回格子框上**——这是原作把 field effect 的精灵
放在**屏幕坐标**里、再按相机自己的增量搬运（`SetSpritePosToMapCoords` 里的
`gFieldCamera`/`gTotalCameraPixelOffsetY`，src/event_object_movement.c:4976-4994）
留下的**逐精灵亚像素残留**：每只精灵带着它生成那一瞬的相机小数部分。端口没有这套
亚像素账（相机是整数），所以这 1 px 复现不了。我试过两种近似——把 field effect 用
"上一帧的相机"（滞后一帧，模拟"先搬精灵再搬相机"）或"外推一帧的相机"画——**两种都
把误差放大了 3-5 倍**（180/190 px vs 13 px），已全部回退，端口保持与工作层同一台
相机（`prev_cam` 那套机制已删掉）。

## 4. 门控

（mGBA 驱动的三道串行跑；没有跑 `scripts/battery.sh`，那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1451 passed / 0 failed / 10 ignored**（基线 1448 ＋ 3 条新测试与 1 条改写） | — |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** | — |
| 视觉 oracle（全 **71** 场景，严格） | **71/71 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`；`field_grass` **0.0938%（36px）、偏移 [0,0]、判决 pass**（19/40 帧有差异，见 §3） | `/tmp/m997/oracle/report.json` |
| 内容回归 | **37/37 pass** | `/tmp/m997/content/report.json` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑；`battles: 459`、`whiteouts: 8`、`wall_seconds: 1061.4 s` —— 与 M996 的 459/8/1060.5 s 一致，说明端口时序/RNG 未受影响） | `/tmp/m997/playthrough/first-clear-report.json` |
| 电池 21 阶段 | **全部 PASS，40 分 46 秒**（证据 `/tmp/m997/battery/`，日志 `/tmp/m997/battery-run.log`）—— app_tests 1451 passed / 0 failed / 10 ignored（58s）、data_tests 313（2s）、web_check、content 37/37（68s）、oracle **71 场景严格**（717s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，`field_grass` 36px / 0.0938% / 判决 pass）、playthrough 13/13（1060s）、field_move（325s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m997/battery-run.log` |

**证据清单**（都在 `/tmp/m997/`）：

| 路径 | 内容 |
|---|---|
| `oracle/` | 全 71 场景严格模式的 `report.json` + `shots/`（`rom_field_grass_f*.png` / `ours_field_grass_f*.png` 40 对）+ `states/route1_grass.ss1` |
| `content/`、`playthrough/` | 内容回归 37/37；主线通关 13/13 |
| `probe/subprio_probe*.lua` | 找精灵数组（`gSprites` = 0x0202063C，槽 0 = 玩家）与逐帧读 `subpriority`/`oam.y` 的探针 |
| `probe/ranks.lua` + `ranks.log` | **本片的主证据**：42 个内容帧 × （走路人 + 每个晃动）的 `subpriority`、`oam.y`、`spY`、`animCmdIndex` |
| `probe/f00_zoom.png` | f00 的 ROM/端口并排放大图（剩下那类的像素差异肉眼可见在那条边上） |
| `dev_grass.py` | 复用已有 savestate 的单场景加速回路（不必每次重跑 setup） |

## 5. 遗留

* **`field_grass` 仍是判决级门控**（`SEQUENCE_SCENES` 里，`SEQUENCE_EXACT_SCENES` 里
  没有它）：本片把它的差异从"40 帧、最大 106 px"压到"19 帧、最大 36 px"，但没有到
  0 px，按作业单"做不到就逐帧报出来、不要放宽门控"的要求，**没有**把它挪进精确表。
  要收尾得先复现 §3 那条"field effect 的逐精灵亚像素残留"（需要把原作
  `SetSpritePosToMapCoords` 的 `gFieldCamera`/`gTotalCameraPixelOffset` 账搬进端口的
  相机，是一整片；会影响所有 field effect 的落点，不只是草丛）。
* **NPC 那一半的遍历没接**：原作的循环覆盖所有活动对象事件，端口只回答了玩家
  （因为玩家是 0 号、命中即 break，场景里总是玩家先命中）。NPC 的晃动如果被玩家
  的精灵压着，端口现在的层次（NPC → 晃动 → 玩家）与原作可能差一层——需要端口的
  NPC 层也带上 subpriority 排序才谈得上（现在的 NPC 是按模板顺序画的）。
  → **M1001 已收**：`rustle_rank` 照抄整趟遍历（`rustle_walkers` 是"玩家 0 号 + NPC
  按对象事件序"），`RustleLayer` 加了 `BehindNpcs` 一层画在 NPC 块之前，只对"精灵框
  真和晃动那格有像素重叠"的 NPC 生效——真机实测男孩迈步那十帧晃动 `sub=131` 对着他
  的 `128`（晃动在他身后），玩家那一半单独会把这种格子判成 `Under`/`Over`（两者都画
  在 NPC 块之后）。端口仍没给 NPC 层做 subpriority 排序：见
  docs/regression-m1001 §5（"两个走路人同时压在晃动上"没有实测）。
* **`+4` 的最后一帧**：真机实测里晃动的第一条命令是 **9 帧**（生成那一帧的
  `animDelayCounter` 已经被减过一次），端口按 10 帧算，所以每只晃动在换图边界上有
  一帧的图片相位差。这一帧的差异很小（同族图片之间只差几像素），也混在 §3 那 19 帧
  里没有单独分离；要精确对齐得把"生成帧算不算第一帧"的账改用 `animDelayCounter`
  的口径。
* **晃动寿命的口径**：端口把 `enter_map` 落在草上生成的**出生版**晃动（换图/传送
  落在草上的那一支）按 10 帧算，而真机那边这一格往往是上一段走路留下的**步进版**、
  靠 `data[7]` 活到图 0 播完——两者画的都是图 0（"草恢复原样"），所以在场景里看不
  出差别，但如果将来做"落地即晃动"的场景，这个口径要统一。
