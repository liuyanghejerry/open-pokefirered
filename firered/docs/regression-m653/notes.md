# M653 — PC 存储系统的进场/退场帧表（真机 · 逐帧）

量的是**原作 ROM**（`assets/1636 - Pokemon Fire Red (U)(Squirrels).gba`，headless mGBA）里
从「在宝可梦中心对着 PC 按 A」到「箱子画面稳定」的全过程，以及退出时的反向过程；
顺手量了图鉴页（第二项，部分完成，卡点见 §5/§6）。

## 0. 方法与工具

- 探针：`firered/tools/mgba/storage_probe.lua`（入口+出口）、`firered/tools/mgba/dex_probe.lua`（图鉴）。
  两者都从 savestate `/tmp/vo-m650/states/viridian.ss1`（维里迪安 (24,36)）出发。
- 逐帧采集：**每一帧**一张 PNG + 整块 512 字节 PLTT（`0x05000000..0x050003FF`）+ 玩家格坐标；
  按键在采集循环**内部**按下，所以帧表没有空洞（早先版本用 `tap()` 会吃掉 4 帧，已改）。
- 淡变 y 还原（离线）：A 按下前先快照一张「未淡变」的场地调色板 `P`；对每一帧求唯一的
  `y∈0..16`，使得对 256 个调色板项逐项满足 `n = v - ((v*y+15)//16)`（向黑）或
  `n = v + (((31-v)*y+15)//16)`（向白）。实测 `err=0`（256 项全中）的帧才算命中，因此 y 无歧义。
- 屏上内容用截图（亮度 / 非黑行数 / 光标色的像素计数）判读。

### 路线（顺带确认的图块语义）

维里迪安中心门内 (7,8)；柜台在第 3 行挡 x=4..10，所以向上走停在 (7,4)（M649 的落点）。
PC 本体是**图块行为** `MB_PC (0x83)` 的 metatile，在**房间坐标 (11,1)**
（`data/layouts/PokemonCenter_1F/map.bin` 第 1 行第 11 列；`src/field_control_avatar.c:519`
`MetatileBehavior_IsPC` → `EventScript_PC`）。玩家站 (11,2) 朝上即可：
从 (7,4) 沿第 4 行右移到 x=11，再上 2 格，(11,1) 的碰撞自动对齐。
（PC 在**地图里没有 bg_event**，只有这一个 metatile —— 端口若按坐标硬编码要照这个改。）

## 1. 入口：按 A → 箱子稳定（同一段连续帧，`f` = 模拟器帧号）

| f | Δ(A) | 画面内容 | 调色板 |
|---|---|---|---|
| 15572 | 0 | 场地 + 存储根菜单（WITHDRAW/DEPOSIT/MOVE POKéMON/MOVE ITEMS/SEE YA!，光标 ▶ 在 WITHDRAW），描述行「You can withdraw a POKéMON if you have any in a BOX.」 | 未淡变 (y=0) |
| 15573-15574 | 1-2 | 同上（A 按住，脚本 `Task_PCMainMenu` 的 `FadeScreen(FADE_TO_BLACK, 0)` 起效前） | y=0 |
| 15575 | 3 | 开始变暗 | **y=2** |
| 15576 | 4 | | y=2 |
| 15577-15588 | 5-16 | 逐级变暗 | y=4,4,6,6,8,8,10,10,12,12,14,14 |
| 15589 | 17 | **全黑**（`nz=0`，屏幕均值 0.0） | **y=16** |
| 15589-15616 | 17-44 | 黑屏 **28 帧** = `Task_InitPokeStorage` 的 states 0..10（`ResetForPokeStorage` → 窗口/图块/光标/箱子/AT 装载 → `BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)`） | y=16 |
| 15617-15621 | 45-49 | 黑屏 + **一条 1~2 px 亮线**（均值 0.3→1.3），CRT 开机的**水平**窗口展开（`Task_PCScreenEffect_TurnOn` state 2，每帧左右各 20 px） | y=16 |
| 15622 | 50 | 黑（`BlendPalettes(PALETTES_ALL, 0, RGB_BLACK)` 解除淡变写入的那一帧；调色板到下一帧才现） | y=16 |
| 15623 | 51 | 存储屏露出 41 行（窗口 60..100），调色板换成存储屏自己的 | 存储屏调色板 |
| 15624 | 52 | 81 行 | 同上 |
| 15625 | 53 | 121 行 | 同上 |
| 15626 | 54 | **160 行 = 整屏**：箱子画面稳定，**光标（黄框，62 px）第一次出现就是这一帧** | 同上 |

- **首帧光标/页面**：存储根菜单窗 f=15535（Δ = -37，即菜单出现早于选单按下 37 帧）；
  箱子页首帧 f=15626（Δ=54）。
