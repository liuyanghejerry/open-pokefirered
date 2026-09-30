# M1039 —— 落石自己的抛物线（`gRockTombRockSpriteTemplate`）

起点 `f11a5840`（M1038 的提交）。改动全部留在工作树（**未提交、未 push**）。

> **一句话结论**：ROCK TOMB 的四块石头有了自己的机器 —— `AnimRockTomb` / `_Step`
> 的抛物线（`y2 = args[1] - args[2]` 起、每拍 +3、+4、+5… 落下、越零夹 0）、
> `args[3]` 帧的保持与那一拍的销毁，**逐帧与真机 `gSprites` dump 相同**
> （创建帧 26/46/66/86、最后在屏帧 148/152/156/160、四组 y2 序列逐值一致）。
> 顺手量出并修掉一个**不是抛物线**的错：真机的石头 `y` 就停在
> `Y_PIC_OFFSET`（args[1] 只进 `data[2]`，**不加到 `sprite->y` 上**），端口过去把
> args[1] 当成了精灵自己的 y 偏移 —— 那正是"318 px 平台"（1 px 的落差）。
> 差分：ROCK_TOMB **196 519 → 91 408（−105 111，−53.5%）**，那四组
> **318/778/1305/1153 → 0/0/429/199**；`BLAST_BURN`/`HYPER_VOICE` 两条同族
> **逐值不动**。app 1508/0/11、data 321、oracle 15、内容 37/37 全绿。

---

## 1. 第 1 步：真机逐帧读数（`--monprobe`）

```
python3 scripts/move_anim_sweep.py --monprobe --moves ROCK_TOMB --frames 240 \
    --states /tmp/m1027/sweep_before/states --output /tmp/m1039/probe
```
（工具与 M1035 §4 那份旧读数同一台上、同一份 savestate；旧读数只列了槽位与前三拍，
本片把四块石头的**逐帧 x2/y2**、创建帧与销毁帧全部落表：`/tmp/m1039/rom_rocks.tsv`。）

| 槽 | 脚本那一行（ANIM_TARGET, 子优先级, args0..4） | x2 | 创建帧 | 最后在屏 | 销毁帧 | 落地 y2 | args[3] |
|---:|---|---:|---:|---:|---:|---:|---:|
| 17 | `2, 20, 12, 64, 114, 0` | 20 | 26 | 148 | 149 | 11 | 114 |
| 18 | `2, -20, 12, 64, 98, 0` | -20 | 46 | 152 | 153 | 11 | 98 |
| 19 | `66, 3, 6, 64, 82, 0` | 3 | 66 | 156 | 157 | 5 | 82 |
| 21 | `2, -3, 13, 64, 66, 0` | -3 | 86 | 160 | 161 | 12 | 66 |

逐帧 `y2`（创建帧起，四块石头的**完整**序列；`/tmp/m1039/rom_rocks.tsv` 有全表）：

```
slot17  f26..f148 (-52,-49,-45,-40,-34,-27,-19,-10,0,11) 然后 11 一直到 f148
slot18  f46..f152 (-52,-49,-45,-40,-34,-27,-19,-10,0,11) 然后 11 一直到 f152
slot19  f66..f156 (-58,-55,-51,-46,-40,-33,-25,-16,-6,5)  然后  5 一直到 f156
slot21  f86..f160 (-51,-48,-44,-39,-33,-26,-18,-9,1,12)  然后 12 一直到 f160
```

读数对得上原文 `battle_anim_rock.c:715-744` 的每一行，也把三件事量死了：

* **创建帧就跑了第一拍**：f26 的 `d0=4`、`d3=-61`（= `-args[2]+3`）、
  `y2 = args[1] - args[2] = -52` —— `CreateSpriteAndAnimate` 把 init 交出去之后
  同一帧的 `AnimateSprites` 又调了一次（现在挂的是 `AnimRockTomb_Step`）。
* **落地值 = `args[1] - 1`**，不是 `args[1]`：累加器走到 `-1` 时写 `y2`，
  再 `+= 12` 越零、夹 0；之后保持段**不再写 y2**。
* **寿命 = `args[3] + 9` 拍**：十拍抛物线（含创建帧）＋ `args[3]` 拍保持，
  第 `args[3] + 10` 拍 `--data[1]` 到 0 才销毁（123/107/91/75 帧，四块全中）。
* `invisible`：init 置 TRUE、创建帧那一拍就置回 FALSE，**没有一帧是不可见的**
  （探针每一行 `inv=0`），端口本来就没有这个字段，不需要新通道。

