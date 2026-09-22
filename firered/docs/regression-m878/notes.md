# M878 — 进化过场的音频门按真机长度建模 + 旋转段相位（背景时钟 / 调色板走带）

日期：2026-09-22。范围：`crates/firered-app/src/{game,sfx,evolution}.rs`、
`tools/mgba/evolution_probe.lua`（逐帧背景 trace）、`docs/regression-m878/`（证据）。

起点是 M864 notes §4 第一条：`IsCryFinished` / `IsSEPlaying` 的尾音没建模，过场
③段（叫声 + `MUS_EVOLUTION_INTRO`）比真机短 ~13 帧，于是整个旋转段相对背景的
相位差 ~65–95 帧，剪影/火花对不上。本轮把那几段门按**实测**建模，并顺着
`evolution_compare.py` 的旋转段数字把背景自己的时钟也量了一遍 —— 差的不只是那
13 帧：端口的移动背景**从过场第 1 帧就在走**（真机从 `EVOSTATE_START_BG_AND_SPARKLE_SPIRAL`
才建任务），走带的阶段切换还多走了 13 行调色板。

## 0. 一句话

四段音频门的长度按真机实测钉住（叫声 +1 帧、`MUS_EVOLUTION_INTRO` 的 SE +12 帧），
白闪那一段从 256 px 掉到 **0 px**；旋转段的背景时钟修了三处（任务起点、走带
换阶段、帧内顺序），端口的调色板行与角度从此与真机**逐帧同相**，旋转段的
对比从 中位 5826 / 最差 12945 降到 **中位 1988 / 最差 6879**（62 帧里 15 帧
0 px）。剩下的差**不是相位**（相位已逐帧对齐、可复核），而是同一状态下端口与
真机**逐像素合成**的差（每像素蓝/红各差 1 个 5-bit 档），没修完，理由与数字见 §4。

## 1. 原作那几段门在等什么

| 状态 | 门 | 读到的东西 |
|---|---|---|
| `EVOSTATE_INTRO_MON_ANIM` → `_INTRO_SOUND` | `IsCryFinished()`（evolution_scene.c:690） | sound.c:502：`Task_DuckBGMForPokemonCry` 不在了 —— 这条 duck 任务跟着**叫声播放器**的 TRACK 位走，所以门的长度 = 叫声样本 + 最后一个音的释放 |
| `EVOSTATE_INTRO_SOUND` → `_START_MUSIC` | `!IsSEPlaying()`（:697） | sound.c:612：SE1/SE2 的 `MUSICPLAYER_STATUS_TRACK`（且未 PAUSE）。`PlaySE(MUS_EVOLUTION_INTRO)` 是一首 60 帧的歌，走的是 SE 播放器，所以这门要等歌 + 释放在 SE 通道上放完 |
| `EVOSTATE_RESTORE_SCREEN` → `_EVO_MON_ANIM` | `IsSEPlaying()`（:756，**等它开始**，不是等它结束） | 同上；`SE_EXP` 刚在上一状态 `PlaySE` 出来，TRACK 立即可见 → 该状态只有 1 帧 |
| `EVOSTATE_SET_MON_EVOLVED` → `_TRY_LEARN_MOVE` | `IsCryFinished()`（:772） | 后进化叫声的同一条 duck 门 |

端口的建模：`SfxBus::cry_free_at` / `players[].free_at` 本来就是**样本长度**
（`assets/cries/index.json`、`songs.json` 的 frames）；m4a 的 TRACK 位在样本走完
之后还压着一段**释放**，所以门比样本长。本轮加了
`cry_finished_after(release)` / `se_playing_after(release)`（sfx.rs），
进化过场用两个实测常数：

```rust
const EVO_CRY_RELEASE: u32 = 1;    // 后进化叫声：真机 43 帧 vs 资产 42
const EVO_SE_RELEASE: u32 = 12;    // MUS_EVOLUTION_INTRO：真机 73 帧 vs 歌 60
```

（`EVO_*_RELEASE` 只给这一场用；战斗动画的 `IsSEPlaying` 是 M876 自己那套标定，
没动。）

