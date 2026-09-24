# M911 — Oak 演讲的 NidoranF 现身**落地**：残差查到四个根

日期：2026-09-24。M910 量到并实现、但 `intro_nidoran` 还剩 32/72 帧残差（7–409 px），
按项目纪律整片回退（存档 `/tmp/m910-attempt/`，笔记 `docs/regression-m910`）。这一片把
那 32 帧里的**每一帧**都查到根并修掉：**72/72 帧 0 px**，其余门控不变。

## 1. 四个根（按发现顺序）

### 1.1 开球粒子的半径少一档（f55..f71 整段）

`PokeBallOpenParticleAnimation_Step1`（src/battle_anim_special.c:1512-1519）在精灵建出来
的那一帧只把回调换成 Step2（`data[1]` 就是 0，不减），Step2 的**头一帧**才
`Sin/Cos(data[0], data[1])` 给出半径 0、之后每帧 `data[1] += 2` —— 所以同一个 `age` 上
真机比 `2 * age` **少一格**（建出来之后头两帧都贴在球口上）。`ball_anim.rs` 那条
`let radius = 2 * age` 改成 `2 * age.saturating_sub(1)`。

判据：改前 f55..f71 每帧 43–307 px（粒子位置整体径向差 2 px，个数/动画帧却完全一致
—— 逐帧动像素数两栏几乎相同，只有径向偏移）；改后那 17 帧全 0。

### 1.2 开场的球第三帧是**空帧**（f37..f42 每帧 ~150 px）

`sBallAnimSeq1 = [ FRAME(4, 5), FRAME(8, 5), END ]`（:138-142）：4/8 是**图块**偏移，
各 4 格 = 16x16 的第二、第三帧。`gBallGfx_Poke`（graphics/interface/ball/poke.png）的
**第三帧整张透明**；那张带红盖的 `gOpenPokeballGfx`（ball_open.png）是 `LoadBallGfx`
在**对战**里 `LZDecompressVram(…, OBJ_VRAM0 + 0x100 + tileStart*32)` 盖上去的
（:1298-1321），而开场的 `CreatePokeballSpriteToReleaseMon`（:1027-1050）只
`LoadCompressedSpriteSheetUsingHeap` —— **不调 LoadBallGfx**。

所以开场第 5 格之后球就看不见了（真机 f37..f42 在球的位置上只有精灵与粒子；端口原本
一直画着 ball_open 的壳）。`Nidoran::ball_frame()` 的第三段去掉。

### 1.3 精灵的仿射取样（f33..f43）

`BATTLER_AFFINE_EMERGE` 那一套在真机上是 OAM 矩阵：`ConvertScaleParam(m) = 0x10000 / m`
（sprite.c:1305-1309），屏上每个像素读图的
`u = ((px - 中心) * pa >> 8) + 32`（**算术右移 = 向下取整**，负号那侧一样；`gOamData_` 的
`centerToCornerVec` 是 -32、图 64x64，源中心也是 32）。端口原来那套
`size = (64 * s)` + `((px + 0.5) / s)` 有两个偏差：

* 可见列数是 `floor(8192 / pa) + ceil(8192 / pa)`，**不是** `floor(64 * m / 256)`
  （m=40 时真机 11 列、端口 10 列）；
* 采样的半格（`+0.5`）在负号那侧与硬件的向下取整错开一格。

实测：`(px + 0.5)/s` 那版整窗 1643 px；`px/s` 那版 2231 px（**两个方向各差一格**，
都不对）；硬件的定点式 991 px（f43 192 → 9）；再把 1.2 修掉后只剩 f44..f47 的 20 px。

抽成 `crate::battle::blit_affine_mon(fb, cx, cy, m, art, paint)`（与 `boot.rs::blit_affine`
同一条式子），**对战的送出（对手侧与玩家侧两个调用点）与开场共用**。
`sendout_emerge_scale(t, release)` 给出整数 `m`（`0x28 + 0x12 * min(f, 12)`）。

### 1.4 同层精灵的层序（f33..f36 最后 30 px）

引擎的 `SortSprites`（sprite.c:368-412）比的是
`subpriority | (oam.priority << 8)`（`BuildSpritePriorities`，:356-365）：**OAM 优先级
在前、subpriority 次之，同键再按 `oam.y` 大的在前**，且是稳定的插入排序（并列保持建序，
先建的在前）。开场那条链里：

* 粒子拿的是**球自己的** `oam.priority` 与 `subpriority - 1`
  （`SpriteCB_PokeballReleaseMon`，:1059-1064）—— 开球是 (0, 0)，粒子的也是 (0, 0)；
