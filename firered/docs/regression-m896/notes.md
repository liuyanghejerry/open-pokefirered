# M896 — 场地消息框「盒子的到达时机」：真机在按键后第 4 帧才上屏

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`Dialogue` 的盒子自
己的画帧时钟）、`crates/firered-app/src/debug_proto.rs`（节拍单测）、
`scripts/visual_oracle.py`（新场景 `field_box`，逐帧严格 0 px）、
`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（场景数 59 → 60）、
`docs/regression-m896/`。

## 0. 结论

1. **量准了**：真机（ROM）从**按键那一帧**到**盒子第一格画出来**是 **4 帧**
   （盒子第一格的像素在第 P+4 帧，P = 键按住的那一帧），端口改前是 **0 帧**
   （按键那一帧就上屏）——所以是 **端口早 4 帧**，不是 M895 §6 记的"3-4 帧
   带 ±1"。±1 的来源（真机截屏与它自己的帧计数器）这一轮用**两个独立实验**
   消掉了：**截图 = 刚跑完的那一帧**（§1.1）。
2. **源头**：`msgbox` 那条命令链在真机上要经过**两条**各自花帧的东西——
   脚本从按键到 `ShowFieldMessage`（也就是 `sMessageBoxType` 翻成 NORMAL）
   花 2 帧，`Task_DrawFieldMessageBox` 的两格（case 0 装窗口图、case 1
   `DrawDialogueFrame`）再花 2 帧，最后一帧的 `CopyWindowToVram` 落在
   VBlank、**下一帧**才上屏。端口 `Dialogue` 一建出来就在同一帧画出来，
   打印机也从"建的下一帧"起跑——两条轴合起来差 4 帧。
3. **只改一处**：`Dialogue` 加一个盒子自己的画帧时钟（`box_age` /
   `FIELD_BOX_DRAW_FRAMES = 4`），**场地的画**与**打印机**都等它；
   `mode == dialog`（脚本/输入那一层）**一个字没动**——端口的状态机、驱动器
   依赖的输入语义与改前完全一致。
4. **门控**：新场景 `field_box`（按键那一帧之后的 10 帧，两侧同一帧号逐帧比）
   改前 **f0-f2 各 9452 px**（盒子早 3 帧就在屏幕上）+ 字拍尾
   （26 / 33×4 / 31×2 px，端口领先一个字）→ 改后**每帧 0 px**；它比别的场景
   多一条硬要求：这 10 帧**必须逐帧 0 px**（不是 0.5% 阈值）。
5. **驱动器**：改完**第一件事**跑 playthrough（§5.1），13/13。

## 1. 怎么量的

### 1.1 先把"截图落后一帧"这个歧义消掉

M895 §6 记的 ±1 来自 M857 那句"真机自己的 `shot` 抓到的是落后帧计数器一帧
的帧缓冲"。这一轮先用两个**独立**实验把这条口径量准（探针
`/tmp/m896/lag_cal2.lua`、`lag_cal3.lua`，日志 `lag_cal2.log` / `lag_cal3.log`）：

| 实验 | 做法 | 结果 |
|---|---|---|
| **写 VRAM** | 静止画面上，两帧之间把 BG 图块数据（`0x06000000..+0x8000`）全写成 `0xFF`；之后每跑一帧截一张 | **写完之后的第一张截图就已经是花屏** ——截图=刚跑完那一帧 |
| **快照** | 不跑帧连截两张；再在两帧之间写 VRAM、不跑帧截第三张、跑一帧截第四张 | 前两张与"写后未跑帧"那张**逐字节相同**，跑一帧后那张才变 ——`shot` 是"上一次 `runFrame` 留下的画面"的快照，不是活的 |

两条合起来：**`shot`（`runFrame` + 截图）= 它刚跑完的那一帧的像素**，
**没有落后**。于是"从按键那一帧数起"在两侧都是同一种口径：

- 真机：`hold A 1` 跑的就是按键帧 P；`shot` 从 P+1 起一帧一张（`shot` 自己
  先跑一帧再截）。
- 端口：`press a` 队列里的 A 在**下一个 step 的第一帧**被吃下（那一帧就是
  P），`wait_until dialogue_open` 或"press + step 1（补一帧释放帧）"之后
  每一帧抓一张。

两侧的抓帧栅格因此**逐帧对齐**（同一帧号 = 同一个按键后的第几帧），M895 §6
那个 ±1 不再存在：真机是 **4 帧**，不是 3。

### 1.2 真机的逐帧证据（两条独立通道）

驱动（探针 `/tmp/m896/rom_scan.lua`，每秒帧一次 EWRAM + VRAM 落盘 + 一张
截图）：`house_1f.ss1` → 走到电视那格（UP 32 / LEFT 64 / UP 16）→ **A 只按
一帧**（那帧记作 P，脚本顺序完全确定）。

**像素通道**（截图，按 §1.1 的口径即"该帧的像素"）：

| 帧 | 与前一帧的差 | bbox | 是什么 |
|---|---|---|---|
| P-1→P | 0 px | — | 按键那一帧屏幕上什么都不动 |
| P→P+1 | 0 px | — | |
| P+1→P+2 | 0 px | — | |
| P+2→P+3 | 0 px | — | |
| **P+3→P+4** | **9452 px** | **(5,115)-(235,157)** | **盒子第一格上屏** |
| P+4→P+5 | 26 px | (16,124)-(22,133) | 第一个字 |
| P+5..P+8 | 0 px | — | |
| P+8→P+9 | 33 px | (22,124)-(28,133) | 第二个字（MID：4 帧一个字） |

盒子文字区（屏幕 (8,100)-(184,145)）的暗像素计数同一条阶梯：1989（地图）→
**P+4: 725**（盒内白底盖上来）→ P+5: 737（+12 = 第一个字）→ P+9: 752
（+15 = 第二个字）。

**EWRAM 通道**（每帧全 RAM 落盘后在 Python 里 diff）：

| 帧 | 变化 | 读出来的是什么 |
|---|---|---|
| P | 5 字节 | 输入侧记账（一个"按键锁存"、一个每帧 −1 的倒计时、一个从这一帧起每帧 +1 的计数器、`0x02036E5D/5E`） |
| P+1 | 3 字节 | 同上那几个 |
| **P+2** | 100 字节 | **`0x0203709C: 00→02`**（位置与时机都对着 `ShowFieldMessage` 里的 `sMessageBoxType = FIELD_MESSAGE_BOX_NORMAL`，src/field_message_box.c:65-72；EWRAM 没有符号表，这条是**推断**，但它与下面那条"窗口结构体 + 字符串一起动"独立吻合）+ 窗口结构体们（`0x02020010` 一带的 BG/tilemap/像素缓冲指针） |
| **P+3** | 3688 字节 | **窗口自己的 tilemap 缓冲**（`0x02001BC0` 一带，成片的 `F2/00`、`F2/01`……= `DLG_WINDOW_BASE_TILE_NUM` 那几块边框图 + 调色板号）——这正是 `DrawDialogueFrame` → `CallWindowFunction(WindowFunc_DrawDialogueFrame)` + `PutWindowTilemap` 写的东西 |
| **P+4** | 20 字节 | 窗口**像素缓冲**里出现字形的两像素字节（`0x02002060` / `0x02002391` 一带，`11→22/32/33`）——case 2 的 `RunTextPrinters_CheckPrinter0Active()` 第一次跑出首字 |
| P+9 | — | 第二个字的字节（4 帧一拍） |

两条通道拼起来就是真机的四帧去处：

```
P        按键那一帧（游戏在这一帧的 VBlank 读到 A）
P+2      脚本到达 ShowFieldMessage：字符串展开 + sMessageBoxType = NORMAL
         + CreateTask(Task_DrawFieldMessageBox, 80)，同一帧跑 case 0
         （OverworldBasic 是 ScriptContext_RunScript() 在前、RunTasks() 在后）