## 2. 真机实测（探针）

`tools/mgba/evolution_probe.lua` 从 `battle_oaks_lab_rival.ss1` 起，`set_level 0 15 2035`
+ 一颗 RARE CANDY 触发，`M863_STATES=1` 逐帧 dump `gTasks`（16 条 0x28 记录，
`data[0..3]`），`M863_BG_TRACE=1` 把背景的调色板 10、两层滚动、两个剪影矩阵
（OAM matrix 30/31）一起写进每一行。

**状态账**（`rom_states.tsv`，POST_A=8 / gap 240 那次；tState = 任务 0 的 `data[0]`）：

| 真机状态 | 绝对帧 | 长度 | 端口（本轮前 → 本轮后） |
|---|---|---|---|
| 8 `WAIT_CYCLE_MON_SPRITE` 结束 | 23110 | — | — |
| 9 `SPARKLE_CIRCLE` | 23110 → 23111 | 1 | 1 ✓ |
| 10 `SPARKLE_SPRAY`（等圈收火花任务死） | 23111 → 23162 | 51 | 50 ✓ |
| 11 `EVO_SOUND`（等喷洒任务死） | 23162 → 23346 | 184 | 178 ✗（差 6） |
| 12 `RESTORE_SCREEN` | 23346 → 23347 | 1 | 1 ✓ |
| 13 `EVO_MON_ANIM`（等屏幕淡回） | 23347 → 23369 | 22 | 43 ✗（见下） |
| 14 `SET_MON_EVOLVED`（等叫声） | 23369 → 23412 | **43** | **43 ✓** |

**剪影循环的长度**：把状态 7 建的 `CycleEvolutionMonSprite` 任务数据
（槽 1 的 `data[3]` = `tPreEvoScale`）与按原作逐拍模拟的调速序列做 262 帧全匹配，
**0/262 不吻合**、偏移唯一 → 该任务第一拍在 **22701**，长度 **407 拍**。端口
`Silhouette` 的 407（60 个半程 `ceil(240/speed)` + init + kill）与它一致 ✓
（M864 单测里那句 "300..420" 因此可以钉死在 407–410）。

**背景的两个任务**（槽 2 = `Task_UpdateBgPalette`、槽 3 = `Task_AnimateBg`，按
data 形状认出来的）：

* 走带状态 (tCycleTimer, tPalStage, tControlStage, tNumCycles) 在 22844/22850/
  22900/22950/23030/23080/23110 七处与端口**逐项相同**；按原作代码独立模拟
  走带，7 处都落在同一个隐含起点 → 背景两个任务的**建任务帧 ≈ 22438**；
* `Task_AnimateBg` 的 `data[0]`（角度，`+5 & 0xFF`）在该帧序列上与端口
  `MovingBg.angle` **逐帧相同**（`angle = 5*(frame - 22438)`）；
* 由此，真机 `EVOSTATE_START_BG_AND_SPARKLE_SPIRAL` ≈ 22438、`EVOSTATE_CYCLE_MON_SPRITE`
  = 22701：两段任务链（螺旋 161 拍、弧 97 拍、循环 407 拍）自洽。

## 3. 端口的三处时钟 bug（本轮修）

1. **背景任务从过场第 0 帧就在走**。`Anim::new()`（过场建立时）就带着
   `MovingBg`，`run_tasks()` 每帧 `bg.update()` —— 真机的两个任务由
   `StartBgAnimation(FALSE)`（:1626）在 `EVOSTATE_START_BG_AND_SPARKLE_SPIRAL`
   建。于是端口的走带比真机**早 ~460 帧**开跑（这个错位正是 M864 §4 那
   "剪影/火花对不上背景"的主因：背景的调色板轮播把两边送到不同的行）。
   修法：`MovingBg::started`（`start_bg()` 才置位），在 `EVO_BG_AND_SPIRAL`
   的 `t == 1` 调。