* 球是 16x16 的 **affine-double**（`sBallOamData.affineMode = ST_OAM_AFFINE_DOUBLE`），
  `centerToCornerVec` 那一对翻倍（`CalcCenterToCornerVec`，:683-696）→
  `oam.y = 66 - 16 = 50`，比同帧的粒子（`61 - 4 = 57`）**小** → **粒子在球前面**。

端口原来固定「球最后画」，于是 f33..f36 每帧 3–10 px（球的红盖压在粒子上；真机是粒子
压着球）。改成把球与 16 个粒子按（`oam.y` 升序、建序降序）排一趟画，
`ball_anim::ball_open_particle_order` 给出粒子的这一序。

判据（f44 逐像素）：`(99,59)` 真机白 / 端口奶油 —— i=10 的 W 压在 i=11 的 O 上（**先建的
i=10 在前**，两者 `oam.y` 都是 57）；`(99,61)`、`(100,61)` 真机奶油 / 端口白 —— i=9 的 O
压过 i=10/i=11 的 W（**i=9 的 `oam.y` = 58 更大 → 在前**）。两条一条不差。

## 2. 证据与工具

* `docs/regression-m910/probes/nidoran_probe.py`：只驱端口那一侧、与 oracle 抓的真机帧
  逐帧比，一轮 **~40 秒**（整场 oracle 要几分钟）——这一片的每一次迭代都用它。
* 逐帧读数：后景 (10,10) 剖面证明白闪那条模型**逐帧吻合**（f32..f71 每帧同值），
  所以回程那一段的残差不是「图层混合」（M910 笔记 §1.1 的旧结论已纠正）。
* 走了一段弯路：把奶油色 `(255,231,189)` 当成立绘/平台的色，其实它是**粒子橙
  (255,173,0) 被白闪洗过**的值（`255, 173+82k/16, 255k/16`，k≈11.8/16）——位置随帧移动
  这一点一眼就能分辨。
* 位置拟合：把真机每一帧的奶油像素集当粒子像素集，逐帧对齐 —— `sim ^ rom` 等统计
  直接指出「半径差一格」与「层序相反」。

## 3. 改动的文件

| 文件 | 改动 |
|---|---|
| `crates/firered-app/src/ball_anim.rs` | 半径 `2*(age-1)`；拆出 `ball_open_particle_order` / `draw_ball_open_particle_mixed`（按引擎层序排） |
| `crates/firered-app/src/battle.rs` | 新增 `blit_affine_mon` + `sendout_emerge_scale`；对手侧/玩家侧送出的缩放渲染换成它；`foe_send_out_…` 里壳的读数 45 → 32（见 §4） |
| `crates/firered-app/src/game.rs` | 精灵那条换成 `blit_affine_mon`；`ball_frame()` 去掉第三段（空帧）；球与粒子按 `oam.y` 排一趟画；`the_nidoran_release_walks_the_roms_chain` 的壳断言改成「第三帧是空的」 |
| `scripts/visual_oracle.py` / `battery.sh` / `docs/TEST_REGRESSION.md` | 场景 69 → 70（`intro_nidoran`，72 帧严格）—— M910 的存档里已写好，本片一并落地 |

## 4. 还没收的尾巴（下一片）

* **对战那台的 burst 相位**：半径规则共用之后，`foe_send_out_is_a_static_ball_that_pops_open`
  的壳读数从 45 变 32（ROM 同帧 43）。m450 的笔记本来就记着「对战侧差 1 帧相位」，
  这一次的读数变化说明**对战侧的释放帧与半径相位要一起重推**（不能只改一边）。
  相关：`FOE_BALL_OPEN`/`SEND_OUT_RELEASE` 的语义（是「球换帧那一格」还是「第一个粒子
  那一格」）。真机那两帧（t=18/23）的读数：23 / 43。
* **双打那一台**的 `draw_ball_open_particles` 调用点还按老顺序（同一层里的球未参与排序）。
* 对战精灵送出改用了定点渲染 —— 覆盖它的是 `battle_sendout` 场景（抓的是 t=110，
  缩放早已是 256/256，逐像素同旧），所以这一处**还没有逐帧门控**；要对战侧 burst 时
  就把 m450 的那几个帧补成场景。
* 小尾巴：`ball_open_particle_order` 现在不吃 `kind`（层序与球种无关），签名里那个参数
  下一片顺手去掉。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `intro_nidoran`（新场景，72 帧严格） | **72/72 帧 0 px** |
| oracle 全 70 场景（严格模式） | 全 pass |
| `cargo test -p firered-app --lib` | 1388 passed / 0 failed / 10 ignored |
| `playthrough_frlg.py` | 13/13（467 战 / 6 白屏，838.3s） |
| `evolution_compare` / `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` | 全 pass |
| 电池（21 阶段，`/tmp/m911/battery/`） | **全部 PASS**（35 分 47 秒） |
