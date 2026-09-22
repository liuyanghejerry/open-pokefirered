# M877 — `AnimTask_HorizontalShake` 按原作建模（时长 + 两段摇晃）

日期：2026-09-22。范围：`crates/firered-app/src/move_anim.rs`（新任务机
`HorizontalShake` + `move_power` + `terrain_x()`）、`crates/firered-app/src/battle.rs`
（`gAnimMovePower` 的取数 + 场地按滚动量平移的 blit）、
`scripts/move_animation_differential.py`（独立实现同步）、
`docs/regression-m582/lifetime_audit.json`（刷新）、`docs/regression-m877/`（证据）。

起点是 M876 notes §9 第一条：端口把 `AnimTask_HorizontalShake` 归进 `ShakeMon`
家族、参数读成 0，于是任务只活 1 帧（EARTHQUAKE 真机 207 / 端口 129），而且
**屏幕根本不晃**（原作这条任务既管时长也管渲染）。

## 1. 原作怎么写的（src/battle_anim_ground.c:555-700）

**init**（:561-607）：

* 振幅 `args[1] != 0 ? args[1] + 3 : gAnimMovePower / 10 + 3`（:560-563）——脚本传 0
  就用**当前招式的威力**；
* `tMaxTime = args[2]`（开段长度）；
* `args[0]` 三种目标（`MAX_BATTLERS_COUNT = 4`）：
  * **5**（`MAX_BATTLERS_COUNT + 1`）→ 晃地形：`tInitialX = gBattle_BG3_X`，
    `func = AnimTask_ShakeTerrain`；
  * **4** → 晃**所有可见 battler**：把 `gBattlerSpriteIds[i]` 收进 `tbattlerSpriteIds`，
    `func = AnimTask_ShakeBattlers`；
  * **0-3** → 晃单个 battler：`GetAnimBattlerSpriteId(args[0])`，取不到精灵
    （`SPRITE_NONE`）就当场 `DestroyAnimVisualTask`，取到才进 `ShakeBattlers`。
    单打里 2/3 是搭档位，`IsBattlerSpriteVisible` 为假 → 走销毁那条。

**两段 step**（`AnimTask_ShakeTerrain` :598-643 / `AnimTask_ShakeBattlers` :645-695）
是**同一个状态机**，只有写手不同：

| state | 干什么 |
|---|---|
| 0 | 每 `++tDelay > 1`（也就是**每 2 帧**）写一次：`(tTimer & 1) == 0` 取正、否则取负；`++tTimer == tMaxTime` 时 `tTimer = 0; tHorizOffset--; state = 1` |
| 1 | 同样每 2 帧写一次；`++tTimer == 4`（**4 次写 = 8 帧一档**）时 `tHorizOffset--`，减到 0 就 `state = 2` |
| 2 | 地形把 `gBattle_BG3_X` 写回 `tInitialX`／battler 把各自的 `x2` 清 0，然后 `DestroyAnimVisualTask` |

写手：

* 地形：`gBattle_BG3_X = tInitialX ± tInitHorizOffset`（state 0）／`± tHorizOffset`
  （state 1）——**满振幅**；
* battler：`SetBattlersXOffsetForShake`（:697-711）——**半振幅**，偶数写
  `(tHorizOffset / 2) + (tHorizOffset & 1)`、奇数写 `-(tHorizOffset / 2)`。

时长（`args[1]=10, args[2]=50` 这类）：`2×tMaxTime`（开段）+ `8×(振幅−1)`（每档 8 帧，
开段已经减掉一次）+ 1（state 2）＝ 197 帧，"加上被创建的那一帧"就是 198。

## 2. 端口怎么落

* `HorizontalShake` 任务机（`move_anim.rs`）一对一：`state/delay/timer/offset/
  init_offset/max_time/initial_x/bg3_x` 对应 `tState/tDelay/tTimer/tHorizOffset/
  tInitHorizOffset/tMaxTime/tInitialX/gBattle_BG3_X`，`step(ctx)` 按上表走三段。
* `HShakeKind::Terrain` 把结果写进自己的 `bg3_x`（渲染侧用 `MoveAnim::terrain_x()`
  读，语义就是原作的 `gBattle_BG3_X`）；`HShakeKind::Battlers` 直接写
  `ctx.battlers[slot].x2`（和 `SlideOffScreen` 一个路子），所以**敌人/我方正面背面
  图的摇晃不用改渲染代码**——`battle.rs` 早就把
  `MoveAnim::mon_sprite_offsets()` 加到两个 mon 图上了（`enemy_shake_x` /
  `player_shake_x`），血条盒**不跟着晃**（原作只写 `gBattlerSpriteIds` 的 `x2`）。
  *（**M881 更正**：这句当时说错了两处。一是玩家背面图那半边根本没接 shake——
  只有敌人精灵加了 `enemy_shake_x`，玩家的背面图与菜单图标都没加；二是这条摇晃要
  **晚一帧**上屏（`x2` 等下一次 VBlank 才烘进 OAM，真机帧上地形领先 battler 一帧），
  端口真正送到屏幕的是 `drawn_mon_sprite_offsets()` 那条通路，不是"当帧值"。
  两处都在 M881 修掉了，见 `docs/regression-m881/notes.md` §5。）*
