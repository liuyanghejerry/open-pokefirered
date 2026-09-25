# M968 — 三张前期 UI 场景清零（选人性别 / 起名 / 存档确认），第四张查明是**原作的随机数**

日期：2026-09-26。送出场景只剩 271 px（0.14%）之后，把注意力挪到 oracle 里那几张**小而非零**的
**前期 UI** 场景。四张追了，三张修到 **0 px**，第四张查清成因后**没有动**——理由见 §4。

| 场景 | 改前 | 改后 | 是什么 |
|---|---|---|---|
| `intro_gender` | 6 | **0** | 性别问页上 BOY/GIRL 光标的阴影 |
| `naming_screen` | 19 | **0** | 名字输入行的 ▶ 箭头，**右偏 1 px** |
| `save_prompt` | 2 | **0** | 存档确认框旁玩家精灵探出的一列 |
| `starter_yesno` | 20 | 20 | 实验室助手的**朝向**，由原作 `Random()` 决定 |

## 1. `intro_gender` 6 → 0（`game.rs:6389`）

那 6 个像素（bbox 145,75–151,85）是 BOY/GIRL 光标**右上那条阴影**上的 5 个像素 + 脚下 1 个。
原作的 `Menu_RedrawCursor`（`src/menu.c:296-304`）打印的是 `gText_SelectorArrow2` —— 字体自己的
**▶ 字形**（16×16 单元、字身在 (1,2)、阴影沿同一条对角线；`assets/font/latin_normal.bin`
码位 239），**不是手画三角形**。`draw_gender_window` 现在改用 YES/NO 窗在用的同一个
`draw_text_shadow_ls(..., "▶", ...)`，笔位 `(win_x, win_y + 1 + row*16)` —— 也就是原作
`Menu_InitCursor(win, FONT_NORMAL, 0, 1, 16, 2, …)` 的位置。

## 2. `naming_screen` 19 → 0（`game.rs:8217`）

那 19 个像素（88,52–95,60）是输入行的 ▶ **输入箭头**，恰好**右偏 1 px**。
`SpriteCB_InputArrow`（`src/naming_screen.c:1081-1090`）用 `sXPosId` 索引原作自己的
`x[] = {0, -4, -2, -1}`，而第一个回调（`sDelay` 还是 0）就把 `sXPosId` 推到 1 ——
所以**第一个姿势是 `-4`**。端口用的是那张数组的**旋转**（`[-4,-2,-1,0]`）再用同一个
`sXPosId` 索引，等于早了一个姿势。改成 `[0, -4, -2, -1]` 即对。

## 3. `save_prompt` 2 → 0（`game.rs:14824`）

那 2 个像素（126,74）/（126,76）是玩家 16×32 精灵探出状态窗外框的那一列。原作的框是
**frame 0**（朝南待机：`player.bin` 第 14 列第 18/19 行黑、第 24/25 行栗色）；oracle 的端口驱动
画的是 **frame 1**（朝北待机，第 14 列的黑往下挪一行）—— 成因是端口的 `debug_warp_to` 保留了
玩家当时的朝向（`m01_boot` 结束时他朝**上**），而 ROM 的存档是"走到卧室"那个状态（朝**下**）。
依据：地图加载本来会把头像重置成朝南 —— `ResetInitialPlayerAvatarState` 把
`sInitialPlayerAvatarState.direction = DIR_SOUTH`（`src/overworld.c:834-839`），而场上的传送
之所以能保住朝向，是因为 `TryStartWarpEventScript` 先调了 `StoreInitialPlayerAvatarState`
（`src/field_control_avatar.c:861-862`）—— 调试传送没有这一步。现在 `debug_warp_to` 在
`enter_map` 之后把朝向置为 `Down`。

## 4. `starter_yesno` 20 px：**没有改**，因为那是原作的随机数

那 20 个像素（131,157–141,160）是实验室 **Aide2 助手（11,10）的头**：端口在抓图那一刻把它放在
px/py (176,160) 朝**左**，而 ROM 的帧是同一张美术关于精灵中心**镜像** ⇒ 朝**东**。
成因：`MovementType_LookAround_Step4` 用 `directions[Random() & 3]`
（`src/event_object_movement.c:3054-3062`）**随机挑朝向**，而端口的
`NpcMovement::LookAround` 是**故意固定的**（`[Down,Up,Left,Right][i % 4]`，`game.rs:31020-31024`）。
ROM 那份存档恰好存着朝东，端口的索引给出的是朝西。

**这里没有"照着抄"的 ROM 代码**：任何确定性规则都只能靠 1/4 的运气对上某一份存档。
所以**没有**去翻那个规则（那等于给一个随机样本拟合，而且会改动所有 `LOOK_AROUND` 的 NPC）。
两条诚实的出路是：把"转身 + 停靠"建成机制，或者给 oracle 加一条排除带
（`pokecenter`/`pallet_outdoor` 已经为它们的漫游者带了这种带）—— 两条都在本片允许改的文件之外。

## 5. 数字与门控

全量 oracle（70 场景，711.6 秒）：**`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、
70/70 pass**。非零现在只剩三张：`battle_move_anim` 182、`summary_flip` 26、`starter_yesno` 20
（原来那三张 47 px 的小场景已清）。

> 注意这里有个**口径**要记住：oracle 是"每个场景在它自己的对照帧上"比一次，和 `battle_throw`
> 那种"161 帧逐帧累加"的 53848/271 px 不是一个尺子。

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1418 passed / 0 failed / 10 ignored**（没有测试需要改） |
| oracle 严格模式 | **70/70 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空 |
| 回归面 | `menu_start`、`option_menu`、`bag_open`、`pokecenter`、`map_banner`、`double_battle`、全部 `battle_*` 与开场各场景**仍为 0 px**（朝向那处改动没有波及它们） |
| 电池 21 阶段 | **全部 PASS**，36 分 15 秒（证据 `/tmp/m968/battery/`）—— oracle 70/70 严格通过、playthrough 13/13、内容回归 37/37 |

## 6. 还剩下的

* **`starter_yesno` 20 px**：上面那条随机朝向 —— 要么建模"转身 + 停靠"，要么给 oracle 加排除带。
* `battle_move_anim` 182 px、`summary_flip` 26 px（本片范围之外）。
* 送出场景那两块已定性的小尾巴：45 px（需要 OBJ/BG 分层）与 226 px（t=95 的精灵层压帧）。