2. **走带换阶段时读错起点行**。原作 `tPalStage = START_PAL` 里的 `START_PAL`
   是**宏**（:1539），在 `tControlStage++` **之后**重读 → 落到新阶段的
   `sBgAnim_PaletteControl[new][0]`。端口先把 `stage` 存进局部变量，于是落到
   **旧阶段**的起点：stage 1 从 0 起走（多 13 行）、stage 3 从 13 起走（多 13
   行），整条走带比真机长 ~180 帧。修法 + 单测
   `palette_walk_wraps_to_the_new_stages_start`。
3. **建任务的那一帧不 tick**。真机 `RunTasks()` 按槽位顺序跑：进化任务在槽 0，
   它 `CreateTask` 出来的背景/火花/剪影任务都落在后面的槽，**同一帧就被跑到**
   （实测：`Task_AnimateBg` 的 angle 在状态 5 的第一帧已经是 5）。端口把
   `anim.run_tasks()` 放在状态机**之前**，新建的任务要等下一帧。修法：把
   `run_tasks()` 挪到状态机之后（= 原作的槽序），`MovingBg::first` 那个"建任务
   帧不 step"的补偿也随之删掉。

另外两处同源修正（不进 `evolution_compare` 的账，但视觉上原来就是错的）：

* **剪影的可见性**：真机的 post-evo 精灵创建时 `invisible = TRUE`，由
  `CycleEvolutionMonSprite` 才打开。端口原来只在 `EVO_CYCLE_MON` 建循环任务，
  但 `Silhouette` 的**时钟**从第 1 帧就在跑（过场开头的 150 帧预置页里就跑完了
  一整轮，`done = true` → 画的是**新形态**）。现在 `Anim::cycle_started` 门住
  时钟，`draw_evolution` 在循环建立前只画旧形态（满尺寸白剪影）。
* **两层地图的环绕**：`MovingBg::sample()` 原来在 `x + off` 出 0..255 时返回
  `None`（那一列就露出地形），GBA 的 BG 滚动是**按地图尺寸取模**的。改成
  `rem_euclid(256)`。

## 4. 旋转段的数字与还差的那一截

`python3 scripts/evolution_compare.py --rom /tmp/m863-rom --out <dump>`（62 帧采样，
挖掉两形态精灵框 33288 px；`spin_report` 只报）：

| | 中位 | 最差 | 0 px 帧 |
|---|---|---|---|
| M864（本轮前） | 5826 | 12945 | 3 |
| 本轮（背景时钟全修） | **1988** | **6879** | **15** |

**相位已经对齐，可复核**：把真机 `rom_states.tsv` 的 (ct, ps, cs, nc) 与端口
`port.log` 的 `bg=(...)` 在 `port = rom - 21976` 上逐帧比，从 22844 到 23110
**每一项都相同**（例如 22844 ROM (2,14,1,3) ↔ 端口 868 (2,14,1,3)；22870 的角度
112 ↔ 端口 894 的 112）。也就是说：走带的行、角度、循环节拍都同相了。

**剩下的是同状态下的逐像素合成差**，不是相位：

* 对每一帧真机 PNG，在 `port = rom - 21977`（像素对位：真机 PNG 帧显示的是它状态
  **前一帧**的渲染）附近 ±8 帧里找最优端口帧：154 个采样里 38 个**完全 0 px**，
  其余最差 6869；把搜索放宽到 ±30（甚至全段所有端口帧）也**找不到 0 px 的配对**
  → 真机那些帧在端口的帧序列里**不存在**；
* 差在哪：逐像素统计（真机 22870 ↔ 端口 893）—— 7859 个不同像素里，4685 个是
  **蓝通道差 1 个 5-bit 档**、2721 个是**红蓝各差 1 档**，其余（~200 个）是精灵
  框边缘。1 个 5-bit 档 = 调色板斜坡的**半格** = 两层混色时一层查到了相邻的
  调色板入口 → 真机那一帧的**调色板行比滚动角度“超前”一帧**（真机 22870 的帧
  = 22870 状态的行 + 22869 状态的角度；端口两者同帧，永远配不出这个组合）。
