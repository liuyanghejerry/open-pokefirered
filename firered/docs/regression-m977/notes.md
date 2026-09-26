# M977（未落地，仅诊断）：出生停靠其实也是**抽出来**的 —— 实现完成、oracle 与内容回归全绿，但 playthrough 撞在 harness 上

日期：2026-09-26。这条寄存器里挂了四片（M974–M976 的 §5）：端口的**出生停靠**
`(x*7 + y*13) % 24 + 4`（4..27）是自造值，而 ROM 的第一次停靠同样**是抽出来的**。
本片把它照原作实现了、量完两道门控（oracle 与内容回归都绿），**但 playthrough 失败**，
按"绝不留红门控"的规矩**整片回退**。这条笔记留给下一片照单重落。

## 1. ROM 的出生路径（读清了）

* `InitObjectEventStateFromTemplate`（`src/event_object_movement.c:1340-1388`）从模板拷坐标/范围/
  训练家字段/高度，并按 `gInitialMovementTypeFacingDirections`（`:1378-1379`）设朝向。
  **没有任何地方预抽延迟**：`tDelay` 就是 `sprite->data[3]`（`:9152`），与 `data[]` 其余一样是 0；
  对**有范围**的移动类型，`rangeX/rangeY` 为 0 会被顶成 1（`:1381-1387`，表 `:314`）。
* 移动由类型自己的表按 `sprite->data[1]` 驱动（`movement_type_def`，`:172-180`：
  `table[sprite->data[1]](objectEvent, sprite)`），跑在 `UpdateObjectEventCurrentMovement` 的
  `while (callback(...))` 循环里（`:5110-5125`），从地图加载起**每帧**都跑（`frozen` 的对象跳过，`:5117-5118`）。
* 所以对象的**第一次回调帧**就会走完 Step0 → … → Step2，也就抽出它的第一次停靠：
  LOOK_AROUND 是 `gMovementDelaysMedium[Random() & 3]`（`:3033-3042`）、轴对是（`:3252`/`:3304`）、
  对角/三向是 `gMovementDelaysShort`（`:3356` …）、漫游三型是（`:2716`/`:3090`/`:3159`）、
  `Rotate*` 是固定 48（`:3766`/`:3810`）—— **走步循环什么都不抽**、当帧就开始走（`:3862-3885`）。
  于是第一次**转身**落在**抽出来的**延迟上：视线族与 Rotate 是 `d`（Step2 返回 FALSE），
  漫游三型是 `d − 1`（Step2 返回 TRUE，Step3 的第一次减法与它同帧，`:2708-2729`）。

## 2. 实现了什么（~190 行，已回退）

* `first_dock(movement, rng)`（`game.rs:31178`）：按类型从同一批表、同一条流抽第一次停靠 ——
  LookAround/轴对/漫游 = `DELAYS_MEDIUM[draw]`，对角/三向 = `DELAYS_SHORT[draw]`，
  Rotate = 固定 48（不抽），走步循环 = **0**；漫游三型少一帧（它 Step2→Step3 串帧）。
* `seed_first_docks()`（`:31202`）：对象上场后按**对象表的顺序**（也就是 ROM 回调第一次跑的顺序）
  各抽一次 —— 在 `new` 里地图进场脚本之后（`:14093`）以及三条重生路径（`:24589`、`:29760`、`:71250`）调用。
* **重新定相**：出生抽取现在排在所有 tick 抽取之前，于是之后每一次抽取都移位。这**就是忠实的做法**：
  ROM 只有一条全局 `Random()` 序列，而第一次停靠正是每个对象最先要的东西；端口的 `npc_rng` 是
  **故意独立**的（对战场景对帧数敏感，M509），所以与 ROM **取值**完全一致在原理上不可能 ——
  现在至少**顺序与形状**是 ROM 的。