### 1.1 顺手量出来的第二处错（不是抛物线）

M1035 §4 记的"每组 318 px"不是相位、也不是抛物线没建模的全额：真机的
`sprite->y` 在整个生命里**恒为 52 = `Y_PIC_OFFSET`**，`args[1]` 只进 `data[2]`
（`Cmd_createsprite` 用 `GetBattlerSpriteCoord(target, Y_PIC_OFFSET)` 放精灵，
`AnimRockTomb` 只写 `x2`）。端口过去把 `args[1]` 当成精灵自己的 y 偏移，于是石头
被画在 `Y_PIC_OFFSET + 12 + y2`，比真机低 12 px —— **恰好等于真机落地 `y2 = 11`
的位置差 1 px**，所以那 11 帧"平台"看着只有 318 px 而不是一整块石头。

像素级的证据（改前，`rom 036` ↔ `port 035`，都是"落地"状态）：真机石头的
不透明像素落在 y 50..73、端口落在 y 51..73，**逐列相差正好 1**；改后两侧
逐像素 0（§4）。所以 `init_offsets()` 必须给出 `(args[0], 0)` 而不是默认的
`(args[0], args[1])` —— 这是本片第二处必改。

---

## 2. 实现

| 文件 | 一句话理由 |
|---|---|
| `crates/firered-app/src/move_anim.rs` | 新增 `SpriteMachine::RockTomb { base, acc, accel, hold, y2, init }`（`step()` 的抛物线 + 夹 0 + 保持倒计时、`offset()` 的 `(0, y2)`、`init_offsets()` 的 `(args[0], 0)`），`sprite_machine` 里 `gRockTombRockSpriteTemplate` 的入口把**创建帧那一拍**先跑掉（`acc = -args[2] + 3`、`accel = 4`、`y2 = args[1] - args[2]`）；另加一支逐帧单测 |
| `scripts/move_animation_differential.py` | 模型同步：`sprite_machine` 的 `["rock", base, acc, accel, hold, y2]` + `sprite_step` 的同一支（第 1 层逐招对拍盯 Rust↔模型） |

**没有**动渲染器、没有动闸门、没有碰别的模板。

* **`StartSpriteAnim(args[4])` 不需要新通道**：四处的 `args[4]` 都是 `0`，
  真机模板的 `anims = sAnims_BasicRock`（6 个变体：Biggest…Smallest，
  `battle_anim_rock.c:192-200`）—— `0` 就是"最大的那块"，也正是端口
  `AnimsSprite.variant` 的默认值（`tg.variants[0]`）。换句话说：这条调用在
  ROCK TOMB 的四次调用里都是恒等的，端口现有的默认行为已经等价；
  只有别的招式（如 `gAncientPowerRockSpriteTemplate` 的调用点）才会用非 0 的变体。
* **子优先级没有建模**（端口本来就不建模）：见 §7.1 的遗留。

---

## 3. 单测

新增 `move_anim::tests::rock_tomb_rocks_fall_on_their_own_parabola`
（`crates/firered-app/src/move_anim.rs`）：跑真招 `Move_ROCK_TOMB`，按 `args[0]`
认出四块石头，逐帧收 `(x, y, offset)`，断言

* **创建帧 / 最后在屏帧** 26/46/66/86 与 148/152/156/160（真机 `gSprites` dump）；
* **十拍抛物线逐值**（四组各自的序列，含 `-52…11`、`-58…5`、`-51…12`）；
* **夹 0 那一拍之后**每一拍的 `y2` 都等于落地值（保持段不写 y2）；
* **寿命 = `args[3] + 9`**（123/107/91/75 帧）；
* **放置**：`sp.x = args[0]`、`sp.y = 0`（args[1] 不进 y），`offset().0 == 0`。

它也顺手钉住"创建帧就有第一拍"：`ys[0] = args[1] - args[2]`（不是 0）。

---

## 4. 差分（`--frames 240`，同一份 savestate）

```
python3 scripts/move_anim_sweep.py --moves ROCK_TOMB,BLAST_BURN,HYPER_VOICE \
    --frames 240 --states /tmp/m1027/sweep_before/states --output /tmp/m1039/sweep_{before,after}
```

| 招式 | 真机帧 | 端口帧 改前 → 改后 | **`--align 1`** 改前 → 改后 | **`--align 0`** 改前 → 改后 |
|---|---:|---|---:|---:|
| ROCK_TOMB | 173 | 161 → 162 | **196 519 → 91 408（−105 111，−53.5%）** | **292 153 → 205 426（−86 727，−29.7%）** |
| BLAST_BURN | 113 | 111 → 111 | 625 820 → 625 820（**0**） | 未变 |
| HYPER_VOICE | 104 | 106 → 106 | 350 632 → 350 632（**0**） | 未变 |