- 从 A 到稳定共 **54 帧**；从淡变起点（y=2）到稳定 **51 帧**。
- 相关脚本链（都在原作里，时间也量到了）：A → `EventScript_PC` 的 `AnimatePcTurnOn`
  （柜台上屏幕闪 5 次，`Task_AnimatePcTurnOn`，每 6 帧一帧）+ `SE_PC_ON` + 讯息
  「{PLAYER} booted up the PC.」（打字 ~115 帧，f≈14997 起）→「Which PC should be accessed?」
  + PC 菜单窗（f=15244）→「Accessed Someone's PC.」→「POKéMON Storage System opened.」
  → 存储根菜单（f=15535）。

### 淡变 y 阶梯为什么是「2 帧一级、BG/OBJ 错帧」

`src/palette.c:151` `BeginNormalPaletteFade(..., delay, startY, targetY, color)`：
`deltaY` 默认 **2**（`delay<0` 时 `deltaY += -delay`，所以 storage 的**重进**路径
`BeginNormalPaletteFade(PALETTES_ALL, -1, 0x10, 0, RGB_BLACK)`（`pokemon_storage_system_tasks.c:631`）
是 3/级）。`UpdateNormalPaletteFade()`（`src/palette.c:393`）用 `objPaletteToggle` 交替：
奇数帧只刷 BG 半边、偶数帧只刷 OBJ 半边，**y 只在 OBJ 那半帧之后前进** —— 所以
观测上 y 每 **2 帧**跳一级、相邻两帧的 PLTT 内容差的就是「BG/OBJ 两半错帧」。
本段实际参数：`FadeScreen(FADE_TO_BLACK, 0)`（`src/field_weather.c:691`）→
`BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK)`，y 从 0 → 16 共 **16 帧**。
（任务书提到的 `ShowPokemonStorageSystem`/`CB2_InitPokeStorage` 是 pokeemerald 版命名；
本仓库对应 `ShowPokemonStorageSystemPC` → `EnterPokeStorage` → `Task_InitPokeStorage`。）

## 2. 出口：START/B → 回到 PC 菜单

`Task_OnBPressed`：B → 「Continue BOX?」YES/NO（YES=继续，**NO 才是退出**）
→ `SE_PC_OFF` → `BeginPCScreenEffect_TurnOff(20, 0, 1)` → `CB2_ExitPokeStorage`。

| f | Δ(A) | 画面内容 |
|---|---|---|
| 15821 | -94 | 按 B（f=15817 起）→ 弹出 YES/NO 窗（均值 165.7→177，窗口在屏幕上） |
| 15885-15888 | | 按 DOWN（选中 NO） |
| 15915-15918 | 0 | 按 A → 15917 窗口消失 |
| 15919-15922 | 4-7 | CRT 关机的**竖直**收缩：可见 120 → 80 → 40 → 1 行（每帧上下各 20 px） |
| 15922-15928 | 7-13 | **水平**收缩（亮线均值 1.6→0.3） |
| 15929 | 14 | `BlendPalettes(PALETTES_ALL, 0x10, RGB_BLACK)` → 全黑（`nz=0`） |
| 15929-15954 | 14-39 | 黑屏 **26 帧**（`CB2_ExitPokeStorage` → `CB2_ReturnToField` → 场地重载 + `FieldTask_ReturnToPcMenu` + `FadeInFromBlack`） |
| 15955 | 40 | 场地调色板回来，**停在 y=14**（均值 15.9） |
| 15955-15989 | 40-74 | **卡在 y=14 整整 35 帧**（淡变机制/palette 传输在这段没推进，现象如实记录） |
| 15990-16002 | 75-87 | y = 12,10,8,6,4,2,0，每级 2 帧 → f=16002 完全恢复 |

- 退出全程 **87 帧**（A 按下 → 画面完全恢复）。
- 回去**不是回到场地**，而是回到 PC 自己的根菜单（`FieldTask_ReturnToPcMenu` 重建
  `Task_PCMainMenu`，`sPreviousBoxOption` 保留 = 光标仍在 WITHDRAW，截图 f=16003 确认）。
- 关机淡变参数：`BeginPCScreenEffect_TurnOff(20, 0, 1)`；注意 `pc_screen_effect.c:40` 的**参数 bug**
  （`tYSpeed = speed == 0 ? 20 : speed`，注释里自己写了 "Bug?"），所以两个方向都是 20 → 竖直 40 行/帧。

## 3. 与源码的对照（状态机形状）