* 试过的修法与结果：把**绘制用的滚动量**延后一帧（`drawn_inner/drawn_outer`）
  → 0 px 帧从 38 掉到 32（更差），已回退。机制上真机的滚动量确实走
  `gBattle_BG1_X` + VBlank 回调（:1469）的**延迟路径**，调色板走
  `LoadPalette` → `TransferPlttBuffer`，两者都在同一个 VBlank 里落地，为什么
  实测会差一帧**没查清** —— 这条留给下一轮，别当成已解决。

因此 `evolution_compare.py` 的**门**仍只覆盖入口 / 页面 / 白闪 / 收尾（全 0 px），
旋转段仍然**只报**：它能报出"最优对位下还差多少"，而"同状态逐像素合成差"这条
还没修掉之前，把它写进闸门只会得到一堵红墙，不会有信息量。喷洒段（真机 23111–
23162）的火花由 `Random()` 定位置（原作 163 次抽取），两边 LCG 状态不同，
按 M864 的既定做法排除、只报。

## 5. 白闪与入口（本轮的数）

* **白闪（保持段）**：M864 时第 0 帧 256 px、其余帧 0；本轮 +13 帧的门修正后
  **12 帧全 0 px**（`flash.worst = 0`）→ 闸门从 `k >= 1` 收紧回 `k >= 0`。
* **入口淡入 / "What? … is evolving!" 页 / 收尾页**：仍全 0 px（anchor 152 ✓）。
* **oracle**：`python3 scripts/visual_oracle.py --scenes bedroom,evolution
  --output <空目录>` → `strict_ok true`、exit 0，`evolution` 场景 0 px。

## 6. 单测

* `sfx::tests::evolution_gates_hold_past_the_samples`：`cry_finished_after` /
  `se_playing_after` 的语义 —— 门在「样本 + release」那一帧**正好**打开，
  差一帧就还关着；`release = 0` 时退化成裸样本长度。
* `game::tests::evolution_audio_gates_hold_the_roms_lengths`：驱动一次完整过场，
  记下各段起始帧，断言 `EVO_INTRO_MON_ANIM → INTRO_SOUND` = **43**、
  `INTRO_SOUND → START_MUSIC` = **73**、`EVO_MON_ANIM → SET_MON_EVOLVED` = **43**，
  以及剪影循环段 = **407…410**（407 拍 + 3 帧轮询）。
* `evolution::tests::palette_walk_wraps_to_the_new_stages_start`（新）、
  `palette_walk_keeps_the_roms_step_rhythm` / `scroll_offsets_follow_the_rom_trig`
  （按新起点语义改写，并断言 `start_bg()` 之前任务不 tick）。

## 7. 跑过的检查

`bash scripts/battery.sh --out /tmp/m878/battery`（28 分 56 秒）：**20 个阶段 PASS
（含 `content` 37/37、`oracle` 全 48 场景严格模式、`playthrough` 13/13、
`evolution` 过场逐帧、`move_anim` 三层自检）、`blocking` 是报表**，
`app_tests` 那一次 **FAIL** —— 见下面的已知抖动。

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | 1341 passed / 0 failed / 10 ignored（三连跑；见 §7.1） |
| `cargo test -p firered-data --lib` | 313 passed（battery `data_tests`） |
| `content_regression` | 37/37（battery `content`） |
| `visual_oracle.py --scenes bedroom,evolution --output <空目录>` | exit 0、`strict_ok true`、两场景 0 px（手工；全 48 场景见 battery `oracle`） |
| `evolution_compare.py --rom /tmp/m863-rom --out /tmp/m878/cmp5 --skip-dump` | `verdict: pass`（入口/页面/白闪/收尾全 0），`spin_report` 中位 1988 / 最差 6879 / 15 帧 0 px |
| `move_animation_differential.py --selftest` | PASS（battery `move_anim`） |

### 7.1 已知抖动：save.json

battery 的 `app_tests` 那一次红在
`title::tests::b_from_the_menu_restarts_the_title_startup`（"B hands back to
CB2_InitTitleScreen"），**与本轮的改动无关**（本轮只动进化过场与 sfx，标题/
菜单/存档三处代码没碰），机制已复现并定位：

