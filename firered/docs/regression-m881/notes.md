# M881 — 战斗地形加横向余量（272 宽）+ EARTHQUAKE 上 oracle 场景

日期：2026-09-22。范围：`tools/firered-asset-converter/convert.py`（`BATTLE_MARGIN` /
`BATTLE_ASSET_W`、`compose_battle_bg(hofs, width)`）、`assets/battle_terrain/*`
（20 个 `.bin` 重生成 + `index.json`）、`crates/firered-data/src/{battle_gen.rs,
battle_bg.rs}`、`crates/firered-app/src/{battle.rs,double_battle.rs,game.rs,move_anim.rs}`、
`scripts/verify_battle_art.py`、`scripts/visual_oracle.py`（两个新场景）、
`docs/regression-m881/`（证据）。

起点是 M877 notes §5/§8：`AnimTask_HorizontalShake` 的地形模式把 `gBattle_BG3_X`
写成 ±13，而地形资源是 240×160 的**单屏视图**（左右余量 0），渲染侧只能夹边，
所以 EARTHQUAKE **逐像素 0 px 不可能**，没上场景。本轮把余量做出来，并把这条招式
钉进 oracle。

## 1. 生成器：272 宽（240 + 左右各 16）

`tools/firered-asset-converter/convert.py`：

* 新增 `BATTLE_MARGIN = 16` / `BATTLE_ASSET_W = 240 + 2×16 = 272`；
* `compose_battle_bg(ref, gfx_dir, pal_rel, width=240, hofs=0)` 泛化：
  * `col = (tx*8 + hofs) // 8`（负 hofs 在 Python 里取模正确——`-16 // 8 = -2`），
    再 `blk, c = divmod(col, 32)`、`blk % blocks` 走**屏幕块回绕**（`blocks =
    len(tilemap) // 0x800`，32×32 的图 1 块、64×32 的图 2 块）；
  * 图块内取样按 `sx = ox + hofs`、`sx % 8`（同样是负数取模）算翻转前的像素列。
* `extract_battle_terrain` 用 `compose_battle_bg(..., BATTLE_ASSET_W, -BATTLE_MARGIN)`：
  资产的第 *c* 列 = 地图的第 `c - 16` 列，**左右 16 px 就是 BG3 图里真实的相邻列**
  （不是拉伸、不是补边），`index.json` 的 `"width"` 同步写 272。
* 顺带补了 `write_battle_gen` 里缺的两个常量（`HEALTHBOX_DOUBLES_PLAYER/OPPONENT`）：
  它们原来是人手加进 `battle_gen.rs` 的，**重生成就会丢**——现在生成器自己写。

20 个 `.bin` 全部重生成：**153600 → 174080 字节**（240×160×4 → 272×160×4），
`index.json` 20 条 `width: 240 → 272`。`assets/battle_terrain/plain_evolution.bin`
（M863 的 256-hofs 视图）**不动**：它是另一条独立合成路径，`verify_battle_art.py`
照旧逐字节复核。

关键不回归：新资产的 **第 16..255 列与旧 240 宽资产逐字节相同**（20 个资源全 True），
所以 scroll 0 的屏幕一个像素都不变。

## 2. `verify_battle_art.py`：仍然 0 diffs

这个脚本是**独立复算**（不读 Rust 生成表，自己按 decomp 重合成）：

* `compose(..., hofs=0, width=SCREEN_W)` 泛化后，`hofs = -16, width = index.width`
  独立复算整幅 272 宽资产，并校验 `index.json` 的 `width`/`height`；
* 障碍物（`terrain.bin` 的 bank/翻转登记表）照旧；
* M863 的 `plain_evolution`（`hofs=256`）那条路仍走原来的写法。

`python3 scripts/verify_battle_art.py` → **`RESULT: 0 diffs`（exit 0）**，
`docs/regression-m881/verify_battle_art.txt`。

## 3. 渲染侧：所有直读 `.pixels` 的地方都改走余量

资源变宽之后，**"宽度变了但余量为 0 时画面相同"** 这件事只对走 `margin` 的代码成立；
直读 `pixels[0..]` 的地方会把整个场地左移 16 px。本轮把这些点全清了一遍：

| 位置 | 改动 |
|---|---|
| `firered-data/src/battle_bg.rs` | 新增 `pub const TERRAIN_VIEW_W: usize = 240;`、`BattleTerrainImage::margin()`（`(width - 240) / 2`）、`view_pixel(x, y)`（屏幕坐标 → 视图内的 RGBA，含 alpha） |
| `battle.rs::draw` 的 `blit_bg` | 走 `terrain_column(margin, width, x, dx)`：`(margin + x + dx).clamp(0, width-1)`；`dx` = `terrain_x()`（M877 的滚动量），scroll 0 时正好读出视图本身 |
| `battle.rs` 送出场闪光那段的 frame key | `pixels[0..3]` → `view_pixel(0, 0)` |
| `battle.rs` dex 重建背景那一层 | 源列 `margin + x`（循环从 `0..img.width` 改 `0..SCREEN_W`） |
| `double_battle.rs::draw_field` | 加 margin；burst 的 frame key 改 `view_pixel(0, 0)`；两条测试的"地形像素"改 `view_pixel` |
| `game.rs` 进化测试 | 与场地比色的那处改 `battle_view.view_pixel(200, 60)` |
| `firered-data/src/battle_gen.rs` | 20 条 `width: 240 → 272` |

