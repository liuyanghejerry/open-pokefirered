# M895 — 场地消息框「打字中途」的像素门控 + 让首字落在真机那一拍

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`Dialogue` 的打印机
时钟）、`crates/firered-app/src/debug_proto.rs`（节拍单测）、
`scripts/visual_oracle.py`（新场景 `field_typing`）、`scripts/battery.sh` /
`docs/TEST_REGRESSION.md`（场景数）、`docs/regression-m895/`。

## 0. 结论

先做门控、后改语义，一步一动：

1. **门控（只有门控，不改任何打印语义、不动驱动器）**：新场景
   `field_typing` —— 场地框打到一半那一帧（SLOW 下"Th"两个字），
   与真机**同一帧号**比像素。
2. **门控说了什么**：每字间隔两边本来就一致（SLOW 8 / MID 4 / FAST 1），
   差的是**第一个字的那一拍** —— 真机是「盒子那一帧 + 1」，端口是
   「盒子那一帧 + `per`」（SLOW 晚 7 帧、MID 晚 3 帧、FAST 不差）。
   同一帧号上，索引 12/13/14 稳定差 **33 px**，bbox 正好是第二个字的字格。
3. **只改那一处**：`Dialogue::tick` 的打印机**首跑**（照 `RenderText`
   src/text.c:638-656 的 `delayCounter` 语义 + `Task_DrawFieldMessageBox`
   的"盒子比打印机早一帧"）。**没有**搬 M893 的任何其它语义。
4. **改完立刻跑 playthrough：13/13**（见 §5）。

门控数字：改前 **33 px** → 改后 **0 px**。

## 1. 怎么量的

### 1.1 两边同一条驱动

| | ROM（mGBA，输入脚本） | 端口（自家 debug server） |
|---|---|---|
| 到 TV | `house_1f.ss1` → `wait 30` → START/OPTION：`hold START 4` → 3×`hold DOWN 4` → `hold A 4`（进 OPTION）→ `hold LEFT 4`（TEXT SPEED: MID→SLOW）→ 2×`hold B 4` → `field_dialogue` 那条走位（UP 32 / LEFT 64 / UP 16） | `m01_boot` → `warp (6,5)` → START → 5×`down` → `A`（进 OPTION，断言 `tspeed==1`）→ `left`（断言 `tspeed==0`）→ `B`、`B` → `warp (6,2)` → `face("up")` |
| 开框 | `hold A 1`（A 只按一帧） | `press a` + `step`（`step` 会补一帧释放帧，A 同样只按一帧） |
| 抓帧 | 每帧一张 `shot`（`shot` 自己跑一帧再截屏） | 每帧一张 `capture_frame`（不跑帧） |

指标：盒子文字区（屏幕 `(8,100)-(184,144)`，盒内背景是白的）里的暗像素计数
—— 每落下一个字就是一个台阶（一个字形约 8-15 px）。这样不必假设"最后一帧
就是打完的"（SLOW 下 8 帧一个字，扫 28 帧时最后一屏其实还没打完）。

探针（都在 `/tmp/m895/`，不进门控）：`probe.py`（两边同一索引的逐帧扫描，
出 §1.3 的对照表）、`probe2.py`（三速度的扫描，出 §1.2 的数字）、
`probe3.py`（端口侧用 `wait_until dialogue_open` 定到盒子那一帧）。
ROM 脚本与日志归档 `rom_field_typing_script.txt` / `rom_typing_probe.log`。

### 1.2 逐帧数字

两边都用"**盒子那一帧 → 首字那一帧**"来报（这个差值不依赖两边的抓帧栅格
是否对齐）：

| 速度 | ROM 盒那帧 / 首字那帧 | 端口（改前） | 端口（改后） | 每字间隔（两边） |
|---|---|---|---|---|
| SLOW（8 帧/字） | 3 / 4 → **+1** | **+8** | **+1** | 8 ✓ |
| MID（4 帧/字） | 3 / 4 → **+1** | **+4** | **+1** | 4 ✓ |
| FAST（1 帧/字） | 3 / 4 → **+1** | **+1** | **+1** | 1 ✓ |

