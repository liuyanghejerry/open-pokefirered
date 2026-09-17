# M649 — 恢复动画的时序纠正 + 球的四相闪烁（真机逐帧核对）

M647 把 `FLDEFF_POKECENTER_HEAL` 从"跳过"改成真播时，时序是从原作源码"读"出来的，
这一轮把它按真机的**逐帧证据**重做了一遍：调色板相位、球的墨迹、监视器的窗口。
结论：M647 有三处偏差（一处 25 帧、一处 4 像素、一处 32 帧），都已修复。

## 一、先纠正 M647 的三处偏差

1. **32 帧的节拍是从"最后一颗球"起算，不是"全部球打完再等 25+32"。**
   `PokeballGlowEffect_PlaceBalls` 在放最后一颗球的**同一帧**就把 `sTimer` 写成 32
   （:911，覆盖掉刚用完的 25），所以扇曲在 `t = 25*(n-1) + 32`。M647 写成了
   `25*n + 32`，每局多等 25 帧（约 0.4 秒）。2 只怪：**82 → 57**。
2. **球的锚点：精灵坐标是"中心"，而且这两只精灵根本不跟相机。** 引擎画精灵时
   `oam.x = sprite->x + centerToCornerVecX`（src/sprite.c:339-355），8x8 的
   `centerToCornerVec` 是 (-4,-4)（:141-161），所以 `(93,36)` 是 8x8 球的中心，
   左上角在 **(89,32)**；监视器（32x16，`centerToCornerVec` (-16,-8)）同理：
   **(128,24) → (112,16)**。
   更要紧的是那个 `coordOffsetEnabled` 开关：只有它为真时才会加上
   `gSpriteCoordOffsetX/Y`（相机）。`FldEff_PokecenterHeal` 的球与监视器都是**默认假**
   ——它们是**屏幕坐标**，玩家走动、地图滚动时它们不动（原作的前提是护士流程把玩家锁在
   柜台前）。M647 把它们当"世界坐标、跟相机"画，方向就错了。
3. **`ANIMCMD_LOOP(3)` 是 4 遍，不是 3 遍。** 引擎的 `AnimCmd_loop`/`BeginAnimLoop`
   把 `animLoopCounter` 播成 3，只在"减到 0 之前"跳回（src/sprite.c:1027-1055），
   所以循环体一共跑 4 遍 ⇒ 监视器是 **128 帧**（t=33..160），不是 96 帧。

## 二、真机证据（tools/mgba/heal_probe.lua）

驱动：`battle_oaks_lab_rival.ss1` 里有一支 lv5 的队伍，但那个状态一往门口走就会触发
劲敌战（`battle_oaks_lab_rival` 的实验室出口被剧情锁住），`mail_text.ss1`/`double.ss1`
也都卡在菜单/剧情里。所以探针改用项目自己的 fixture 手法（和 `bag_item`/`party_copy`
同一类）：**把实验室状态的队伍槽 0 的 0x64 字节原样写进 `viridian.ss1` 的
`gPlayerParty`（0x02024284）**，再从维里迪安走 M647 的路线进中心，落到 (7,4)。
之后一直按 A 直到 **球的调色板出现在某个 OBJ 槽**（那就是精灵被创建、动画开始），
从那一刻起不再按任何键、逐帧记录 230 帧：

- 每帧一张截图 + 整个 OBJ 调色板（`0x05000200..0x050003FF`）；
- 闪烁写的是 `gPlttBufferFaded`（src/field_effect.c:640-661），落到 PLTT RAM 里，
  所以**不需要符号表**就能读出球的槽位与相位。

### 读出来的东西

- **球的调色板在 OBJ 槽 13**，基色与端口资产逐项相同（2=0x56D3、3=0x39CD、5=0x0C73、
  6=0x001F、7=0x3DFF、8=0x7FFF）。闪烁只写 2、3、5、6、8 —— 与 :949-956 一致。
- **相位表**（t=33 起）：2→1、3→0、5→0、6→2（counter=0），t=40 起整体 +1，每 8 帧转一格；
  t=96 起第二遍、t=129 起 **五格同步**（`FlashLast`）、t=152 最后一帧把五个格子写回原色。
  证据（逐帧）：t=33..39 `2:579C 3:3BFF 5:0FFF 6:01FF`；t=150 `2:5759 3:3AD6 5:0E39
  6:01FF`（全为相位 2）；t=152 全部回到基色。
- **球的墨迹**：t=170（闪烁已结束、颜色为基色）的球像素从 (92,33) 起是
  `2:(156,24,24)`、`3:(255,255,255)`、`4:(255,123,123)`、`5:(255,0,0)`…… 与 8x8 图样
  的 row1col3=5 / row2col2=8 / row2col3=7 / row2col4=6 逐格对上 ⇒**左上角就是 (89,32)**。
- **球和监视器不跟相机**：同一批截图里，房间与护士在 rom/端口两侧逐像素相同
  （`/tmp/vo-m648b/shots/rom_pokecenter.png` vs 端口自己的帧，机器与护士区 0 差异），
  而球却固定停在 (89,32)、监视器的亮像素固定在 (115,20) 起 —— 说明它们的
  `oam` 里没有相机偏移（`coordOffsetEnabled` 为假），端口的单测里也照此钉住
  （把玩家 teleport 到别处、相机移动后球仍在原处）。