两个口径都写：`--align 1` 是**精灵通路**自己的口径（当帧就画，M1036 §3），
`--align 0` 是**立绘通路**的口径（`drawn_offsets` 慢一 tick）——ROCK TOMB 两侧都降。
（`--align 0` 那一列是用工具自己的 `vo.load`/`diff_px` 在同一批 PNG 上重算的，
脚本与逐帧表在 `/tmp/m1039/align0.txt`；M1036 §3 记的改前 292 153 复现得到，
说明口径没跑偏。）

**那四组"改后还剩"的像素（本片的目标）**：四块石头各有一组"落地 → 下一块出现"
的窗口，改前/改后（`--align 1`，逐帧表在 `report.json`）：

```
rom 27..35  抛物线九拍   改前 699/767/842/905/914/914/914/895/716  → 改后全 0
rom 36..46  石头1 平台   改前 318 × 11 帧                          → 改后全 0
rom 47..55  抛物线九拍   改前 1017…1176                            → 改后全 0
rom 56..66  石头2 平台   改前 778 × 11 帧                          → 改后全 0
rom 67..75  抛物线九拍   改前 1277…1442                            → 改后 0（rom 73 起有 16/136/319 的尾）
rom 76..86  石头3 平台   改前 1305 × 11 帧                         → 改后 429 × 11
rom 87..95  抛物线九拍   改前 1684…1524                            → 改后 708…746
rom 96..106 石头4 平台   改前 1153 × 11 帧                         → 改后 199
```

即作业单点名的那四个数 **318 / 778 / 1305 / 1153 → 0 / 0 / 429 / 199**；
剩下的 429 / 199 不是抛物线（§7.1：石头 3 与对手立绘的**前后关系**）。

另外 `rom 122..161` 那一段的 ~2 400 px/帧 **不是**石头的账：红 X（`gRedXSpriteTemplate`
的 25 帧 vs 真机 51 帧，§7.2）与 ShakeMon 的尾巴，本片没碰（改后 1 905…1 965 ——
那块区域里也压着石头，所以降了几百像素，红 X 本身逐值不动）。

---

## 5. 门控

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1508 passed / 0 failed / 11 ignored**（基线 1507 + 本片那支） | `/tmp/m1039/app_final.log` |
| 单测 data | `cargo test -p firered-data --lib` | **321 passed / 0 failed** | `/tmp/m1039/data_final.log` |
| 3 招差分 | `move_anim_sweep.py --moves ROCK_TOMB,BLAST_BURN,HYPER_VOICE` | §4 | `/tmp/m1039/sweep_{before,after}/report.json` |
| 真机探针 | `move_anim_sweep.py --monprobe --moves ROCK_TOMB` | §1 | `/tmp/m1039/probe/rom/ROCK_TOMB.sprites.tsv`、`/tmp/m1039/rom_rocks.tsv` |
| 端口逐帧时间线 | `cargo test -p firered-app --lib m1035_trace -- --ignored --nocapture` | 石头 26/46/66/86 出生、每拍 `d(0,y2)` 与真机同、端口帧数 161 → 162 | `/tmp/m1039/trace_{before,after}.txt` |
| oracle 15 | `visual_oracle.py --scenes bedroom,battle_turn,…` | **15/15 pass、逐张 0 px**、`strict_ok`、`calibration_ok`、`needs_review=[]`（墙钟 172.7 s） | `/tmp/m1039/oracle15/report.json` |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1039/content` | **37/37 pass**、exit 0 | `/tmp/m1039/content/report.json` |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**：第 1 层 `356 moves, frames + SFX identical`（Rust↔模型同步的证据）、第 2 层 30 招对 .s、第 3 层 347 ids、第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)`（与基线同；这层数的是 `cmd_createvisualtask`，本片没动） | `/tmp/m1039/selftest.log` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1039/battery` | **全部阶段 PASS、30 分 27 秒**；`oracle` 901 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **326 s / 18/18**（battles 506 / whiteouts 7，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1039/battery/`，日志 `/tmp/m1039/battery-run.log` |

15 张场景（逐张 0 px）：`bedroom · battle_turn · battle_move_anim · _pound · _sting ·
_watergun · _growl · _jumpkick · _stringshot · _earthquake · _earthquake_terrain ·
_fissure · battle_throw · battle_oak_page · battle_transition`。