P+3      case 1 = DrawDialogueFrame(0, TRUE)：写窗口 tilemap 缓冲 + 白底
         + CopyWindowToVram(COPYWIN_FULL)。CB2 跑在这一帧的 VBlank 里，
         这一帧的可视扫描线已经画完了 —— 所以字图落地是"下一帧"
P+4      **盒子的第一格上屏**；同一帧 case 2 第一次跑打印机，首字写进
         窗口像素缓冲
P+5      首字的像素上屏（M895 那条"盒子 + 1"就是这里）
```

**还差的那一条**：`P → P+2` 之间那 2 帧具体落在哪两条脚本命令上，逐行读
`ScrCmd_callstd`（src/scrcmd.c:221-228）/`ScrCmd_call_if`（:162-169）都是
`return FALSE`、`RunScriptCommand` 的 `while(1)` 一帧内把整条链跑完
（src/script.c:82-136），与"CALL 花一帧"的读法不符。量出来的事实是"按键到
`ShowFieldMessage` 之间 2 帧"（§1.2 那两行 EWRAM 证据 + 下面那条任务证据），
机制待查——这条**不影响改动**：改的是"盒子什么时候上屏"，量的就是像素。

### 1.2b 任务那一格（第三条通道：IWRAM 里的 `gTasks`）

`gTasks` 是 `COMMON_DATA`（src/task.c:7），在 IWRAM；
`struct Task { TaskFunc func; bool8 isActive; u8 prev; u8 next; u8 priority;
s16 data[16]; }`（include/task.h:16-24，`data[0]` 在 +8）。探针
`/tmp/m896/rom_task.lua` 每帧 dump 一遍 IWRAM，扫"ROM 函数指针 + isActive +
priority 80"的任务（`CreateTask(Task_DrawFieldMessageBox, 80)`）：

| 帧 | 新出现的 priority-80 任务 | `data[0]` |
|---|---|---|
| P-1 … P+1 | （没有新的；场地本来就有三个 priority 80 的任务） | — |
| **P+2** | **`03005108 func=08069371`** | **1**（= case 0 已经跑完 → case 0 就在这一帧） |
| P+3 | 同上 | **2**（= case 1 跑完 → 这一帧就是 `DrawDialogueFrame`） |
| P+4 起 | 同上 | 2（case 2 每帧跑，不再自增 = 打印机开着） |

这条把 §1.2 的像素/EWRAM 读数钉死了：任务**在 P+2 建出来、当帧跑 case 0**
（`OverworldBasic` 是 `ScriptContext_RunScript()` 在前、`RunTasks()` 在后），
**P+3 跑 case 1**（`DrawDialogueFrame` → 那一帧的 VBlank 拷进 VRAM →
**P+4 上屏**），**P+4 跑 case 2**（打印机的第一次运行 → 首字 **P+5** 上屏）。

（VRAM 那一趟没看到东西：我 dump 的 `0x06000000..0x06008000` 里 BG0 的
tilemap 基址不在内——场地窗口的 tilemap 落在别处，所以这一条走的是 EWRAM 里
那个 tilemap 缓冲 + 像素缓冲。像素通道已经把结论钉住了。）

### 1.3 改前的端口

同一套驱动（`m01_boot` → warp 到 (6,2) → 面向 up → `press a`），用
`wait_until dialogue_open` 定到盒子那一帧：

| | 端口（改前） | 真机 |
|---|---|---|
| `wait_until dialogue_open` 的 `stepped` | **1**（`mode == "dialog"` 在按键那一帧就成立） | `sMessageBoxType = NORMAL` 在 P+2（§1.2） |
| 盒子第一格的像素 | **P + 0**（按键那一帧的截图上就有盒子，9452 px） | **P + 4** |
| 首字的像素 | P + 1 | P + 5 |
| 第二个字 | P + 9 | P + 9 |

（端口那些数字来自 `/tmp/m896/port_scan.py` / `port_scan2.py` 两跑；改后那一
列见 §3。）

## 2. 原作那条链（逐行）

```
msgbox text, MSGBOX_DEFAULT                       asm/macros/event.inc:1778-1781
  = loadword 0, text + callstd MSGBOX_DEFAULT