* `args[0]` 为 2/3（搭档）时**什么都不创建**（原作当场销毁任务），`0/1` 只晃对应
  那一侧。
* **`gAnimMovePower` 接上了**：`MoveAnim::move_power`，战斗在
  `start_move_anim` 里用 `Pokedex::shared().move_(name).power` 填（脚本传 0 的那几条
  ——MAGNITUDE 一系——才用得到）。
* **场地渲染**：`terrain_x()` 现在是地形 blit 的横向滚动量
  （`battle.rs` 的 `blit_bg` 增加 `margin`/`dx` 两个参数；特效背景那一层传 0/0）。
  地形资源是**带左右各 16 px 余量的 240 px 视图**时，滚动窗里取到的就是地图的真实
  相邻列；当前 `assets/battle_terrain/*.bin` 还是 240 宽（余量 0），所以非零滚动会
  **夹到边缘**——见 §8。

## 3. 审计表前后（`python3 scripts/blocking_dependencies.py --out docs/regression-m877/blocking_dependencies.md`）

| 招式 | 前 | 后 | Δ | 说明 |
|---|---:|---:|---:|---|
| **EARTHQUAKE** | 129 | **208** | +79 | 真机 **207**（M876 的探针）——差 1 是端口帧号 1 起算 |
| LUSTER_PURGE | 301 | 336 | +35 | 单目标（ANIM_TARGET）摇晃 14×2+8×7+… |
| MAGNITUDE | 130 | 143 | +13 | `args[1] = 0` → 走 `gAnimMovePower / 10 + 3` |
| IMPRISON | 110 | 119 | +9 | `MAX_BATTLERS_COUNT`，振幅 4 |
| FISSURE | 248 | 248 | 0 | 摇晃（约 197 帧）在它自己的长尾巴之前就放完了 |
| SKY_ATTACK | 146 | 146 | 0 | 同上（振幅 5、`tMaxTime` 16，约 65 帧） |

共 4 条招式变长；兜底名字 **364 → 364**、`model_dominated_gt50` **3 → 3**（都没动）。
EARTHQUAKE 的 208 与真机 207 差 1 帧：端口总帧数是"从 1 数"的（M875 起就如此），
按真机的 0 起算口径两边相同。

## 4. 真机口径

* M876 的 `M857_SHOT` 探针量到 EARTHQUAKE 的 `gAnimScriptActive` 窗口是
  **207 帧**（`docs/regression-m876/rom_earthquake_probe.tsv`：24129→24336）。
* 这 207 帧的构成与模型对得上：摇晃任务约 198 帧（§1 的算式），剩下的 ~9 帧是
  结尾等那条 `SE_M_EARTHQUAKE` 排空的尾巴（M876 建的模型）——**两个模型叠起来
  正好落在真机的 207**（端口 208，差的那 1 帧是帧号起算）。
* 本轮没有再加探针：摇晃的**相位**（±振幅、每 2 帧一写、每 8 帧降一档）是从源码
  逐行读出来的，时序上唯一可能有偏差的是 `tInitialX`（端口取 0，见 §8）。

## 5. 上 oracle 了吗：没有，原因写在这里

EARTHQUAKE 的动画**同时**跑地形摇晃（`(MAX_BATTLERS_COUNT + 1)`）和全体摇晃，抓的
那一帧里 `gBattle_BG3_X = ±13`：真机看到的是 BG3 地图往右/往左 13 px 的**真实相邻
列**，而端口的地形资源是 240×160 的**单屏视图**（`assets/battle_terrain/*.bin`，由
`tools/firered-asset-converter/convert.py` 从 decomp 的 64×32 tilemap 合成），
左右各有 16 px 的余量才能覆盖 ±16 的滚动——现在余量是 0，非零滚动只能夹边，
**逐帧 0 px 不可能**。

要做到能上场景，需要（渲染侧其实已经就位，缺的是资源）：

1. `convert.py::compose_battle_bg` 支持 `hofs`/`width`（照
   `verify_battle_art.py::compose` 已有的写法，含 64-tile 地图的块回绕），
   `extract_battle_terrain` 合成 `hofs = -16`、宽 272 的图；`index.json` 的
   `width` 与生成的 `battle_gen.rs` 同步；
2. `verify_battle_art.py` 的独立合成器按 272 宽复核（它已经是逐字节复核的那份
   实现）；