**构建时间线**：`sweep_before` 跑在 HEAD（未改动）的二进制上；`sweep_after`、
`trace_after`、单测、oracle、内容回归都跑在**同一份最终源码**上；`--selftest` 排在
最后（M1025 §7.2：它会把 release 二进制打回无 feature 版，所以现在
`target/release/firered-app` 是无 feature 的那一份）。

---

## 6. 坑 / 与作业单预期不符

1. **作业单说"渲染器写 x2/y2"没错，但 y 的入口不只在 `offset()`**：真机的
   `args[1]` **不进** `sprite->y`。只加 `offset()` 会把石头整体再压低 12 px，
   平台帧从 318 变成 ~470/帧（更差）。必须同时给 `init_offsets()` 返回 `(args[0], 0)`。
2. **动画长度会跟着变**（端口帧数 161 → 162，`done` 落在第 162 拍）：
   石头是**被计数的精灵**（`Cmd_createsprite` 的 `gAnimVisualTaskCount++`），
   它活到第 `args[3] + 9` 拍就把收尾的 `waitforvisualfinish` 一起拖住
   （端口最后一颗石头第 161 拍死、闸门第 162 拍放行）。
   工具的 `n_compared` 因此从 161 长到 162（尾部多比一帧）——总数里已经含它。
3. **`--align 0` 的"改前"是 M1036 §3 记的 292 153**，本片用同一批 PNG 重算复现得到，
   说明那条口径的两侧数字可比。

---

## 7. 遗留

1. **石头 3 的"前后关系"**（剩下的 429 / 199 px）：真机里对手的立绘**盖在**石头 3
   上面一部分。像素证据（`rom 120` ↔ `port 119`）：131 个像素"端口有石头、真机是
   立绘的颜色"（`(128,144,168)`/`(136,192,208)` = 那只水系的蓝），**反向 0 个**
   —— 石头的形状与位置都对（对整块区域做过平移搜索，最优位移是 `(0,0)`，
   残差就是那 199 px）。石头 3 的 `createsprite` 是那条**唯一带 `ANIM_TARGET` 标志**
   的（`ANIM_TARGET, 66`；按 `Cmd_createsprite` + `GetBattlerSpriteSubpriority`
   —— `battle_anim.c:372-393`、`battle_anim_mons.c:1908-1921` —— 它的子优先级是
   对手的 40 − 2 = 38，其余三块是攻击方的 30 − 2 = 28），所以这条账是**招画精灵与
   立绘的前后关系**，不是落石机器：端口把动画层整个画在立绘之上，没有逐精灵的
   `subpriority`。**哪一侧该在前本片没定案**（28 那三块与 38 那块在"谁在前"上给不出
   同一个答案，得再单独量一台探针）；要清它得动渲染器的 OAM 排序
   （M1036 §8.2 的 BG3 那条也挂在同一片里），按边界没碰。
2. **红 X（`gRedXSpriteTemplate`）的寿命**：端口的 25 帧默认 vs 真机的 51 帧
   （`DestroyAnimSpriteAfterTimer` + `args[4] = 50`）—— 动画总长 163 vs 真机 173 的
   差就是它（端口第 147 拍红 X 就没了，只有 ShakeMon 任务拖到 162）。本片没动。
3. `battle_transition_trainer` 那 2 px 旧账仍挂着。

---

## 8. 证据（`/tmp/m1039/`）

| 路径 | 内容 |
|---|---|
| `rom_rocks.tsv` | §1 的四块石头逐帧 `(x2, y2, d0..d3)` + 创建/销毁帧汇总 |
| `probe/` | `--monprobe` 的完整目录（真机 `ROCK_TOMB.sprites.tsv` + 端口那一侧） |
| `trace_before.txt` / `trace_after.txt` | 端口逐帧时间线（改前 / 改后），§1 的端口侧对照 |
| `sweep_before/` / `sweep_after/` | §4 的两趟差分（含两侧 PNG 与逐帧 `report.json`） |
| `align0.txt` | §4 `--align 0` 那一列的重算脚本输出 |
| `oracle15/`、`content/`、`selftest.log`、`app_final.log`、`data_final.log` | §5 其余门控 |

**没有**提交、**没有** push；**没有**跑 `scripts/battery.sh`；**没有**跑 `cargo fmt`；
mGBA 全程串行；没有碰 `.kimi-code/local.toml` / `save.json` / `playthrough*`。