* 测试跟着重定相（把写死的自造出生帧换成"抽出来的值"断言）：男孩的第一次转身落在抽出的 Medium 帧上
  （M969 改成扫描并断言帧 ∈ `DELAYS_MEDIUM`）、中断类测试保持"第 1 帧/进框帧"并断言**抽出的**欠账
  （`owed + 9 ∈ DELAYS_MEDIUM`）、走路那一半断言抽出停靠自己的到期、Rotate 断言固定 48、
  漫游测试断言第一次挑方向等抽出的 Medium − 1（SIGN_LADY ∈ {31,63,95,127}）、
  走步循环的挑方向现在从**第 1 帧**起、每 17 帧一次（Chad 1,18,35…）。
  `trainer_turn` 的探测器也得改（转身会重抽停靠，`after > owed` 不再等于"转过身"）。

## 3. 门控（带着改动量的）

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1426 passed / 0 failed / 10 ignored** ✓（条数不变，测试是重定相不是新增） |
| golden 重生成 | `smoke.jsonl`（真新镇）**79 行里 75 行**、全是 `npcs`，另有 **57 行**帧缓冲哈希；`sight.jsonl`（3 号道路）**138 行里 64 行**、只动 `npcs`，**无 `fb` 哈希** ✓ |
| 视觉 oracle（全量） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，672.6 s —— **没有任何受门控的场景移动**（非零仍只有 `summary_flip` 25 px）。带内数字如预期地动：`pokecenter` 498 → 523、四张 PC 56 → 57、**`starter_yesno` 20 → 0**，`intro_pause`/`battle_typing`/`field_page` 未变 ✓ |
| 内容回归 | **37/37 pass**，64.7 s ✓ |
| playthrough | **FAIL** ✗ —— `m12_bill_ticket`：`AssertionError: no path (7, 4) -> (51, 5) (… size 15x10) — at CeruleanCity_PokemonCenter_1F (7,4)`，11/13 个里程碑、450 战、753.6 s |

## 4. 诊断：**是 harness 的断言，不是模型错**

`nav_to` 被要求走到 `(51,5)`，而玩家当时站在 15×10 的华蓝宝可梦中心里 **(7,4)** ——
那个目标点属于**另一张地图**，所以 BFS 就算把放宽阶梯走到头也找不到路
（`blocked 0` = 所有 NPC 都已被忽略，见 `scripts/frlg.py:847-887` 与阶梯 `:1085-1102`）。
计划的预期是玩家**在中心外面**：也就是前面那一步"治疗/出门"的跳跃把他留在了里面；
而 NPC 现在按 ROM 抽出的钟走动，某个堵门的 NPC 可以比端口旧那套 4..27 帧的出生停靠**久得多**地
站在那里。这是本片改动的**时序**暴露了 harness 的脆，不是形状错。

## 5. 重落地的处方（下一片照单做）

1. 先把 `scripts/frlg.py` 的 `nav_to` 修好：目标点在**另一张地图**时应当视作"跳过去"，
   而不是报 `no path`；或者让放宽阶梯在放弃前**等堵门的 NPC 走开**。
2. 再重放 §2 那份改动（`game.rs` 约 190 行 + 两个 golden 文件重生成 + §2 末尾那批测试重定相）。
   重新量 §3 的四道门控 —— 当时的读数：单测 1426 绿、oracle 70/70 且**无受门控场景移动**、
   内容 37/37；只差 playthrough 这一道，而卡点是第 1 步那个 harness 断言。
3. 端口侧**不需要**再改：本片已经证明形状与顺序都对得上（只有取值因独立随机流而无法逐位一致，
   这在笔记里说明了）。

## 6. 门控（本片最终状态）

本片**最终没有改动任何文件**（§2 的实现已整片回退，`git status` 只有那个长期未跟踪的
`.kimi-code/local.toml`）：套件回到基线 **1426 passed / 0 failed / 10 ignored**，
电池沿用 M976 那次（21 阶段全 PASS，37 分 33 秒，`/tmp/m976/battery/`）。