- **球的可视窗口**：t=1 已在机器上，t=182 消失（`SpriteCB_PokeballGlow` 在 `sState > 4`
  时释放；`WaitAfterFlash` 的 30 帧数到 t=182）。与 `BALLS_GONE = 182` 一致。
- **监视器的窗口**：t=33 出现（task 比精灵晚一帧读到 `sState >= 2`），然后每 32 帧有一段
  5 帧的空白（`sAnim_Flicker` 的 picture 0），四段空白在 t=60、92、124、156，
  t=161 之后彻底消失 ⇒ 4 遍 × 32 = **128 帧**。

## 三、端口改动（`game.rs` 的 `PokeHeal`）

- `fanfare_frame()` = `last_ball_frame() + BEAT`（32 帧从最后一颗球起算）。
- 新增 `since_last_ball()`，所有后续节拍都挂在它上面：`glow_state()`（相位）、
  `balls_visible()`（< 182）、`monitor_art()`（t=33..160，四遍）、`SOUND_WAIT`（t=184）。
- `MONITOR_LOOPS = 4`，并按上面第 3 点写了注释。
- 绘制：球画在 **屏幕坐标** (89,32)、监视器画在 (112,16)（都不减相机，见上面第 2 点），
  闪烁用 `glow_phase(entry)` + `MultiplyInvertedPaletteRGBComponents` 的 5 位算法
  （`c5 + ((31-c5)*frac>>4)`，与 `apply_black_fade` 同一套 5→8 展开）。
  条目 8 是全白，闪烁对它没有可见效果 —— 与真机一致。
- 单测三个：`the_center_heal_places_balls_then_plays_the_fanfare`（扇曲 57、监视器四遍、
  球在 182 消失、效果随扇曲结束于 216）、
  `the_center_heal_flashes_its_five_palette_entries`（counter 0/1 的五格相位、
  t=129 的同步、条目 7 不写）、
  `the_center_heal_draws_its_balls_where_the_rom_does`（(92,33) 起的球像素、
  监视器的 32x16 盒子、以及"相机动了球不动"）。

## 四、验证

- `cargo test -p firered-app` **1120 通过**、5 ignored（+2：四相闪烁的相位表、
  逐像素锚点，另加一个动画表长度的自洽检查）。
- oracle 全电池 **34 场景**：`pokecenter` 仍 0 px，三个既有 needs_review
  （`battle_move_anim` 223px、`battle_move_anim_growl` 371px、`naming_screen` 228px）
  逐像素与上一轮相同。
- playthrough **11/11**（553 场战斗、10 次全灭，与上一轮同）。
- 真机侧证据留在 `/tmp/refprobe/`：`heal_pltt.txt`（每帧的 OBJ 调色板）、
  `hp_*.png`（逐帧截图）、`heal_pos.txt`（队伍/地图/坐标）。探针脚本见
  `tools/mgba/heal_probe.lua`。

## 五、`coordOffsetEnabled` 的延伸检查（M651 期间顺带做的只读审计）

球的教训（"精灵坐标是屏幕坐标还是世界坐标"由 `sprite->coordOffsetEnabled` 决定）值得在
端口所有"不是地图格子上的东西"上过一遍。原作里显式置 TRUE 的地方：
`event_object_movement.c:1587/:1741/:1923`（对象事件精灵）、`trainer_see.c` 的
`SetIconSpriteData`（**情绪气泡**，`src/trainer_see.c:657-686`）、`overworld.c:3537`、
`field_effect.c:1955/:2048`（ASH 的 launch/puff）与 `:3596`（玩家精灵本身）。
置 FALSE 的：`field_effect.c:3164/:3440/:3686`（少数效果临时把玩家/NPC 摘出相机）。

端口目前画过的"场外精灵"只有三类：
- 恢复动画的球与监视器 —— M649 已改成屏幕坐标 ✓；
- 情绪气泡（`npc_emote`，训练家视线那个 "!" 也是它）—— 端口按"对象的像素坐标 − 相机 + 抬升"
  画 ✓，与 `SetIconSpriteData` 置 TRUE 一致 ✓；
- 门/电梯动画与玩家的跳跃 —— 都属于地图格子的东西 ✓。

也就是说**目前没有第二处需要改的**。往后接 CUT/ROCK SMASH/ASH 之类效果的贴图时，
每个效果先查一次它有没有置 TRUE（ASH 是 TRUE，恢复动画是 FALSE）。

## 六、留给下一轮的

1. **`WaitForSoundAndEnd` 比 ROM 早一帧**：ROM 在 t=184 检查扇曲、t=185 由 task 收尾，
   端口是"t ≥ 185 且扇曲停" ⇒ 同样的 160 帧扇曲，ROM 在 t=193 释放脚本、端口在
   t=192。差一帧，先记着；要精确对齐得区分"精灵状态"和"task 观察"两个时钟。
2. **探针只覆盖 1 只怪**（多只怪时球的间隔/排布真机还没核）；`sPlayHealSe` 为 FALSE 的
   HOF 分支没做。
3. **护士的两段 `applymovement`**（左转 → 放球 → 转回）仍未逐帧核；探针的截图里她的
   姿势在变化，可以拿来做参考帧。
4. 真机探针文件留在 `tools/mgba/`：`heal_probe.lua`（带 fixture 的完整驱动）、
   `heal_state.lua`、`party_scan.lua`、`state_scan.lua`（后两个用来找带队伍的状态）。