## 4. EARTHQUAKE 上 oracle：两帧都 0 px

### 4.1 真机（探针）

`tools/mgba/stinger_probe.lua`（`M857_MOVE=89 M857_PP=25 M857_FRAMES=180`）dump 的
`anim=1` 首帧是 **index 127**（`docs/regression-m881/rom_earthquake_probe.tsv`，
行 129 起；ROM 自己的 `f=24129`）。逐帧量下来：

```
  index  terrain  foe  player      （内容位移；terrain −13 ⇔ gBattle_BG3_X = +13）
    129     +0    +0     +0
    130    -13    +0     +0        ← 地形的第一次写：+13，两个 mon 精灵还没动
    131    -13    +7     +7        ← 下一帧：battler 的 x2 才上屏（+7）
    132    +13    +7     +7
    133    +13    -6     -6
    134    -13    -6     -6
    135    -13    +7     +7        （之后每 4 帧一轮，振幅 13 保持 100 帧）
```

**地形领先 battler 一帧**，正是 `gSprites[].x2` 要等下一次 VBlank 烘进 OAM、而
`gBattle_BG3_X` 直接进寄存器的那条差；两个 battler 的相位**完全同步**（都是 +7/−6，
没有各晃各的）。

### 4.2 端口

两个场景，各自一场新战斗（和其它 5 个招式场景同构），共用
`rust_earthquake_anim_frame(shots, pngs, stop_frame)`：

* ROM 侧 `rom_move_anim_earthquake_scene_lines(..., press_offset=127)`，按
  `wait 127 + n` 抓帧（实测 `wait 127+k` 落在探针 index `k+128`）；
* 端口侧**按动画自己的帧号停帧**：`MoveAnim::frame` 每显示帧 +1，驱动**每一步都读
  state**（选招的那次 A 用 `drive(["a"], frames=1)`，不带 `tap` 的 13 帧空隙，
  否则一睁眼就是 frame 12），并且**校验该帧的 `terrain_x` = 13**，相位不对就报错。

| 场景 | ROM 帧 | 端口帧 | 结果 |
|---|---|---|---|
| `battle_move_anim_earthquake` | `MOVE_ANIM7_FRAME = 3` → index 131 | frame 4 | **0 px，pass** |
| `battle_move_anim_earthquake_terrain` | `MOVE_ANIM8_FRAME = 2` → index 130 | frame 3 | **0 px，pass** |

### 4.3 逐帧对照（`docs/regression-m881/frame_map.txt`）

端口帧 → ROM index 是 `N ↔ N + 127`，逐帧 0 px：

```
  端口 frame 3  ≡ rom 130 (0 px)   地形 +13 / 双方 0
  端口 frame 4  ≡ rom 131 (0 px)   +13 / +7
  端口 frame 5  ≡ rom 132 (0 px)   −13 / +7
  端口 frame 6  ≡ rom 133 (0 px)   −13 / −6
  端口 frame 7  ≡ rom 134 (0 px)   +13 / −6
  端口 frame 8..16 起与 131..134 周期重复（摇晃每 4 帧一轮）
```

两张 0 px 的对比图在 `docs/regression-m881/cmp_battle_move_anim_earthquake*.png`，
真机那两帧也在（`rom_index130.png` / `rom_index131.png`）。

### 4.4 这两张不是"都宽松过"——各自钉住不同的东西

* `battle_move_anim_earthquake_terrain`（index 130 那帧）钉的是**一帧的精灵延迟**：
  把渲染改回"当帧值"（`mon_sprite_offsets()` 而不是 `drawn_mon_sprite_offsets()`），
  该场景 **2150 px → needs_review，exit 1**；带延迟则 0 px；
* `battle_move_anim_earthquake`（index 131 那帧）钉的是**玩家那一半**：M877 之后
  玩家背面图根本不接 shake（见 §5），修之前这个场景一直是 needs_review，残差
  全落在玩家所在的那一块（bbox 49,69..103,112）。

## 5. 顺带修掉的两个渲染 bug（M877 遗留）

1. **`HorizontalShake` 的 battler 写只经 `drawn_mon_sprite_offsets` 送到屏幕**。
   `mon_shake()` 只读 `TaskMachine::Shake`（`AnimTask_ShakeMon` 家族），
   `HShakeKind::Battlers` 写的是 `battlers[].x2`——渲染侧真正拿它的是
   `drawn_mon_sprite_offsets()`（上一帧结束时的 `x2` 快照）。所以那条"一帧延迟"
   不是装饰，而是**这条摇晃上屏的唯一通路**；把两个 battler 的 x2 按当帧值画，
   真机的 index 130 就再也画不出来。