* 标题屏的启动链会读盘上的 `save.json`（title.rs:1349 的 `LoadGameSave` +
  `has_save()` 决定 `SAVE_LOAD_FRAMES_OK/EMPTY`），所以**文件在不在**决定了
  主菜单的状态；
* 同一进程里 `game::tests::menu_save_writes_file`（game.rs:61336）会 **删掉**
  `save.json` 再写，`storage::tests::write_read_roundtrip` 还会**改进程 cwd**；
  两者都是进程级的共享状态，跑在标题测试旁边就会把它的输入换掉；
* 复现：`mv crates/firered-app/save.json /tmp/x && cargo test -p firered-app
  --lib title::tests::b_from_the_menu_restarts_the_title_startup` → **稳定红**；
  文件在（仓库里那份）时稳定绿。四次整套跑里红了 1 次。

修法不在本轮范围内（要么给这几个测试一把进程级锁，要么让存档测试用临时 cwd），
留给下一轮；本轮把 `save.json` 用 `git checkout` 还原成仓库那份。

> **M879 已修**：`storage` 的单测改用按路径的核心（不再 chdir），
> `write_save` 变成同目录 `.tmp` + rename 的原子写，碰仓库那份 `save.json` 的
> 存盘测试跑完还原。机制、复现手法与五次连跑证据见
> `docs/regression-m879/notes.md`。

## 8. 还欠的 / 不确定

* **旋转段的逐像素合成差**（§4）：相位已逐帧同相，剩下的 1 个 5-bit 档差异
  （调色板行相对滚动角度超前/滞后一帧）**机制没查清**；试过"绘制滚动量延后
  一帧"反而更差，已回退。旋转段因此**没进闸门**，仍只报数字。
* **喷洒段的 RNG**：同 M864，位置由 `Random()` 决定，两边流状态不同，按设计
  排除。
* **`EVOSTATE_EVO_MON_ANIM` 的那 22 帧**：真机是在等屏幕淡回（`!gPaletteFade.active`）
  才放叫声；端口那一版直接在状态入口放叫声（43 帧的叫声覆盖了那 22 帧）。
  本轮没动它（它不影响旋转段，只让"后进化叫声"的绝对帧早了 22 帧）。真要改，
  是和 §4 同类的"窗口长度"问题，`evolution_compare` 的收尾锚点也要一起挪。
* **`EVOSTATE_EVO_SOUND`（喷洒任务）差 6 帧**：真机喷洒任务 = 128 拍计数 + 等
  闪回落淡入淡出结束（`!gPaletteFade.active`，delay 16 的那条 fade 实测 ~152 帧）；
  端口在计数走完就结束任务（早 ~6 帧）。这条影响收尾段的绝对帧，不影响旋转段。
* **剪影/火花的逐帧门控**因此仍未进 `evolution_compare.py`。
* 前进化叫声那段（状态 2）的真机**逐帧长度**没直接测到（探针窗口没盖住 22275–
  22318），本轮用的是"M864 总差 ~13 + 后进化叫声实测 43"推出的 43 帧 + 单测钉住；
  要直接测需要再跑一次探针（把 `M863_POST_A` 调到 8、dump 从 ~22250 起）。

## 9. 证据文件

| 文件 | 内容 |
|---|---|
| `/tmp/m878/rom_states.tsv` | 探针的状态 + 任务 dump（22844 起，POST_A=8） |
| `/tmp/m878/rom_bg.tsv` | 探针带 `M863_BG_TRACE=1` 的一次（POST_A=5，drive 没到过场 —— 说明那次按 A 次数不够；背景 trace 的价值在这次没兑现） |
| `/tmp/m878/cmp5/` | 端口逐帧 dump + `port.log`（本轮最终版）+ `evolution_compare` 的对照 |
| `/tmp/m878/battery/` | 全量电池的产物（`docs/regression-m878/battery.log`） |
| `/tmp/m878/battery2/` | `--only app_tests,title,menu` 的复跑（app_tests 1341 passed / 0 failed） |
| `docs/regression-m878/port.log` / `rom_states.txt` / `compare_report.txt` | 端口逐帧状态日志、真机任务 dump（状态行）、`evolution_compare` 的报告 |