Std_MsgboxDefault::                               data/scripts/std_msgbox.inc:18-22
  message 0x0
  waitmessage
  waitbuttonpress
ScrCmd_message                                    src/scrcmd.c:1264-1272
  → ShowFieldMessage(msg)                         src/field_message_box.c:65-72
      ExpandStringAndStartDrawFieldMessageBox     :103-108
        StringExpandPlaceholders(gStringVar4, str)
        AddTextPrinterDiffStyle(TRUE)             （起打印机）
        CreateTask_DrawFieldMessageBox()           → CreateTask(…, 80)  :56-59
      sMessageBoxType = FIELD_MESSAGE_BOX_NORMAL
Task_DrawFieldMessageBox                          src/field_message_box.c:22-54
  case 0: LoadStdWindowFrameGfx()                 （窗口边框图进 VRAM/缓冲）
  case 1: DrawDialogueFrame(0, TRUE)              src/new_menu_helpers.c:465-472
           = CallWindowFunction(WindowFunc_DrawDialogueFrame) 写 tilemap 缓冲
           + FillWindowPixelBuffer(0, PIXEL_FILL(1))  盒内白底
           + PutWindowTilemap
           + CopyWindowToVram(0, COPYWIN_FULL)     （tilemap + 图块都拷）
  case 2: RunTextPrinters_CheckPrinter0Active()   src/new_menu_helpers.c:396-400
           = RunTextPrinters() + IsTextPrinterActive(0)
           打印机**只在这里跑**（场地框没有别的调用点）