```
A(PC)  ──► EventScript_PC: lockall → AnimatePcTurnOn → playse SE_PC_ON → msgbox {PLAYER} booted up the PC.
        ──► EventScript_PCMainMenu: msgbox "Which PC should be accessed?" + CreatePCMenu(等待选择)
        ──► EventScript_AccessPokemonStorage: playse SE_PC_LOGIN → msgbox Accessed Someone's PC.
                                            → msgbox POKéMON Storage System opened.
                                            → special ShowPokemonStorageSystemPC
        ──► Task_PCMainMenu (pokemon_storage_system_menu.c:241) 根菜单 5 行
选一项 ──► FadeScreen(FADE_TO_BLACK, 0) [16 帧] → CleanupOverworldWindowsAndTilemaps()
        ──► EnterPokeStorage(option) → Task_InitPokeStorage (tasks.c:500) states 0..10 [28 帧黑]
             0: SetVBlankCallback(NULL) / DISPCNT=0 / ResetForPokeStorage()（含 gKeyRepeatStartDelay=20）
             1: InitPokeStorageWindows()（分块装载）
             2: PutWindowTilemap + CpuFill32(0, VRAM, 0x200) + LoadUserWindowGfx
             3: ResetAllBgCoords + InitStartingPosData     4: InitMonIconFields + InitCursor
             5: MultiMove_Init + SetScrollingBackground + InitPokeStorageBg0
             6: InitPalettesAndSprites  7: InitSupplementalTilemaps  8: CreateInitBoxTask
             9: 等 IsInitBoxActive → 标记菜单/道具图标
            10: SetMonIconTransparency → BlendPalettes(PALETTES_ALL,16,RGB_BLACK) → Task_ShowPokeStorage
        ──► Task_ShowPokeStorage: PlaySE(SE_PC_LOGIN) + BeginPCScreenEffect_TurnOn(20,0,1) [~10 帧]
        ──► Task_PokeStorageMain（窗口铺满的那一帧光标就在）
```

## 4. 给端口的具体建议

> 先纠正一处前提：`crates/firered-app/src/storage.rs` 是**存档槽后端**（save.json / localStorage），
> PC 界面在 `crates/firered-app/src/game.rs` 的 `PcMenu`（`game.rs:1216` 定义、`game.rs:49131`
> 在 A 按下时 `self.pc_menu = Some(PcMenu::new())`，**没有任何进场过程**）。
> 下面的常量按真机帧表给：

1. **进场加一层状态机**（建议 `PcMenu` 里加 `enter: PcEnter`），逐帧算：
   - `FadeToBlack`：16 帧，y = 0,2,4,…16；实现上照 `palette.c` 的 `objPaletteToggle` 语义
     —— **BG 半边先刷、OBJ 半边迟 1 帧**，y 每 2 帧 +2（端口已有 `PaletteFade::begin`，确认它的
     半帧交替是否同形；没有就按这个补）。
   - `Loading`：**28 帧黑屏**（原作在此装载窗口/图块/壁纸/icon；端口可以只用来当延迟，
     但要让光标与箱子页在结束时同时就位）。
   - `CrtOn`：10 帧 = 5 帧水平（WIN0 左右各 20 px/帧，从中间 1 px 拉开）+ 4 帧竖直
     （上下各 20 px/帧 = 每帧多 40 行）+ 1 帧收尾；期间屏幕是「黑底 + 亮带」（BLDY lighten 16）。
   - 结束时第一帧就要画出 **箱子页 + 光标**（真机 f=15626 两者同帧出现）。
   - 若只想给「手感」而不是逐帧动画：**A → 稳定 = 54 帧**这个总长是硬指标。
2. **退场**：B → YES/NO（**YES = 继续、NO = 退出**，与直觉相反，端口现在 B 直接关掉）→
   竖直收缩 4 帧 → 水平收缩 7 帧 → 全黑 → 26 帧 → 淡入（y 16→0，每级 2 帧，真机中段有 35 帧
   停滞，建议端口**不要**复刻这段停滞）→ 回到 PC 根菜单（不是回到场地）。
3. **菜单/文本的帧数**（也是「按 A 之后多久能再按」的节奏）：
   `{PLAYER} booted up the PC.` 打字 ~115 帧（f≈14997→15112，26 字≈4.4 帧/字）；
   按 A 消掉一屏后，**下一屏讯息约 20 帧**开始打字；存储根菜单在
   「POKéMON Storage System opened.」按掉后 **8~11 帧**出现（f=15524→15535）；
   「Which PC should be accessed?」打完后 PC 菜单窗 **12 帧**出现（f=15232→15244）。
4. 按键连发已由 M644 对齐（`ResetForPokeStorage` 的 20 泄漏），本轮无需再动。

## 5. 第二项：图鉴（**部分完成**）

