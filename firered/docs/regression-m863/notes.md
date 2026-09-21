# M863 — 进化过场加像素门控：新 oracle 场景 `evolution`（第 44 个）

日期：2026-09-21。范围：`scripts/visual_oracle.py`、`tools/mgba/visual.lua`、
`tools/mgba/evolution_probe.lua`（新）、`scripts/verify_battle_art.py`、
`assets/battle_terrain/plain_evolution.bin`（新）、
`crates/firered-data/src/battle_bg.rs`、`crates/firered-app/src/game.rs`、
`docs/regression-m863/`（证据）。

## 0. 一句话

进化过场原来在端口里是"白屏 + 白剪影闪烁"；真机逐帧量出来是**四段不同画面**，
其中最后一段（`EVOSTATE_SET_MON_EVOLVED` 的 "Congratulations!" 页）端口**根本没画**。
本轮把这一页按原作落地（战斗场地 + 新形态前图 + 战斗消息框 + 逐字打印 + 等待箭头），
顺带挖出**场地画面本身用错了层**：进化过场的 BG3 停在 `gBattle_BG3_X = 256`
（src/evolution_scene.c:238），看到的是 64×32 tilemap 的**第二个 screen block**，
而端口的 `battle_terrain/plain.bin` 只是战斗视角（第一块）——于是多出一个
按 scroll 256 重新合成的资产 `plain_evolution.bin`（`verify_battle_art.py`
逐字节复核）。新场景 `evolution` 因此**逐帧 0 px** 进门控；
未落地的两段（入口页、旋转/闪光段）把数字如实记在 §4。

## 1. 原作形状（`src/evolution_scene.c` + 逐帧账）

状态机（`enum`，src/evolution_scene.c:588-612）：`FADE_IN → INTRO_MSG →
INTRO_MON_ANIM → INTRO_SOUND → START_MUSIC（淡到黑，delay 4）→
START_BG_AND_SPARKLE_SPIRAL（移动背景 + 螺旋火花，并把两只精灵的 OBJ 调色板
淡到白）→ SPARKLE_ARC → CYCLE_MON_SPRITE → WAIT_CYCLE_MON_SPRITE（放大/缩小循环，
速度每半程 +2，到 128 收尾）→ SPARKLE_CIRCLE → SPARKLE_SPRAY（整屏白闪）→
EVO_SOUND → RESTORE_SCREEN（场地回来 + 从黑淡入）→ EVO_MON_ANIM（新形态叫声）→
SET_MON_EVOLVED（打印 `gText_CongratsPkmnEvolved`，换species/算stats/图鉴/统计）→
TRY_LEARN_MOVE → END`。

真机逐帧账（`tools/mgba/evolution_probe.lua`，从 `battle_oaks_lab_rival.ss1`
起，帧号是 mGBA 的绝对帧；分类脚本见 `docs/regression-m863/rom_ledger.txt`）：

| 帧段 | 画面 |
|---|---|
| 22130–22142 | 黑（队伍菜单那一页的淡出） |
| **22157–22390** | **入口页**：PLAIN 场地 + 彩色 CHARMANDER(120,64) + 战斗框 "What? CHARMANDER is evolving!"（234 帧） |
| 22391–22432 | 淡到黑（场地变暗） |
| 22433–22514 | 黑 + 白火花（OBJ 调色板正淡到白） |
| 22515–23161 | 移动背景（蓝白漩涡）+ 白剪影，按速度递增地放大/缩小交替 |
| 23162–23178 | 黑 |
| **23179–23213** | 整屏白闪（100% 白，35 帧） |
| 23214–23339 | 暗底 + 飞散火花（`CreatePostEvoSparkleSet2`，位置 `Random()`） |
| 23340–23363 | 黑 → 场地淡回 |
| **23364–** | **Congratulations 页**：PLAIN 场地（scroll 256 视角）+ CHARMELEON(120,64) + 框内逐字打印；文字 **23413–23637** 打完（57 字 / 4 帧一字），**23645 起是等待箭头**（9 帧一格的 0/-1/0/+1 摆动） |

场景入口的触发链（真机只能从 BAG 走）：START → BAG → RARE CANDY 的 USE →
**"Use on which POKéMON?" 选择页** → 选中槽 0 → "CHARMANDER grew to LV. 16!" +
两页能力值页（各需一次 A）→ 进化过场。

