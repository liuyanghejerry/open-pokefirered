# M850 — 冲浪下水那一下 + 瀑布的爬升（顺带量掉 SURF 的黑屏差）

## 缺口

M849 的"还欠的"里剩下的三条：**冲浪 → 下水的反向**（`CreateStopSurfingTask`，端口当时只落了
旗标与精灵）、**`FLDEFF_USE_WATERFALL` 的爬升**（端口还是 M303 的一次性瞬移 + 一句自造的
"Crashing down the wall of water..."），以及量出来的"**页面淡出到场地淡入之间那 ~16 帧**"。

## 一、ROM 的形状

**下水那一下**（`CreateStopSurfingTask` → `Task_StopSurfingInit` → `Task_WaitStopSurfing`，
src/field_player_avatar.c:1573-1640）：

* 触发在**移动输入**那条路上：`CheckForObjectEventCollision` 把"冲浪着、眼前那格
  elevation 3、那格没人"判成 `COLLISION_STOP_SURFING`（:568-576 → `CanStopSurfing`，
  :597-611），于是这一步不是走、是跳；
* 当场做的事：`LockPlayerFieldControls` + `FreezeObjectEvents`、
  `Overworld_ClearSavedMusic` + `Overworld_ChangeMusicToDefault`（**歌先回去**）、清
  `PLAYER_AVATAR_FLAG_SURFING`、抬 `PLAYER_AVATAR_FLAG_ON_FOOT`、`preventStep = TRUE`；
* `Task_StopSurfingInit`：等移动停 → `SetSurfBlob_BobState(BOB_MON_ONLY)`（玩家不再 bob）
  → `GetJumpSpecialWithEffectMovementAction(方向)`——就是 `InitJumpSpecial` +
  `DoJumpSpecialAnim`，和上水那一跳同一支；
* `Task_WaitStopSurfing`：跳停 → 头像换回 `PLAYER_AVATAR_GFX_NORMAL`、面向、
  `preventStep = FALSE`、解锁解冻、**`DestroySprite(fieldEffectSpriteId)`**（水花销毁）、
  `SetHelpContextForMap()`。

跳的长度由 `DoJumpSpecialSpriteMovement` 定（src/event_object_movement.c:9123-9150）：
`duration[] = {0x20, 0x20, 0x40}` → 一格是 **32 帧**，每两帧 `Step1` 走一个像素，弧线表按
半速读（`shifts[] = {1, 1, 2}`），高弧 `sJumpY_High` = -4 → -12 → 0。

**瀑布的爬升**（`FldEff_UseWaterfall` = `Task_UseWaterfall`，src/field_effect.c:1597-1665）：

| 步 | 做什么 |
|---|---|
| `waterfall_0_setup` | `LockPlayerFieldControls` + `preventStep = TRUE` |
| `waterfall_1` | 等移动停 → `FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT)`——**init 那一支**，所以这一拍**没有玩家投掷**（`CreateFieldEffectShowMon` 的 24 帧是别的场地技的） |
| `waterfall_2` | 等放宠那一拍从活动表消失 |
| `waterfall_3` | `GetWalkSlowerMovementAction(DIR_NORTH)`：`UpdateWalkSlowerAnim`（:8959-8973）每两帧一个 `Step1` 像素、`tStepNo > 15` 为止 = **32 帧一格** |
| `waterfall_4` | 等这一步停 → 看**脚下那格**是不是 `MetatileBehavior_IsWaterfall`：是就回 `waterfall_3` 再走一格；不是就 `UnlockPlayerFieldControls` + `preventStep = FALSE`、销毁任务 |

**整条效果里没有一句文字**。对白在脚本那一层：野外的 A 走
`EventScript_Waterfall`（`lockall` + `checkpartymove MOVE_WATERFALL` +
`Text_UseWaterfall`"It's a large waterfall. Would you like to use WATERFALL?"的 YES/NO +
`Text_MonUsedWaterfall`"<mon> used WATERFALL." + `dofieldeffect FLDEFF_USE_WATERFALL`；
没有会 WATERFALL 的宝可梦就跳到 `Text_WallOfWaterCrashingDown`），而队伍页那一行进的是
`FieldCallback_Waterfall`（src/party_menu.c:4112-4115）——一个字都没有。

## 二、量出来的（真机）

**下水那一下**（探针从水上的骑浪状态按住 Up，`stop_surf_a/b` = 37255..37324）：
水花（navy 99 px）在场、红帽顶从 y=69 起到 **57**（最高，+20..+24）再回到 69；落地那一帧
水花消失（99 → 5 px ✓ `DestroySprite`），人站在岸上（红帽 y≈70）✓ 整跳 **32 帧**（与
`duration[0x20]` 对得上 ✓），先前的实现是 16 帧 ✗。