RenderText                                        src/text.c:642-656
  delayCounter 起 0（src/text_printer.c:78-81）→ 首跑立刻出字，
  之后每 textSpeed = sTextSpeedFrameDelays - 1 帧一个
```

端口对应（`crates/firered-app/src/game.rs`）：

| 原作 | 端口 | 改前 |
|---|---|---|
| `ShowFieldMessage` 起打印机 + 建任务 | 脚本 `msgbox` → `self.dialogue = Some(Dialogue::…)` | 同帧（脚本引擎一次跑完整条链） |
| case 0 / case 1（两帧画盒子） | ——（**没有对应物**：`draw` 直接照 `Dialogue` 画） | 缺 |
| 那一帧的 `CopyWindowToVram` → 下一帧上屏 | ——（同一帧就上屏） | 缺 |
| case 2 = 打印机的第一次跑 | `Dialogue::tick` 的 `printer_started` 首跑（M895 改的那处） | 建盒子的**下一帧** |
| case 1 与 case 2 隔一帧 | 首字 = 盒子那一帧 + 1 | 同（但盒子早 4 帧，所以整条都早 4 帧） |

**差在哪一格**：端口没有 `Task_DrawFieldMessageBox` 那两格（case 0/case 1）
和"copy 落在 VBlank、下一帧才上屏"那一格，也没有真机脚本那 2 帧的延迟；
`Dialogue` 一存在就画、打印机下一帧就跑。

## 3. 改了什么（就一处）

`crates/firered-app/src/game.rs`：

- `Dialogue` 新增 `box_age: u8`（`new` 里 0）+ 常量
  `pub(crate) const FIELD_BOX_DRAW_FRAMES: u8 = 4;`
- `Dialogue::tick_box()`：盒子自己的画帧时钟。`box_age < 4` 时每帧 +1 并
  返回 false；到 4 的那一帧**也是** false（那一帧是"盒子自己的帧"，只有盒子
  上屏、不出字，对着 case 1 与 case 2 的顺序）。
- `Dialogue::box_landed()`：`box_age >= FIELD_BOX_DRAW_FRAMES`。
- 场地的**画**（`game.rs` 的 `draw` 里那句 `if let Some(d) = &self.dialogue`）
  加 `if d.box_landed()`：盒子没上屏就只画场地。
- 场地的**打印机**（`update` 的对话块）先 `tick_box()`，返回 true 才
  `d.tick(per)`。
- **没有**别的：`mode == dialog`（`wait_until dialogue_open`、驱动器的输入
  语义）、`advance()`（按键翻页/跳过）、`ScriptWait::Box/Printer`、
  `printer_started`（M895 那一处）、钓鱼竿自己的那个 `Dialogue`
  （`Fishing::text` 走 `tick_fishing_box`，不经过 `tick_box`）一律没碰。
  真机那边钓鱼竿的框是 `LoadMessageBoxAndFrameGfx`（`Task_Fishing` 自己的
  一格），本来就不是这条链。

改后（同一套驱动、`port_scan2.py`）：

| 帧 | 端口（改后）像素差 | 真机（§1.2） |
|---|---|---|
| P→…→P+3 | 0 px | 0 px |
| P+3→P+4 | **9452 px，bbox (5,115)-(235,157)** | **完全一样** |
| P+4→P+5 | 26 px，bbox (16,124)-(22,133) | 完全一样 |
| P+8→P+9 | 33 px，bbox (22,124)-(28,133) | 完全一样 |

`wait_until dialogue_open` 仍是 `stepped = 1`（状态层没动），而
`box_landed` 从第 4 帧起为真：逐帧 `shown` 也从"P+1 就有字"变成
`P+5 = 1、P+9 = 2`（与真机的字拍一致）。

## 4. 门控：新场景 `field_box`

- 场景数 **59 → 60**：`visual_oracle.py` 的 `SCENES` + `SEQUENCE_SCENES`
  （逐帧序列，逐帧比）+ `SCENE_SEQ_FRAMES = {"field_box": 10}`
  （序列窗口 10 帧，不是 summary_flip 的 40）；`battery.sh`、
  `docs/TEST_REGRESSION.md` 同步；`app_tests` 期望 1372 → **1373**。
- 驱动两边同一套：真机 `hold A 1` + 每帧一张 `shot`（第 i 张 = 按键后第
  i+1 帧）；端口 `drive(["a"], frames=1)`（按键帧 + 释放帧）+ 每帧
  `step(1)` 一抓（第 i 张同样是按键后第 i+1 帧）。
- **多一条硬要求**：`SEQUENCE_EXACT_SCENES = {"field_box"}` —— 这 10 帧
  **必须逐帧 0 px**，不走 verdict 的 0.5% 阈值（阈值下改前的 9452 px 也会
  判 `pass`，M895 §4 已经吃过这个亏）。
- **判别性（不是"顺手过"）**：把 `FIELD_BOX_DRAW_FRAMES` 临时改回 0（= 改前
  的行为）重跑这个场景，当场红（证据 `oracle_gatecheck_pre_fix.log`）：

  ```
  AssertionError: field_box: frames must be 0 px, got
    f0=9452px, f1=9452px, f2=9452px, f3=26px, f4=33px, f5=33px,
    f6=33px, f7=33px, f8=31px, f9=31px
  ```

  改回来之后 `--scenes bedroom,field_box` → 10 帧全 **0 px**，exit 0
  （`oracle_field_box_only_report.json`）。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1373 passed / 0 failed / 10 ignored**（改前 1372 + 新增 1） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m896/play` | 见 §5.1 |