## 2. 场景怎么造

**ROM 侧**（`rom_evolution_scene_lines`，`tools/mgba/visual.lua` 新增 `set_level`）：
1. `set_level 0 15 2035` —— 把研究所存档的 CHARMANDER（Lv5）推到"差一级进化"：
   经验值写在 growth 子结构的 `experience`（`struct PokemonSubstruct0` 的
   第 4..7 字节）里，`PARTY_SLOT0 + 0x54` 的等级字节同步改写，加密区重新加密 +
   重算校验和（与 `set_move` 同一套 dance）；2035 是 MEDIUM_SLOW 曲线 Lv15 的值。
2. `bag_item 68 1`（`ITEM_RARE_CANDY`）——ITEMS 口袋第 0 格。
3. 走菜单：START → DOWN → A（BAG）→ A（USE）→ A（槽 0）→ 8×A（两页能力值页 +
   过场自己的确认）→ 等 1000 帧 → `shot`。
   注：这个存档的 START 菜单光标停在 **POKéMON** 上（邮件场景把光标留在那儿了），
   所以要一记 DOWN 才到 BAG。

**端口侧**（`rust_scenes` 的 `evolution` 块，独立 server）：
`give_pokemon CHARMANDER level=15 exp=2035` + `give_item RARE_CANDY`，
再走与 `bag_open` 同一套 START/BAG 走位、行上 A（口袋的操作菜单）→ A（USE）→
选怪页 A（槽 0）——端口在这一步直接进过场（ROM 中间那几页端口没有）。
随后按 debug 状态的 `evo.phase/evo.waiting` 等到 "Congratulations!" 页打印完、
箭头抬起，再逐帧抓 32 帧（`ANIMATED_SCENES`，每帧步 2 → 覆盖箭头 36 帧一圈）。

## 3. 落地（端口改了什么）

* `draw_evolution` 拆出 `draw_evolution_congrats`：场地用新资产
  `battle_bg::evolution_terrain()`、新形态前图贴 (88,32)（= 精灵中心 (120,64)）、
  BG0 的 textbox 框 + `draw_text_shadow_ls` 两行 + 等待箭头（与战斗同一套几何）。
* `EvolutionScene` 新增 `phase 2`（`congrats` 行 + `congrats_revealed()` /
  `congrats_shown()` / `congrats_waiting()`），确认时**不再直接结束场景**：
  换 species / 图鉴 / 统计 / 道具消耗照旧，然后停在那一页等 A
  （`{WAIT_SE}\p` 的 press-wait；端口为了脚本化留了 `typed+240` 的兜底自动确认）。
* 封口那行不再是 `notice`（`Congratulations!` 现在印在页面上，
  `{STR_VAR_1}` = **换名前**的昵称，`{STR_VAR_2}` = 新种名）。
* 新资产：`assets/battle_terrain/plain_evolution.bin` +
  `battle_bg::evolution_terrain()`；`verify_battle_art.py` 新增
  `TERRAIN_VIEWS`（带 scroll 的视角）与 `compose(..., hofs=)`（64×32 map 的**两块
  screen block** 按顺序读，`hofs=0` 仍然逐字节复现既有 20 个资产）。
* 单测：`evolution_scene_ends_on_the_congrats_page`（钉住页的phase/行/逐字节拍/
  箭头 / 背景资产 / A 收场），`--ignored` 的 `evolution_congrats_frame_dump`
  供离线比对；`finish_evolution` / `drain_evolutions` 跟着新相位更新。

## 4. 逐帧数字 / 门控口径

单帧口径（`visual_oracle.py` 既有）：5bit 量化后逐像素比对、`diff_pct ≤ 0.5%`
且 `best_offset == [0,0]`。`evolution` 进 `ANIMATED_SCENES`（箭头摆动），
比较时**只挑相位最接近的一帧**（`phase_frame`），而不是放宽比例。

```
scene evolution   phase_frame 0   diff 0 px / 38400 (0.0%)   offset [0,0]   pass
scene bedroom     0 px                                        offset [0,0]   pass
calibration: rom 0 / rust 0 / 注入补丁 64px  → 3/3
strict_ok true, needs_review []
```