**SURF 链的黑屏**（同一份 capture，从按键 37011 数）：ROM 37020..37040 全黑 = **21 帧**，
37041 起从黑里淡入 16 帧，37057 到满，站着约 7 帧，37102 起放宠窗口擦开。端口的页面淡出
同样在 +9 变黑，但只黑 5 帧就开始淡入 ✗ ——**差的就是这 16 帧，是一段平的黑**（不是缺画面）。

**瀑布**：这一轮**没量到**，见第五节。

## 三、落地

1. **下水那一下**（`game.rs`）：`StopSurf { left, dir, dest }` + `tick_stop_surf()` —— 32 帧
   （`JumpDistance::special_frames()`）、每两帧 `nudge` 一个像素、弧线走 `arc_y_special()`；
   触发在场地输入那条路上（`can_stop_surfing` = 冲浪 + 眼前 elevation 3 + 那格没人），
   跳期间算进 `hopping`，按钮关掉 ✓；起步就 `surfing = false` + `play_map_music()` ✓；
   落地 `player_riding = false` + `surf_blob = None` + `place(dest)` + `on_arrive` ✓；
   跳期间 `surf_blob_bob()` 归 0（`BOB_MON_ONLY` ✓）。
2. **瀑布的爬升**：`WaterfallClimb { step, left, mon }` + `tick_waterfall()` —— 0 = 放宠那一拍
   （顺手把 beat 自己的 `toss` 清成 0，对应 init 那一支），1 = 等它结束，2 = 一格 32 帧
   （`WATERFALL_STEP_FRAMES`）的慢慢走：每两帧一个像素的 nudge，一步走满再
   `place(tx, ty - 1)`（`UpdateWalkSlowerAnim` 的 `ShiftStillObjectEventCoords`）→ 看脚下
   那格还是不是瀑布，是就再来一格、不是就收工解锁 ✓。场地由 `ScriptOverlay::Waterfall`
   锁着（`script_overlay_kind()` = `"waterfall"`）。队伍页那行走
   `MenuAction::WaterfallEffect` → `start_waterfall_climb()`（**无文字**，与原作
   `FieldCallback_Waterfall` 一致 ✓）；野外的 A 那条路把 M303 自造的
   "Crashing down the wall of water..." **删掉**，换成原作的 `<mon> used WATERFALL.`
   （`checkpartymove` 的槽 + `display_name()`）——原作前面还有一句 YES/NO 问句，端口还没做
   （记在第六节）。
3. **SURF 链的两处时钟**：① 黑屏——`SurfFieldEffect.hold`（`SURF_BLACK_HOLD_FRAMES = 16`）
   先把黑坐满再淡入，端口现在也是 21 帧黑 ✓；② 投掷——`wait`（`SURF_SETTLE_FRAMES = 7`）
   + 在 `UseSurfEffect_2` 里**画出**投掷（`draw_field_move_toss`，与放宠那一拍共用），并把
   放宠那一拍的 `toss` 清 0（`UseSurfEffect_3` 起的是 init 那一支）✓ —— 这两条一起把链子
   的长度摆回原作：按键 +7 黑、+30 淡入、+46 起站着、+53 起投掷、+91 窗口 ✓。
4. **顺带修掉两处**：
   * **上水那一跳的长度**：`JumpDistance::special_frames()` = 32（`DoJumpSpecialSprite
     Movement` 的 `duration`），M849 用的是 `Normal.frames()` = 16 ✗ —— 端口的跳只有原作的
     一半，落水早 16 帧；
   * **跳的弧线画反了**：`sJumpY_*` / `arc_y*` 是"负 = 上"，而三处绘制写的是
     `py - jump_z`（负值减法 = 往下）✗ —— 上升被画成下坠（量出来 ROM 的上水跳是 69 → 57，
     端口是 69 → 89）。现在三处（冲浪者、走路玩家、NPC）都改成 `+ jump_z` ✓，跳台、脚本跳、
     上水跳一起受益。

## 四、对照结果

`scripts/field_move_compare.py` 加了 `stop_surf_a/b` 两拍（都算进"效果本体"，报告不设闸门），
并修掉一处会让数字假过的方法问题：相位搜索原来允许把帧数走光（越界的帧被跳过 → 总和 0），
现在**相位必须覆盖整拍**，否则打一行"no phase"。

| 拍 | 相位 | 总 | 最坏一帧 | 备注 |
|---|---|---|---|---|
| 各个受闸门的拍（含 `waterfall_refusal`） | — | **0** | **0** | 逐像素 ✓ |
| `surf_a` | -2 | 98041 | 15226 | M849 时是 466943 / -18 ✓ |
| `surf_b` | -3 | 43516 | 2039 | 水面相位 + 窗口条纹 |
| `surf_c` | -3 | 223468 | 8948 | |
| `surf_d` | +2 | 62940 | 9787 | 主体线（精灵）两侧 60/60 帧 0 像素 ✓ |
| `stop_surf_a` | -9 | 18563 | 6514 | 下水那一下 |
| `stop_surf_b` | -11 | 73468 | 8225 | 落地之后 |