| `python3 scripts/visual_oracle.py --scenes bedroom,field_typing,field_dialogue,pokecenter,field_box` | 见 §5.2 |
| `python3 scripts/content_regression.py --output /tmp/m896/content` | 见 §5.3 |
| `bash scripts/battery.sh`（全量） | 见 §5.4 |

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m896/play` → **exit 0**：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 841.0}
```

日志尾巴 `playthrough_tail.log`。m11（M893 那次栽的地方）一次过
（`won on attempt 1`），m10 徽章也是 attempt 1；白屏 6 次都走它自己的重试
路径。**驱动器/预算一个字没改**——它是"盒子晚 4 帧上屏"这条改动的第一道
门，绿灯说明驱动器没有依赖"按键那一帧就有盒子"。

### 5.2 oracle（四个老场景 + 新场景）

`--scenes bedroom,field_typing,field_dialogue,pokecenter,field_box`
→ **exit 0**，五个场景全 **0 px**，校准 3/3，`needs_review` 空
（`oracle_5scenes_report.json`，48.9 s）：

| 场景 | px | 说明 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `field_typing` | 0 | **M895 那个场景仍是 0 px**：盒子晚 4 帧后端口整条打字相位也后移 4 帧，而它抓的是"按键后第 14 帧"——端口那一帧 = 盒子 + 9（第二个字刚落地），真机那一帧 = 盒子 + 10（也是两个字），两侧仍是同一相（SLOW 8 帧一字，4 帧差刚好落在字与字之间） |
| `field_dialogue` | 0 | 盒子 + 等待光标的相位（这个场景本来就是 400 帧之后，相位无关） |
| `pokecenter` | 0 | 另一条对话链（护士） |
| `field_box` | **0**（10 帧**每帧** 0） | 新场景，§4 |