3. `battle.rs` 的 blit 不用改——它已经按 `(width - 240) / 2` 现算余量了。

本轮**没做**这一步（它要动生成器、生成表与 24 个资源，属于资源侧的一轮活），
所以 EARTHQUAKE 没上场景。**只晃 battler 的那三条**（IMPRISON / LUSTER_PURGE /
SKY_ATTACK，脚本里不含地形模式）不受这个限制，理论上是更可行的场景候选——但要
那几条招的**其余部分**（Orbs 任务、红 X 精灵、psychic 背景、光环的 affine）逐像素
也对上才够 0 px，本轮没来得及试。

## 6. 单测钉住了什么

| 单测（`move_anim.rs`） | 钉住的 |
|---|---|
| `horizontal_shake_scrolls_the_terrain_and_puts_it_back` | 地形模式：创建帧不写、**每 2 帧**写一次（读出来是 `0,0,+13,+13,−13,−13`）、`tMaxTime` 到点转档、振幅一路降到 0、state 2 把滚动量写回 0；整条任务 `1 + 2×50 + 8×12 + 1 = 198` 帧 |
| `horizontal_shake_moves_battlers_by_half_the_amplitude` | 全体模式写**两侧**锚点的 `x2`、值 = 半振幅（偶写 3、奇写 −2）；单目标只写自己那一侧；**2/3（搭档）当场销毁**、不产生任何位移 |
| `horizontal_shake_falls_back_to_the_move_power` | 振幅两条来源：`args[1] + 3` 与 `gAnimMovePower / 10 + 3`（`move_power = 100` → 13；0 → 3） |

`cargo test -p firered-app --lib`：**1338 passed / 0 failed / 10 ignored**
（1335 + 3 条新单测）。

## 7. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1338 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/move_animation_differential.py --selftest` | **ALL PASS / exit 0**（Python 侧同步了这台任务机，见 §7.1） |
| 五个招式场景 oracle | **五张全 0 px，exit 0**（地形 blit 改成带余量/滚动量的写法之后仍然逐像素相同） |
| `python3 scripts/content_regression.py` | **37/37** |
| `bash scripts/battery.sh --out /tmp/m877/battery`（全量，21 阶段） | **全绿**，28 分 32 秒（`battery.log`：oracle 272 s 全 48 场景、playthrough 13/13 844 s、move_anim PASS） |
| 电量阶段（`app_tests`） | **1338 passed / 0 failed / 10 ignored**（1335 + 3 条新单测） |

### 7.1 differential 同步了什么

`scripts/move_animation_differential.py` 里 `AnimTask_HorizontalShake` 原来被归进
`AnimTask_ShakeMon` 家族（和端口同样的错），现在按原作写成独立任务机：

* `task_machine` 里新增 `hshake` 分支：三种模式、`args[1] + 3` /
  `gAnimMovePower / 10 + 3`（后者读 `assets/pokedex.json` 的 `moves[].power`，
  和 Rust 侧读的是同一张表，不是抄 Rust 的输出）、`args[0] ∈ {2,3}` 当场销毁；
* `task_step` 里按同一状态机走，并把两次写手都实现（地形的 `bg3_x`、battler 的
  `x2` 半振幅与清零）——这样 EARTHQUAKE/MAGNITUDE/IMPRISON/LUSTER_PURGE 的帧数
  两边逐条相同（`LAYER1 cross-check PASS: 356 moves`）。
* 顺带修了 Python 侧 `round()` 的银行家舍入：SE 表用 `int(x + 0.5)` 才和 Rust 的
  `f32::round` 一致（M876 的尾巴模型，`.5` 的 cue 上会差 1 帧）。

## 8. 还欠的 / 不确定

* **地形摇晃的余量**（§5）：`assets/battle_terrain/*.bin` 还是 240 宽，非零滚动
  只能夹边。做宽之后 EARTHQUAKE 才能上 0-px 场景；渲染侧（`margin`/`dx`）已经就位。
* **`tInitialX` 取 0**：端口没有全局的 `gBattle_BG3_X`，这条任务机记的是自己的
  `bg3_x`（初值 0）。招式动画里没有别的东西动 BG3，所以目前等价；如果以后有
  （例如 `AnimTask_SetPsychicBackground` 那一族真的去改 BG3），要把它接成全局量。
* **双打**：`MAX_BATTLERS_COUNT` 那条在单打里就是两侧，`IsBattlerSpriteVisible`
  的过滤只对双打有意义；端口的双打招式动画仍未接。
* **没有 oracle 场景**（§5）：这是本轮最想要、也确实没做到的一条。
* 摇晃的**相位**没有真机帧对照（没有探针量 `gBattle_BG3_X`/`x2` 的逐帧值）——
  时序是按源码读出来的，`docs/regression-m876/rom_earthquake_probe.tsv` 只给了
  总时长（207，与模型吻合）。