- **每字间隔两边本来就一致**（SLOW 8 / MID 4 / FAST 1）。
- 差的是**首字那两拍**：真机恒为「盒子那一帧 + 1」（三个速度都一样），
  端口改前是「盒子那一帧 + `per`」——SLOW 下**晚 7 帧**、MID 晚 3 帧、
  FAST 不差（`per = 1`）。
- 端口那一列：改后用
  `wait_until dialogue_open` 定到盒子那一帧再逐帧抓（`press` + `step`
  那种驱动会补一帧释放帧，看不到盒子那一帧）：
  `slow`: ink 899(盒) → 911(+1) → 926(+9) → …；`mid`: 899 → +1 → +5 → +9；
  `fast`: 899 → +1 → +2 → +3。改前那一列是从同一驱动的抓帧栅格上量出来的
  （盒子第一次可见那一帧 → 首字那一帧 = `per` 帧）。
- ROM 那一列是它自己的扫描（`shot` 每帧一张，`shot` 自己跑一帧再截屏）。

### 1.3 同一帧号上的像素差（改前）

| 索引 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 20 | 21 | 22 |
|---|---|---|---|---|---|---|---|---|---|---|
| px | 0 | 0 | **33** | **33** | **33** | 0 | 0 | **31** | **31** | **31** |

索引 12-14 的 bbox = `[22, 124, 28, 133]`，就是第二个字（"Th" 的 `h`）的
字格；20-22 是第三个字。也就是说：那几帧里真机已经打到"Th"，端口还停在
"T"。其余索引两边逐像素相同（0 px）——所以这不是盒子、字体、笔位的问题，
就是**打字相位**。

## 2. 真机为什么是那一拍

`ShowFieldMessage`（src/field_message_box.c:106-112）先
`AddTextPrinterDiffStyle`（起打印机）再 `CreateTask_DrawFieldMessageBox`，
任务的三个 case 各占一帧：

```
case 0: LoadStdWindowFrameGfx()                              // 只装窗口框的图块
case 1: DrawDialogueFrame(0, TRUE)                            // 盒子这一帧才画出来
case 2: RunTextPrinters_CheckPrinter0Active()                 // 打印机的第一次运行
```

`DrawDialogueFrame` 内部 `FillWindowPixelBuffer` 把窗口内容填白
（src/new_menu_helpers.c:465-472）——所以 case 1 之前打的字都会被擦掉。
`RenderText` 的规则（src/text.c:638-656）：

```c
if (textPrinter->delayCounter && textPrinter->textSpeed) { … 这一帧不出字 … }
textPrinter->delayCounter = textPrinter->textSpeed;   /* = 每个字之间的帧数 - 1 */
… 打出一个字 …
```

`AddTextPrinter` 把 `delayCounter` 起成 0（src/text_printer.c:78-81），所以
**打印机第一次跑的那一帧就出首字**，之后每 `textSpeed`（= `sTextSpeedFrameDelays`
- 1，SLOW 时 7）帧一个。合起来：盒子那一帧空着 → 下一帧首字 → 再每 8 帧一个。

端口原来的 `Dialogue::tick` 是 `frame_acc += 1; frame_acc >= per` 才出字，且
计数器从 0 起 —— 等于把"打印机首跑"放到了盒子那一帧之后满 `per` 帧的位置，
于是首字晚了 `per - 1` 帧。

## 3. 改了什么（就一处）

`crates/firered-app/src/game.rs`：

- `Dialogue` 新增 `printer_started: bool`（`new` 里 false）。
- `tick` 里的打印机首跑：把 `frame_acc` 预置成 `per - 1`，下一次自增到
  `per` 就出首字；之后节奏一字不变（每 `per` 帧一个）。
  - 等价说法：盒子那一帧是打印机的"起跑帧"（不出字），**首跑在下一帧**，
    首跑按 `RenderText` 立刻出字。
- 页翻（`advance` 里 `frame_acc = 0`）**没动**：翻页后的首字节奏与改前一致。
- **没有**搬 M893 的任何其它语义：A/B 加速、打字中按下不翻页、
  `spend_frame_press`、白屏那句 1 帧/字、对战消息框走 OPTION、Oak speech
  的 textSpeed……一律没碰（`git diff` 里只有上面这一处 + 单测）。