另外单跑了 `--scenes bedroom,field_box`（`oracle_field_box_only_report.json`）
确认新场景是自足的一条驱动。

### 5.3 content_regression

`python3 scripts/content_regression.py --output /tmp/m896/content` → exit 0，
**37/37 pass**（48.4 s，`content_report.json`）。对话相关的那些
（`pallet-npc-dialogue-parity`、`viridian-city-sign-parity`、
`mart-buy-potion-and-insufficient-funds`、`fishing-old-rod-cast-and-hook`
……）都绿——`Fishing::text` 那条 `Dialogue` 没走新的画帧时钟，钓鱼那格行为
与改前逐字节一致。

### 5.4 battery（全量）

`bash scripts/battery.sh --out /tmp/m896/battery` → **exit 0，21/21 阶段 PASS，
总时长 32 分 52 秒**（日志与各阶段证据归档 `battery.log` 与
`oracle_60scenes_report.json`）。要点：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（**1373** / **313** / 编译检查） |
| `content` | PASS 65s（37/37） |
| `oracle` | **PASS 472s：全 60 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 837s（13/13） |
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS |
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` / `blocking` | 全 PASS |

**逐项对照改动前**：把这一跑的全 60 场景报告与
`docs/regression-m895/oracle_59scenes_report.json`（改动前最后一次全量）逐场
比，**59 个公共场景一个都没变**（`differing scenes: []`），6 个既有非零场景
（`intro_gender` 6 / `battle_move_anim` 182 / `summary_flip` 26 /
`starter_yesno` 20 / `save_prompt` 2 / `naming_screen` 19 px）**数值一字不差**
——也就是说这一片除了新场景本身，没有动到任何一帧别的画面（`field_typing`
也仍是 0 px）。

新场景那一跑：`field_box` 的 10 帧 **`[0,0,0,0,0,0,0,0,0,0]`**。

**最终树复验**：电池跑完之后又在最终树上把它自己重跑了一遍——`cargo build
-p firered-app --release` + `cargo test -p firered-app --lib`
（**1373 / 0 / 10**）+ `cargo test -p firered-data --lib`（**313/0**）+
四场景 + 新场景 oracle（exit 0、五个场景全 0 px、`field_box` 10 帧全 0 px）。
电池与最终树之间只差两处**无行为差别**的编辑：`game.rs` 里 `const` 与
`impl` 之间补的一个空行、`visual_oracle.py` 里 `field_box` 的"代表帧"路径
（`f02` → `f03`，只在 composite 图里用；比较用的是 worst 帧，两边都换过）。
电池自己的 `oracle` / `playthrough` 阶段跑的是**改完之后**的那份源
（`ensure_binary` 在 oracle 阶段重编了 debug 二进制，11:00 那次 oracle 用的就
是最终代码），`app_tests` 阶段与最终树只差上面那个空行。

## 6. 还欠的 / 不确定

1. **`P → P+2` 那 2 帧的来源没定位**（§1.2 末尾）：量出来的是"按键到
   `ShowFieldMessage`/任务建出来之间 2 帧"（三条通道都指着 P+2），但逐行读
   脚本引擎（`RunScriptCommand` 的 `while(1)` + `callstd`/`call_if` 都返回
   FALSE）解释不了这 2 帧。这一片改的是"盒子什么时候上屏"，量的就是像素，
   所以不影响结论；但"为什么真机的交互要 2 帧才起脚本"是**没答的问题**。
   也没量别的交互（NPC / 告示牌 / 脚本 `msgbox`）是不是同样 2 帧——如果
   只有场地告示牌这样，那这 2 帧可能在那条 `TryStartInteractionScript` /
   `FieldInput_HandleCancelSignpost` 的路上。
2. **`mode == dialog`（状态层）仍然在按键那一帧翻**：真机的
   `sMessageBoxType = NORMAL` 在 P+2。这一片有意只动"上屏/打印机那一层"
   （改状态层会动驱动器的输入语义，风险大、收益只有 2 帧）。所以
   `wait_until dialogue_open` 之后端口比真机早 2 帧"知道"盒子开了——驱动器
   看不出来（它们等的都是"盒子真的在屏幕上"，即随后若干帧），但它是个
   真实的状态层偏差。
3. **按键落在"盒子还在画"的那 4 帧里**：真机那 4 帧里 A 是被**丢掉**的
   （`lockall` + 打印机还没跑），端口仍然把它送进 `Dialogue::advance()`
   （= 一次 AB 跳过）。这条**改前改后一样**（这一片没碰输入那一段），
   门控/驱动器也都没踩到；要收它得单独量。
4. **`FIELD_BOX_DRAW_FRAMES = 4` 只对"脚本到达 msgbox 那一帧 = 按键帧"的
   路径**成立：端口那些**直接** `self.dialogue = Some(…)` 的手写路径
   （NPC 交互、白屏恢复语、对战后的收尾语……）也吃这 4 帧。真机那边它们
   大多也走 `ShowFieldMessage`（同一条任务），所以这是"更接近"而不是"更
   偏"；但每一条的按键→`msgbox` 延迟没逐条量过（真机那 2 帧是不是每条都
   有，见第 1 条）。
5. **钓鱼竿那条 `Dialogue` 没改**（`Fishing::text` 走自己的 `tick`）：真机的
   钓竿框是 `LoadMessageBoxAndFrameGfx`（`Task_Fishing` 内），本来就没有
   `Task_DrawFieldMessageBox` 那两格，所以**故意**不接这个时钟。它真机上
   是不是"下一帧才上屏"（the copy 那一格）没量；`content_regression` 的
   `fishing-old-rod-cast-and-hook` 绿（行为与改前逐字节一致）。
6. **新场景只抓按键后第 1..10 帧**：第 0 帧（按键那一帧）在端口那套
   `press` + `step` 的驱动里抓不到（`step` 会补一帧释放帧），所以两侧的
   栅格都从 P+1 起。那只影响"P 那一帧的像素"没进门控——它两侧都是"什么都
   没变"（§1.2 / §3 的 0 px），而且 §5 的 10 帧里有 3 帧（P+1..P+3）就是
   "盒子还没来"那一相。
7. **`SEQUENCE_EXACT_SCENES` 只有 `field_box` 一个**：这条硬要求是给"量
   帧数"的场景用的；`summary_flip`（0.5% 阈值 + `SCENE_EXCLUDE` 那条 EXP 条
   带）没动。要不要把它也收紧是另一个问题。
8. **±1 那条老账**：本片用两个独立实验（§1.1）量出"`shot` = 刚跑完那一帧"，
   与 `docs/regression-m857/notes.md:147` 那句"落后帧计数器一帧"的读法**不
   一致**。这一片没有回头去重读 M857 的那套场景（它现在仍是 0 px / 记录值
   不变），所以那句注释**没改**——留个记号：要么当年那句是某个探针自己的
   索引口径，要么它写错了；本片的结论只对本片用的这套 `headless.c` +
   `visual.lua` 负责。