2. **玩家背面图完全不接 shake**。`battle.rs` 里敌人精灵加了
   `enemy_dash_x + enemy_shake_x`，玩家只减 `player_dash_x`——真机两个 battler 是
   同一条 `SetBattlersXOffsetForShake` 写出来的（两张脸同时 ±7），端口玩家那半边
   一直不动。修法：背面图与菜单图标两条绘制路径都加 `+ player_shake_x`。
   **这条更正了 M877 notes §2 的说法**（那里写"敌人/我方正面背面图的摇晃不用改
   渲染代码"——当时只有敌人那半边接了）。

## 6. 单测

| 单测 | 钉住的 |
|---|---|
| `battle.rs::the_player_sprite_rides_the_battler_shake`（新） | 用 CHARMANDER 的后背图做**平移搜索**定位精灵：EARTHQUAKE 第一写那一帧（drawn +7）与下一次写（drawn −6）的画面里，背面图真的画在那两个位置上（把 `+ player_shake_x` 拿掉即失败：`left: 0, right: 7`） |
| `battle.rs::terrain_blit_uses_the_margin_then_clamps`（新） | 四个地形的 `margin() == 16`、`width == 272`、`view_pixel(0/239)` 就是资产的第 16/255 列；`terrain_column` 在 ±13 的滚动内不夹边、越过余量才夹 |
| `move_anim.rs::horizontal_shake_moves_battlers_by_half_the_amplitude`（补） | 加了 drawn 断言：写落在 `x2` 的那一帧屏幕上还是旧值，下一帧才上（`(0,0,0,0)` → `(3,0,3,0)` → `(-2,0,-2,0)`） |
| `firered-data::battle_bg::every_terrain_has_a_screen`（改） | 从"240×160"改成"240 + 2×margin × 160"（余量 16） |

## 7. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1344 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/verify_battle_art.py` | **0 diffs**（exit 0） |
| oracle（15 个含战斗/场地场景，`oracle_all2`） | **全 pass、全 0 px（`battle_move_anim` 仍是 M879 就有的 182 px），exit 0** |
| ├ `battle_move_anim_earthquake` / `..._terrain`（新） | **0 px / 0 px** |
| `python3 scripts/content_regression.py` | **37/37，exit 0** |
| `bash scripts/battery.sh --out /tmp/m881/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，28 分 57 秒，exit 0** |

### 7.1 电池

`bash scripts/battery.sh --out /tmp/m881/battery`，21 个阶段串行，日志
`docs/regression-m881/battery.log`：

* **oracle**：全 **50 场景**（新增的 2 条在内）、严格模式，275 s，全 pass；
* **playthrough**：13/13，843 s；
* app/data 测试、content 37/37、boot/title/menu/field_move/level_up/dex/
  evolution/coverage（含 `--calibrate`）/四份语料核对/move_anim 全 PASS；
* 总时长 **28 分 57 秒**，`PASS: 全部阶段通过`。

（第一次跑的那份日志在 600 s 的后台超时里被掐掉了，只剩前 5 个阶段；这份是
重跑的完整记录。`battery.sh` 与 `docs/TEST_REGRESSION.md` 里的场景数也一并从
48 改成了 50。）

## 8. 还欠的 / 不确定

* **`tInitialX` 仍是各任务自己的 0**（M877 §8 未变）：招式动画里没有别的东西动
  BG3，目前等价；真接了全局 `gBattle_BG3_X` 时要一起改。
* **余量 16 是照着这条摇晃的 ±13 定的**（同 M877/M876：最大振幅 13）。更大的滚动
  会被 `terrain_column` 夹边——如果以后有招式滚得更多，`BATTLE_MARGIN` 要跟着加，
  20 个资源与 `index.json` 一起重生成（一条命令）。
* **只有 EARTHQUAKE 上了场景**：FISSURE / MAGNITUDE 也晃地形，但它们各自的其余
  部分（FISSURE 的 `fadetobg`/dirt plume、MAGNITUDE 的振幅来自威力）没验，本轮
  没做。
* **`ShakeMon` 家族的 `x2` 仍是"当帧值"**：`TaskMachine::Shake`（`AnimTask_ShakeMon`）
  在真机里写的是同一个 `gSprites[].x2`，也该有一帧延迟；端口现在只有
  `HorizontalShake` 那条走 drawn。已有的 5 个招式场景在这两种写法下都是 0 px
  （没落在相位切换帧上），所以本轮**没动**它——要钉需要再加一条"写帧"场景。
* **双打**（`double_battle.rs`）的招式动画还没接摇晃，那里的 `draw_field` 只是
  跟着改了余量。
* `crates/firered-app/src/main.rs::run_move_anim_capture`（逐帧导出预览图的那条路）
  仍用 `mon_shake()` + `mon_sprite_offsets()` 的**当帧值**，没有 drawn 延迟——
  它是给文档出图的独立渲染器，不在 oracle 的比较路径里。