单测（把改到的节拍钉住）：

- 新增 `game::tests::the_box_prints_its_first_glyph_the_frame_after_it_opens`：
  ① 打印机自己的时钟，三个速度各钉三个出字帧（`per` = 8 → 1/9/17，
  4 → 1/5/9，1 → 1/2/3，1-based 的打字机计时）；
  ② 走游戏自己的帧循环（DAISY 的盒子）：盒子的第一帧 `revealed == 0`，
  首字在**它下一帧**，之后每 MID 的 4 帧一个。盒子落在哪一帧由循环自己读
  出来（不写死），这样钉的是"盒子 + 1"，而不是某个偏移。
- `debug_proto::tests::typewriter_cadence_matches_decomp`：原来用 `tap A`
  （`tap` 两帧后才发记录，看不到盒子那一帧），改成 `press A` + `state`，
  于是能断言"盒子那一帧 shown 0、下一帧 1、之后每 4 帧 +1"。
- `option_menu_adjusts_speed_and_anim` 的 FAST 注释、以及
  `the_pause_and_fill_codes_hold_the_printer` / `the_escape_and_wait_se_codes`
  的 tick 次数，都按新节拍对齐（`per = 1` 时"第 2 个 tick 出第 2 个字"没有变，
  变的是盒子那一帧不再算一帧）。

## 4. 新场景 `field_typing`

- 场景数 **58 → 59**：`scripts/visual_oracle.py` 的 `SCENES`（`battery.sh`
  与 `docs/TEST_REGRESSION.md` 同步；`app_tests` 的期望数 1371 → 1372）。
- 驱动见 §1.1；`SCENE_TYPING_FRAMES = 14` 是**同一索引**：ROM 侧
  `hold A 1` + `wait 13` + `shot`（`shot` 再跑一帧）落在第 14 帧；端口侧
  `press a` + `step 14`（`step` 补一帧释放帧）也是第 14 帧。
- 抓到的就是"打到第 2 个字"那一相（"Th" of "There's a movie on TV."）。
- **判别性**：改前 **33 px**（bbox `[22,124,28,133]`，第二个字的字格），
  改后 **0 px**。
  - 注意 oracle 自己的 verdict 阈值是 0.5%：33 px = 0.086%，所以改前那一跑
    verdict 也是 `pass`。这一片看的是 **px 数**，不是 verdict。
- 稳定：同一脚本连跑五次，真机与端口两边五次都落同一帧、同一结果
  （§5.2 的 sha256 表）。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1372 passed / 0 failed / 10 ignored**（改前 1371 + 新增 1） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m895/play` | **13/13，exit 0**（见 §5.1） |
| `python3 scripts/visual_oracle.py --scenes bedroom,field_dialogue,field_typing,pokecenter` | **exit 0**：四个场景全 **0 px**，校准 3/3（连跑五次都 0 px，见 §5.2） |
| `python3 scripts/content_regression.py` | **37/37，exit 0**（见 §5.3） |
| `bash scripts/battery.sh`（全量） | **exit 0，21/21 阶段 PASS，32 分 47 秒**（见 §5.4） |

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m895/play` → exit 0：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 841.3}
```

日志归档 `playthrough.log`。M893 那次红在 m11
（"找不到路"/"买不起 3 个 REPEL"），这次 m11 一次过（`won on attempt 1`）；
白屏 6 次都走了它自己的重试路径。**驱动器/预算一个字没改。**

### 5.2 oracle（同一场景连跑五次）

| 跑次 | ROM PNG sha256[:16] | 端口 PNG sha256[:16] | diff |
|---|---|---|---|
| 1（`field_typing` 单跑） | `fd7ae56d7e4dec66` | `55d1616cb7ce5d39` | 0 px |
| 2（四场景） | `fd7ae56d7e4dec66` | `55d1616cb7ce5d39` | 0 px |
| 3（四场景，独立复跑） | `fd7ae56d7e4dec66` | `55d1616cb7ce5d39` | 0 px |
| 4（电池里的全 59 场景） | `fd7ae56d7e4dec66` | `55d1616cb7ce5d39` | 0 px |
| 5（收工前最终树再跑一遍） | `fd7ae56d7e4dec66` | `55d1616cb7ce5d39` | 0 px |

两边五次都是**同一份字节**（连 sha256 都一样）——场景确定性没问题。

### 5.3 content_regression

`python3 scripts/content_regression.py --output /tmp/m895/content` → exit 0，
**37/37 pass**（48.3s）。

### 5.4 battery（全量）

`bash scripts/battery.sh --out /tmp/m895/battery` → **exit 0，全部 21 个阶段
PASS，总时长 32 分 47 秒**（日志与各阶段证据归档 `battery.log` 与
`oracle_59scenes_report.json`）。要点：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（1372 / 313 / 编译检查） |
| `content` | PASS 48s（37/37） |
| `oracle` | **PASS 478s：全 59 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 841s（13/13） |
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS |
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` / `blocking` | 全 PASS |