`firered/tools/mgba/dex_probe.lua`：给 savestate 手工补旗标即可开图鉴 ——
`FLAG_SYS_POKEDEX_GET = SYS_FLAGS + 0x29 = 0x829`（`include/constants/flags.h:1375`），
写在 `gSaveBlock1Ptr + 0xEE0` 的位数组里；**但 seen/caught 有防作弊**：
`DexScreen_GetSetPokedexFlag`（`src/pokedex_screen.c:2222`）要求同一位同时出现在
`SaveBlock2 + 0x18 + 0x44`（`pokedex.seen`）、`SaveBlock1 + 0x5F8`（`seen1`）、
`SaveBlock1 + 0x3A18`（`seen2`）三处（caught 还要 `+0x10` 的 `owned`），只写一处读不到。

**量到的**：

- 进入图鉴：START → A（`CB2_OpenPokedexFromStartMenu`）。START 菜单离开场地时先
  `FadeScreen(FADE_TO_BLACK, 0)`：f=13555 起 y=2,4,…16（每级 2 帧，16 帧）→ 黑屏 28 帧
  （f=13569..13596）→ f=13597 图鉴调色板**直接整块出现，没有从白的淡入**。
  原因在源码里：`DexScreen_LoadResources()` 把 `gPaletteFade.bufferTransferDisabled = TRUE`，
  于是 `Task_PokedexScreen` state 4 走的是
  `BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0, RGB_WHITEALPHA)`（startY==targetY==0 = 不淡变），
  只有**再次进**（`else` 分支）才是 `BeginNormalPaletteFade(~0x8000, 0, 16, 0, RGB_WHITEALPHA)`。
- 栖息地子菜单（`JOY_REPT(DPAD_LEFT/RIGHT)` 唯一所在，`src/pokedex_screen.c:1628/1639`）：
  按 A 进入时先**淡到白**（约 14 帧，均值 221→240），白屏停约 15 帧，再从白淡回（约 24 帧）。
  按住 RIGHT：光标在页内走格 + 到页尾翻页；**一次翻页约 24~28 帧**（翻页里有淡出/淡入 + 精灵图
  分块装载，期间 RIGHT 被忽略）——所以「按住 RIGHT 的实际节奏」被翻页动画限流，页内步进观测到
  ~4~6 帧一次。
- 模式选择列表的 UP/DOWN（`ListMenu_ProcessInput` → `JOY_REPT`）：按下那一帧就走一格，
  第二次在 **+16 帧**（向下、向上各测一次，都是 16），之后稳定 **~5~6 帧**一格。
  稳定值对上 `gKeyRepeatContinueDelay = 5`（`src/main.c:286-287`），
  但首延迟与 `gKeyRepeatStartDelay = 40` 不符 —— 见 §6。

**端口现状**：`crate::battle::MenuState::Dex`（`battle.rs:15246-15300`）用
`is_just_pressed(Up/Down)`，**LEFT/RIGHT 完全没有**，图鉴列表既不连发也不能左右翻。
建议：`Dex` 的上下改 `joy_rept`；补 LEFT/RIGHT（页内走格，页尾翻页）并按上面的
「首延迟 / 连发间隔」接。

## 6. 没量到 / 卡在哪

1. **图鉴 LEFT/RIGHT 的纯连发间隔没干净分离**：翻页动画（~24 帧）远长于连发间隔，
   观测到的步进节奏被它限流；要分离得让某一页塞满多个 seen（本轮只补了 10 个 species）。
2. **`gKeyRepeatStartDelay` 的真值没能从内存印证**：本 harness 读 `0x03000000` 页会读回
   IO 寄存器镜像（`0x03000000` 与 `0x04000000` 读值相同），IWRAM 扫描找不到 `(40,5)` 这种
   u16 对，所以「首延迟 16 帧」这个观测值缺一个内存侧的旁证（候选解释：列表自身的滚动/预览图
   装载在计数、或计数器被前一次输入的残留吃掉）。**联调时值得再测一次。**
3. 图鉴的其它屏（SEARCH / A-Z / TYPE / 详情页 / 退出图鉴的淡出 `DoClosePokedex` 的
   `BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK)`）没量。
4. 存储系统**重进**路径（`CB2_ReturnToPokeStorage` + `isReopening`，`deltaY=3` 的
   `BeginNormalPaletteFade(PALETTES_ALL,-1,0x10,0,RGB_BLACK)`，以及改名/摘要/道具箱的淡变）没量。
5. 箱子页的另一个退出（光标移到箱名区 → CLOSE 按钮那条路）没量（只量了 B 那条）。
6. 音效时刻（`SE_PC_ON` / `SE_PC_LOGIN` / `SE_PC_OFF`）没量：headless 没抓音频。
7. savestate 里玩家名是 **「AAAAAAAA」**（所以讯息读作 "AAAAAAAA booted up the PC."）。
