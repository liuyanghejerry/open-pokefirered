# M970 — `battle_move_anim` 清零（动画精灵不该跟着宝可梦抖），`summary_flip` 26 → 25

日期：2026-09-26。oracle 只剩两张非零场景，本片追完：**`battle_move_anim` 182 → 0**，
`summary_flip` 26 → 25（6 px 已修，闸门那一帧已定性但未解）。全量 oracle 现在是
**70/70 pass、`strict_ok`/`calibration_ok` 均 true、`needs_review` 空**，而 `summary_flip`
成了**唯一**一张非零场景。

## 1. `battle_move_anim` 182 → 0：动画精灵坐在宝可梦的抖动上

**像素是什么**：那 182 px（bbox 161,39–190,63）是 SCRATCH 爪痕精灵的**边缘** —— 沿美术一条 3 px 宽的
斜带，加上两份拷贝在图集里索引不同造成的毛边。ROM 的爪痕在盒 (160,36)，端口在 **(163,36)**，
差的正是 ShakeMon 的幅度。

**ROM 侧的真值**（自己写的探针 `stinger_probe.lua` 的加长版，tag 10137 = `ANIM_TAG_SCRATCH`）：
爪痕精灵**整个生命周期**里都读作 `x=176 y=52 x2=0 y2=0`、`tile=437`（= 图集 405 + 32 = 第 2 帧），
**包括它锚定的那只 Squirtle 的六次抖动期间**；而且探针第 123 号索引与场景的
`rom_battle_move_anim.png` **逐字节相同**，证明那一列就是被对照的那一帧。
再用索引模型把两张图相减（`idx2(x-160,y-36)` vs `idx2(x-163,y-36)`）—— **182 个像素全部解释得掉，零残余**。

**成因与修法**（`battle.rs:16259`）：渲染器把 `enemy_shake_x`/`player_shake_x`
（宝可梦的 `x2`，来自 `mon_shake()` + `drawn_mon_sprite_offsets()` + 受击抖动）加到了**每一个**
动画精灵上。而 ROM 里动画精灵的 `x`/`y` 只在创建时写一次（`AnimSpriteOnMonPos`，
`src/battle_anim_mons.c:1409-1430`），`ShakeMon`/`ShakeMon2` 只写**战斗中的宝可梦精灵**的
`x2`/`y2`（`src/battle_anim_mon_movement.c:94-137`）。两项都去掉（注释在 `battle.rs:16245-16258` 引全）。

## 2. `summary_flip` 26 → 25：紫丁香底不再跟着翻页滑动

**像素是什么**：26 里有 6 个是屏幕底行（0,159 的紫色孪生）在 x 60/120/180 的单像素 ——
那是页面左下角的**场地底色**，ROM 在**全部四十帧**里都把它留在 x=0
（`PokeSum_FlipPages` 只滚 BG0/BG1/BG2，`src/pokemon_summary_screen.c:3058-3089`），
而端口把场地放进了会滑动的那一层。

**修法**（`summary.rs:968`）：`draw_art_map` 不再调 `draw_field`；不画任何东西的格显示基础层，
而基础层本来就带着场地（`summary.rs:954-967` 记了这件事）。**顺带把 f10/f11 两整帧也修成 0 px**。

## 3. 没修的部分（都留了证据，不是"顺手跳过"）

* **`summary_flip` 第 9 帧（25 px，闸门帧；bbox 179,32–184,39）**：翻页第一个滑动帧上，ROM 只画了
  HP 条那两块 "HP" 文字块（`assets/summary/hp_bar.bar`/`.bin` 的 tile 9/10）的**前 13 列** ——
  tile 10 的第 181..183 像素（它的第 5..7 列、第 0..6 行，也就是 "P" 右边 3 px 含 183 的白高光）
  仍然露着下面的页面，是一个**局部精灵**状态，没有 `createsprite`/`SlideHpExpBarsIn` 路径能解释它
  （`PokeSum_FlipPages_SlideHpExpBarsIn` 只搬整块 8×8，而且那条条的其余部分连同填充在这一帧已经到位）。
  未证实的候选：`PokeSum_UpdateBgPriorityForPageFlip` 换优先度时的 window/OBJ-window 裁剪，
  或 OBJ VRAM 的瞬态。要解它需要在翻页期间**探针读 ROM 侧的窗口寄存器**。
* **第 30/31 帧（各 15 px）与 29 帧（1 px）**：(a) 换进来的页面那条深色 tilemap 带在 ROM 里是
  **2 px 宽**（k=2 时 x 179–180、k=1 时 x 239），端口只有 1 px（INFO 图的第 59 号像素在端口抽出的
  地图里是透明、在 ROM 当时的实时 BG 平面里是深色）；(b) `(25,98)` 三帧：SKILLS 图那个杂散像素
  在往回翻时被窗格的 `blit_rect(&incoming, 0, 16, 121, 84, 0, None)`（`summary.rs:1186`）盖掉，
  而 ROM 保留基础层那个像素。两者都是同一个窗格/窗口结构的单列/层序细节，且**都不改变该场景
  报出的数字**（闸门是第 9 帧），所以没有在缺少同级像素证据的情况下动那个模型。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1419 passed / 0 failed / 10 ignored**（没有测试编码旧行为） |
| 全量 oracle（70 场景，718.2 秒） | **70/70 pass**、`strict_ok`/`calibration_ok` 均 true、`needs_review` 空；`battle_move_anim` **0**，`summary_flip` 25（唯一非零） |
| 电池 21 阶段 | **20 PASS，content 阶段环境性失败**：那一阶段 37 个场景里只有 `cinnabar-gym-quiz-door` 报 `ConnectionRefusedError: [Errno 61] Connection refused`（端口进程没起来，15.2 s），其余 36 个 pass；同一份二进制随后的 oracle（70/70）与 playthrough（13/13）都正常。**单独重跑 `--only content` 全绿（37/37，49 s）**（证据 `/tmp/m970/content-retry/`），与 M949 那次 oracle 的偶发同属一类（进程启动竞态），与本次改动无关。 |

## 5. 还剩下的

* **`summary_flip` 第 9 帧那 25 px**（需要 ROM 侧窗口寄存器探针）与第 29/30/31 帧的 31 px
  （窗格层序细节）。
* 送出场景残留：45 px（托盘球精灵压在立绘上，需要 OBJ/BG 分层）与 226 px（t=95 精灵层压帧）。
* `TryGetTrainerEncounterDirection`（LOOK_AROUND 的视线训练家转向冲刺玩家）未建模。