**逐项对照改动前**：把这一跑的全 59 场景报告与
`docs/regression-m892/oracle_58scenes_report.json`（改动前最后一次全量）逐场
比，**58 个公共场景一个都没变**（`differing scenes: []`），6 个既有非零场景
（`intro_gender` 6 / `battle_move_anim` 182 / `summary_flip` 26 /
`starter_yesno` 20 / `save_prompt` 2 / `naming_screen` 19 px）**数值一字不差**
——也就是说这一片除了新场景本身，没有动到任何一帧别的画面。

收工前又在**最终树**上复验了一遍（改完注释之后）：`cargo build -p
firered-app --release` + `cargo test -p firered-app --lib`（1372/0/10）+
`cargo test -p firered-data --lib`（313/0）+ 四场景 oracle（exit 0、全 0 px、
`field_typing` 两张 PNG 的 sha256 与前面几次相同）。电池那一跑与最终树之间
只差注释（`game.rs` 的 `printer_started` 文档注释、`visual_oracle.py` 的
`SCENE_TYPING_FRAMES` 注释），没有代码差别。

## 6. 还欠的 / 不确定

1. **盒子的到达时机是另一条轴（真实差异，这一片没改）**：真机的盒子比端口
   晚 3-4 帧才出现（ROM 的 `Task_DrawFieldMessageBox` 本身要两帧
   LoadGfx + Draw，脚本的 `lockall`/`checkplayergender` 大概还占 1-2 帧，
   端口这边脚本的前几条命令不花帧）。那 3-4 帧里带一个 ±1：真机截屏与
   它自己的帧计数器差一帧（M857/M882 量过，M895 这一跑的探针也能看出这
   个歧义），所以"3"与"4"两种读法都说得通。门控是"同一帧号"比，所以这条
   轴被 8 帧周期吸收掉了：它不影响门控帧的像素（§4 的判别性就是证据），
   但它是**真实存在**的节奏差，要单独一片量——而且改它动的是脚本/任务
   节奏，不是打印机，跟这一片不是同一族。
2. **页翻后的首字**：原作里 `\p` 的 `RENDER_STATE_CLEAR`/`WAIT` 不碰
   `delayCounter`，所以翻页后首字应当在恢复后约 `per - 1` 帧；端口仍是
   `per` 帧（`frame_acc = 0`）。约 1 帧的差，**没量也没改**（门控不覆盖
   翻页）。
3. **门控只抓 SLOW 那一相**：MID / FAST 只用探针量过（§1.2），没进场景。
   三个速度的规律一致（真机恒为"盒子 + 1"），所以门控放在 SLOW 是取了
   窗口最宽、最稳的那一相。
4. **其它文本路径没动**：对战消息框（`B_WIN_MSG`）、Oak speech、白屏恢复语、
   进化收尾页各有自己的打印机时钟。如果它们的首字也是"等满 `per` 帧"，
   那是同一族问题的另一份账——这一片按"只改门控照出来的那一处"的规矩没碰。
5. **驱动器一个字没改**：这一片没有改 `scripts/frlg.py` /
   `playthrough_frlg.py` / `content_regression.py` 的任何预算或节奏
   （M893 那次就是栽在这里）。