未落地段（端口今天画不出来的，**只报不门控**，数字取自本轮探针帧与端口
`--ignored` dump 的同一屏）：

| 段 | 端口今天画的是 | 与真机的差 |
|---|---|---|
| 入口页 22157–22390 | phase 0：白屏 + 白剪影 + 灰框（`pre_text` 那页，"CHARMANDER grew to LV. 16!"） | **38081 / 38400 px（99.2%）** |
| 旋转 22515–23161 | phase 1：白屏 + 白剪影按 `t%16<8` 交替 | **36910 / 38400 px（96.1%）** |
| 白闪 23179–23213 | 同上（白底） | 11540 / 38400 px（30.1%） |

三段的差距都来自同一件事：端口的过场是**示意画**（白底 + 剪影交替），真机是
移动背景（BG1/BG2 双层 alpha 8/8 + `sBgAnimPal` 16 组调色板轮播 + Cos/Sin 位移）
加四组火花精灵（affine 缩放 + 轨道）。要进门控得把
`graphics/evolution_scene/` 的 bg/sparkle 资产、`Task_AnimateBg` /
`Task_UpdateBgPalette` / `EvolutionSparkles_*` 四条任务和剪影的
`CycleEvolutionMonSprite` 缩放循环一起实现；其中
`EvoTask_CreatePostEvoSparklesSet2` 的火花位置吃 `Random()`，端口若不同步 RNG
也永远对不上——所以那一段按设计只能"只报"。

另外两处已知分歧（不影响本场景的采样帧）：ROM 的过场结束后回到**队伍菜单**
（`gCB2_AfterEvolution = gPartyMenu.exitCallback`），端口回的是场地；
端口的 "Learned X!" 仍走 `notice` 横幅，ROM 是在框里另起一页。

## 5. 电池

全量 `bash scripts/battery.sh --out /tmp/m863-battery --rom-sav /private/tmp/m851b/rom.sav`
（**22 分 30 秒，exit 0，全部阶段 PASS**，证据在 `/tmp/m863-battery/`）：

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS（1300 passed / 0 failed / 9 ignored） | 54s |
| data_tests | PASS（313 passed） | 2s |
| web_check | PASS | 8s |
| content | PASS（37/37） | 52s |
| oracle | PASS（全 44 场景，严格模式） | 261s |
| playthrough | PASS（13/13） | 511s |
| boot / title / menu | PASS | 25s / 69s / 40s |
| field_move / level_up / dex | PASS | 296s / 10s / 13s |
| coverage / coverage_calibrate | PASS | 2s / 7s |
| story_text / pokemon_data / trainers_data / field_moves_table / move_anim | PASS | 0s |
| blocking | REPORT（只产出，不当闸门） | 0s |

单场景验收：`python3 scripts/visual_oracle.py --scenes bedroom,evolution
--output /tmp/m863-ev` → **exit 0**（45.2s，`strict_ok true`，calibration 3/3；
`docs/regression-m863/oracle_evolution.json`）。

（`battery.log` 里 oracle 那行的说明文字还是"全 43 场景"——场景数是 `battery.sh`
的固定标签，本轮改成 44，日志是改动之前那次运行的产物。）

## 6. 还欠的 / 不确定

* 移动背景 + 火花 + 剪影缩放循环（§4 那三段）没做：这是本轮最大的缺口，
  数字在上面，卡点是资产 + 四条任务 + `Random()`。
* 端口没有 ROM 的"队伍菜单里用神奇糖果"那两页能力值页；`pre_text`
  （"grew to LV. N!"）仍是它的替身。
* 端口过场结束后回场地，ROM 回队伍菜单。
* 入口页其实**可以**做（场地资产 + 彩色前图 + 框 + 文字都已具备），
  本轮没做是因为它当前被 `pre_text` 占着，牵扯到糖果那条路径的消息模型。
* `set_level` 只改 exp + 等级字节，不重算 party block 里的 HP/能力值——
  进化的 level-up 会 `CalculateMonStats` 修正，但中途任何读这些字段的画面
  （比如队伍菜单的能力值页）显示的是旧值；本轮采样帧不涉及。