黑屏那一条对上以后，`surf_*` 的相位从 -18/-2/-2/-9 变成 -2/-3/-3/+2 ✓ —— 整条链不再需要
靠相位去凑，`surf_a` 的总差从 **466943 掉到 98041** ✓。

按帧再对一遍链子上的三个点（都以按键为零点，端口整体早 2 帧——页面淡出那 2 帧的旧差）：

| 事件 | ROM | 端口 |
|---|---|---|
| 全黑 | +9..+29（21 帧） | +7..+27（21 帧） |
| 投掷的图 0 起 | +53 | ~+51 |
| 水花精灵出现（跳起） | +158 | +156 |
| 水花那张图换相（`ANIMCMD_FRAME(…, 48)`） | ~+206..+210 | ~+204..+208 |

`field_move_frame_dump` 也一样加了 `stop_surf_a/b`（把 Up 按住 45 帧、松开再拍 25 帧，
与真机的驱动逐帧一致）。

## 五、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1267 passed / 0 failed / 8 ignored**（+1：`the_stop_surfing_hop_lands_the_walker`；`the_surf_effect_plays_the_roms_beats` 也加了对投掷/等待/放宠那一拍不重演投掷的断言） |
| `cargo test -p firered-data --lib` | **311 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m850` | verdict: pass（54 帧全 0） |
| `python3 scripts/content_regression.py` | **37/37**（SURF 那一例原来按 24 帧走到岸上，现在跳是 32 帧，改成 40 帧；并多加一步"落地后再走一格是走路的腿"） |
| `python3 scripts/field_move_compare.py --output /tmp/m850-final` | 受闸门的各拍**逐像素 0**（含 `waterfall_refusal`）；`surf_*` / `stop_surf_*` 报告（见第四节）；`surf_d` 的主体线两侧 60/60 帧 0 像素 |
| `python3 scripts/playthrough_frlg.py` | **13/13**（467 场战斗 / 6 次白屏 / 496.5s） |

## 六、瀑布为什么没量到（如实写）

探针加了一整段洞内驱动（`M848_MODE=cave`）：从研究所门垫 stamp 到
**冰瀑洞入口**（`FourIsland_IcefallCave_Entrance` = group 1 / num 0x6E）的池边 (12,22)
→ 野外的 A 开冲浪问句（"The water is dyed a deep blue… Would you like to SURF?"）→ YES
→ 冲浪到柱子脚下 → A（瀑布问句）→ 整段爬升。试了五轮，卡在**到不了柱脚**：

* 第一轮碰上**野生 GOLBAT**（这张地图是户外的，草地与水面都有遭遇）→ 加了
  `VAR_REPEL_STEP_COUNT`（0x4020）非零 + 队首 100 级（`IsWildLevelAllowedByRepel`）后不
  再遭遇 ✓；
* 之后仍然走不到：按帧数猜的走法（冲浪 8 帧/格）会走到地图东边界或洞口的 warp 上，
  按相机寄存器（`BG2HOFS/BG2VOFS`）读位置又不准（这张图上的值跳来跳去），
  `SaveBlock1.pos` 是**warp 记录**不是玩家位置（stamp 之后一直停在 (16,14)）✗；
* 每组按键的帧都拍下来了（`/tmp/m850-rom2/cave_*`），可以下轮接着查。

**因此瀑布的节拍来自源码**（`UpdateWalkSlowerAnim` = 16 × 1px/2 帧 = 32 帧一格、
`waterfall_4` 的"脚下不是瀑布就停"、`waterfall_1` 走 init 那一支不带投掷），端口的实现由
单测钉住：`waterfall_climbs_with_move` 走完 8 格（(17,21) → (17,13)），相邻两格的帧数全在
31-33 之间，且断言放宠那一拍的 `toss == 0` ✓。**像素对照这一条还欠**（第六节）。

## 七、还欠的

* **瀑布的 ROM 像素对照**：探针的洞内驱动还差一个"读到玩家格子"的可靠办法（下轮可以读
  `gObjectEvents[gPlayerAvatar.objectEventId]` 的 `currentCoords`，或把 `M848_MODE=cave`
  拆成"先走到水面、再按帧数走"两段各自校验）。
* **瀑布的 YES/NO 问句**：野外那条路原作先问"Would you like to use WATERFALL?"，端口直接
  开爬 + 一句 `<mon> used WATERFALL.`；队伍页那条路本来就没有文字 ✓ 与原作一致。
* **跳的弧线相位**：ROM 的精灵在整跳里只走弧线（69 → 57 → 69），端口是"nudge + 相机跟随"
  的合成（`stop_surf_a/b` 的相位 -9/-11 有一部分来自它），上水跳也一样。
* 水面的 tileset 动画相位、水塘右边那个 NPC 的走位（M849 就记着的两条）仍然是 `surf_*`
  残差的大头。
