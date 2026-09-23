# M897 — 场地消息框「翻页之后的首字」：真机要等窗口的下一次 copy

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`Dialogue` 的翻页路径）、
`crates/firered-app/src/game.rs` 的单测、`scripts/visual_oracle.py`（新场景
`field_page`，逐帧严格 0 px）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`
（场景数 60 → 61）、`docs/regression-m897/`。

## 0. 结论

照 M895/M896 的路子：**先加覆盖它的门控，再只改门控证明的那一处**。

1. **量准了**（两侧同一帧号栅格，连"按键那一帧"都抓到了，§1.1）：真机在 `\p`
   翻页按键那一帧起，**旧页的像素还留着 4 帧**（按键帧 + 4 帧，共 5 帧），
   新页的**清屏与首字在第 5 帧一起上屏**；端口原来**按键那一帧就清屏**、
   首字在第 **4** 帧 —— **清屏早 5 帧、首字早 1 帧**。
   * M895 §6.2 记的"原作约 `per - 1` 帧、端口 `per` 帧"**两个数都不对**（方向也
     反了）：真机是 **`per + 1`**（MID 5 帧），端口是 **`per`**（4 帧）。
2. **源头（逐行）**：`\p` 的 `RENDER_STATE_CLEAR` 释放帧只调
   `FillWindowPixelBuffer` 写窗口**缓冲**，`RenderText` 返回 `RENDER_UPDATE`；
   而 `RunTextPrinters` 只在 `RENDER_PRINT` 时 `CopyWindowToVram`
   （src/text_printer.c:108-127）。所以清屏要等**下一次 copy** —— 那正是新页
   首字的 `RENDER_PRINT`：清屏与首字同一帧到达屏幕（copy 自己还带 M896 量过
   的那一帧延迟）。
3. **只改一处**：`Dialogue` 加 `turn_pending` / `turn_wait` + `finish_turn()`。
   `advance()` 的翻页分支只**挂起**（`turn_pending = true`）；`tick()` 把原作
   那条链一帧一帧走完（释放帧 + `per - 1` 倒计时），最后由首字那一帧把页翻
   过去（`page += 1`、`revealed = 1`、计数器复位）。
4. **门控**：新场景 `field_page`（翻页按键后 12 帧逐帧比，进
   `SEQUENCE_EXACT_SCENES`：每帧必须 0 px）改后**全 0 px**；**判别性**：临时把
   翻页分支改回旧行为 → `f0=924px, f1=924px, f2=924px, f3=928px, f7=34px` 当场红
   （§4）。
5. **改完第一件事**跑 playthrough：**13/13**（467 战 / 6 白屏 / 840.6s，与
   M895/M896 的 467/6 一字不差 —— 驱动器没被带歪，§5.1）。

## 1. 怎么量的

### 1.1 两侧同一栅格，而且这次**按键那一帧本身**也抓到了

| | ROM（mGBA，`press`/`release` 不花帧）| 端口（debug server）|
|---|---|---|
| 抓按键帧 | `press A`（不跑帧）+ `shot`（跑一帧再截）= **按键帧本身** | `press_sequence(["a"])` + `wait_until <永不成立> max_frames=1`：只走一帧、**不走 `debug_step` 尾部那格释放帧**（debug_srv.rs:197-206）→ `capture_frame` 抓到的就是按键帧 |
| 之后的帧 | `release A`（不跑帧）+ 每帧一张 `shot` | `step_frames(1)` + 每帧一张 `capture_frame` |
| 采样口径 | `shot` = 刚跑完那一帧的像素（M896 §1.1 消过歧义）| `capture_frame` = 当前状态的绘制（`debug_srv.rs:385-395`，不跑帧）|

驱动（两侧帧号完全一致）：走位到自家 1F 电视那格 → **A**（盒子，帧 0）→
240 帧 → **A**（页 1 的 `\l`，帧 240）→ 80 帧 → **A**（页末的 `\p`，帧 320）→
逐帧抓 12 帧。探针那一跑把 `\p` 的按键放在帧 **340**（`\l` 放在 260），
抓了 0..370 全帧（探针脚本与日志见 `probes/`、`rom_field_page_script.txt`）。

文本是电视那条（`PalletTown_PlayersHouse_1F`）：

```
There's a movie on TV.\nFour boys are walking on railroad\ltracks.\p…I better go, too.
```

页 1 = 62 字，`\l` 卡在第 55 字后；MID（4 帧/字）下两边停住的位置：
端口 `\l` 停在 **220**、`\p` 停在 **275**（§4 的按键帧是 240 / 320），真机对应
**229** / **~283** —— 两次按键的余量：`\l` 那次 20 / 11 帧、`\p` 那次 45 / 37 帧
（都够，`\l` 那次比 `\p` 紧；§4 的 240 / 80 帧就是这么定的）。
（探针那一跑按键在 260 / 340，端口 `\p` 停在 295、真机 ~303：差值一样。）

### 1.2 真机自己的逐帧台阶（`shot` 相邻两张的差，MID）

| 帧 | 差 | bbox | 是什么 |
|---|---|---|---|
| 260 | 0 px | — | `\l` 按键那一帧：**屏幕上什么都不动** |
| 261 | 40 px | (200,139)-(210,145) | 等待光标被擦掉（`TextPrinterClearDownArrow`）|
| 262..269 | 1291 → 589 px | 盒内 | 滚动 2px/帧（8 帧走完 15px）|
| 274 | 26 px | (16,140)-(21,148) | 滚动后首字 't'（= 按键 + 14）|
| 303 / 312 / 321 / 330 / 339 | 29-40 px | (53,138)-(63,146) | `\p` 停住后等待光标的**5 个姿势**（每 9 帧一个）|
| **340** | **0 px** | — | **`\p` 按键那一帧：旧页照样不动** |
| 341..344 | 0 px | — | 旧页的像素**冻在那里**（缓冲没被 copy）|
| **345** | **968 px** | (16,124)-(200,148) | **清屏 + 新页首字 '…' 一起上屏**（= 按键 + 5 = `per + 1`）|
| 349 / 353 / 357 / 361 / 365 / 369 | 34 / 0 / 36 / 31 / 26 / 26 px | 字格 | 之后每 4 帧一个字（353 是空格，没有像素差）|

### 1.3 跨侧逐帧比（量化到 GBA 5bit 后，M896 那套）

| 帧（`\p` 按键 = 0）| 端口改前 | 端口改后 | 端口那一帧的 `dlg` |
|---|---|---|---|
| -1（339）| 29 px（只有箭头格）| 29 px（只有箭头格）| page 0 / shown 62 / 旧页 |
| **0（340）** | **964 px（盒子已清空）** | **0 px（旧页不动）** | page 0（挂起）|
| +1..+3 | 964 px | 0 px | page 0 / turning |
| +4（344）| 968 px（空盒 + '…'）| 0 px | page 0 / turning |
| **+5（345）** | 0 px | **0 px**（两侧同一件事）| **page 1 / shown 1** |
| +8（348）| 34 px（端口多一个字）| 0 px | page 1 / shown 2 |
| +16 / +20 / +24 / +28 | 34 / 36 / 31 / 26 / 26 px | 0 px | 每 4 帧 +1 |

- 改前那一列就是"清屏早 5 帧 + 首字早 1 帧"：`f0..f4` 是空盒对着真机的旧页，
  `f8` 起是端口领先一个字。
- 改后只有 `f-1..f+4` 的**箭头格**（`(53,138)-(63,145)`，29 px）—— 那是等待
  光标自己的时钟（§4），两侧在按键帧都把它**冻住**了。

### 1.4 顺带量到的**另一条**（`\l` 滚动，这一片**没改**，见 §6.1）

跨侧逐帧比（探针那一跑，`\l` 按键 = 260）：

| 帧 | 差 | 谁早 |
|---|---|---|
| 260 | 40 px（箭头格）| 端口的清箭头在**按键帧**、真机在 **261** → 端口早 1 帧 |
| 261..268 | 1227 → 589 px | 端口的第一格滚动在 **261**、真机在 **262** → 早 1 帧 |
| 269 / 270 | 0 px | 两边都到位 |
| 271..273 | 26 px | 端口滚动后的首字 't' 在 **271**、真机在 **274** → **早 3 帧** |
| 275 / 279 / 283 | 19 / 30 / 26 px | 之后每 4 帧一个字，一直领先 3 帧 |

结论：`\l` 那条是"每帧自己 copy"（`RENDER_STATE_SCROLL` 里有
`CopyWindowToVram`，src/text.c:895），链不同（§2 表里第二行），要单独一片量。

## 2. 原作那条链（逐行）

```
页末的 `\p`（CHAR_PROMPT_CLEAR）在 HANDLE_CHAR 里被吃掉
   → state = RENDER_STATE_CLEAR（src/text.c:796-799）→ RENDER_UPDATE（不 copy）
按键那一帧（CLEAR）:
   TextPrinterWaitWithDownArrow → TRUE（JOY_NEW(A|B)，:550-567）
   → FillWindowPixelBuffer（写窗口缓冲，**不 copy**）+ pen 复位 + state = HANDLE_CHAR（:863-871）
   → RENDER_UPDATE
之后 per-1 帧:
   HANDLE_CHAR 的 delayCounter--（:642-651）—— 这期间屏幕上什么都不换（没 copy）
第 per 帧:
   delayCounter == 0 → 打新页首字 → RENDER_PRINT
   → RunTextPrinters 里 CopyWindowToVram（src/text_printer.c:108-127）
下一帧:
   缓冲里的「清屏 + 首字」一起上屏（copy 的 +1 就是 M896 量过的那一格）
```

端口对应：

| 原作 | 端口（改后）|
|---|---|
| `\p` 消费 → CLEAR | `advance()` 到页末 → `turn_pending = true`（屏幕不动）|
| 按键帧 = 释放帧（写缓冲，不 copy）| `turn_wait` 的第 1 格 |
| `per - 1` 倒计时 | `turn_wait` 的第 2..`per` 格（`tick()` 里 `> per` 才翻）|
| 首字 = `RENDER_PRINT` = **那次 copy** | `finish_turn()`：`page += 1`、`revealed = 1`、计数器复位、`apply_controls()` |
| 下一帧上屏 | **同一帧**（端口自己画；它的"打印机帧"本来就等于真机的"屏幕帧"，M895/M896）|

**为什么端口是 `per + 1` 帧**：端口的打印机帧 = 真机的 write 帧 + 1（盒子落地
时那格偏移就是这么来的，M896 §2），真机的 write 在按键后 `per` 帧，所以端口
的首字落在按键后 `per + 1` 帧 —— MID 5 帧、SLOW 9 帧、FAST 2 帧（单测钉住）。

## 3. 改了什么（就一处）

`crates/firered-app/src/game.rs`：

- `Dialogue` 新增 `turn_pending: bool` + `turn_wait: u8`（`new` 里 `false` / 0），
  文档注释按上面那条链写清楚。
- `finish_turn()`：把页翻过去 —— `page += 1`、`page_len` 换新、
  `revealed = min(page_len, 1)`（新页首字已打出来）、`frame_acc = 0`、
  `scrolls_done` / `scroll_px` / `scroll_running` / `controls_done` 复位、
  `apply_controls()`。
- `advance()` 的翻页分支不再当场翻页，只置 `turn_pending` / `turn_wait = 0`。
- `advance()` 开头新增一条短路：**挂起期间又按一下** → `finish_turn()` 然后落到
  下面"打印本段剩余"那条（照 `canABSpeedUpPrint` 的语义：新的一按会把
  `delayCounter` 清零，src/text.c:639-649；驱动器按得比较密，这条不能丢）。
  这一按是**打印机那一按**（真机的脚本在 `waitmessage` 过完之前不读 pad），
  所以它不能再翻一页、更不能关盒子：`advance()` 用一个 `printer_press` 记下
  "这次进来时正挂起"，末尾那两条（翻页 / 关闭）就跳过它。**这条对现有语料
  触发不到**（见 §3.1），但模型上是必须的。其余四个早返回分支改成 `else if`
  链，**行为不变**（挂起时它们本来都为假）。
- `tick()` 最前面（在等待光标时钟**之前**）新增挂起分支：`turn_wait += 1`，
  `> per` 就 `finish_turn()`；顺带让等待光标的时钟在那几帧**冻住**（真机那几
  帧没有 copy，姿势也不换）。
- `debug_state()` 的 `dlg` 多一个 `turning` 读数（驱动/探针认这一相用），
  其余键不变。

**没有**碰：`\l` 滚动那条（§6.1）、`{PAUSE_UNTIL_PRESS}` 的恢复（§6.2）、
打字中按下/AB 加速、`mode == dialog` 那一层（脚本/输入状态机）、M895 的
`printer_started`、M896 的 `box_age` / `tick_box` / `box_landed`、钓鱼竿那条
`Dialogue`（`tick_fishing_box`）、对战消息框与 Oak speech / 白屏 / 进化的
文本路径、驱动器（`scripts/frlg.py` / `playthrough_frlg.py` /
`content_regression.py`）一个字没改。

单测：

- 新增 `game::tests::a_pages_first_glyph_lands_per_frames_after_the_turn`：
  三速度钉"按键后第几帧翻页 + 首字"（`per` = 8 → **9**、4 → **5**、1 → **2**），
  以及"倒计时那几帧 `page` 还在旧页、`revealed` 还是旧页最后一个字"、
  "翻过来的下一拍仍是 `per` 帧"。
- 新增 `game::tests::a_press_inside_the_turn_is_the_printers`：挂起期间再按一下
  = 翻页落地 + 本页打完、盒子**不关**；那一页正好只有一个字（`AA\pB\pCCC`）
  也不许顺手把下一页翻掉。
- `game::tests::dialogue_page_turn_fires_se_select` 按新节拍改：SE_SELECT
  仍在按键那一下响，但页号跟着**首字那一帧**（先让盒子的时钟走完，再数
  4 帧仍是旧页、第 5 帧翻过去且 `revealed == 1`）。

### 3.1 为什么给"挂起期间再按一下"补那条短路

真机那一按只会把 `delayCounter` 清零（`hasPrintBeenSpedUp`），别的什么都不做；
端口如果不挡住，`finish_turn()` 之后会接着走"本页已完 → 翻下一页 / 关盒子"
那两条 —— 只有当**新页正好只有一个字**时才会走岔（`revealed = 1 = page_len`）。
数了一遍语料（`assets/text/lines.json`，1411 条带 `\p` 的）：

- 非末页里 **≤1 个字**的页：**7** 条（例：`…\pMy Secrets!\p…`、
  `{PLAYER}!\p…`、`There's an e-mail message here.\p…\p…`）；
- **连续两页都 ≤1 个字**的：**0** 条。

也就是说现有语料触发不到（还要叠一个"5 帧内连按两下"），但这属于模型上的
正确性，不是"顺手加的防御" —— 单测把两条路都钉住了。

## 4. 门控：新场景 `field_page`

- 场景数 **60 → 61**：`visual_oracle.py` 的 `SCENES` + `SEQUENCE_SCENES` +
  `SCENE_SEQ_FRAMES["field_page"] = SCENE_PAGE_FRAMES (= 12)` +
  `SEQUENCE_EXACT_SCENES`；`battery.sh`、`docs/TEST_REGRESSION.md` 同步；
  `app_tests` 期望 1373 → **1375**。
- 驱动（两侧同一栅格，§1.1）：盒子、`\l`（+240 帧）、`\p`（再 +80 帧）三次
  一帧 A，然后**按键后第 1..12 帧逐帧抓**。按键帧本身不在窗口里（端口那套
  普通 `press` + `step` 驱动抓不到；探针里抓到了，见 §1.2/§6.3）。
- **逐帧严格**：`SEQUENCE_EXACT_SCENES` 里加了 `field_page`（不走 0.5% 阈值）。
- **判别性（不是"顺手过"）**：把 `advance()` 的翻页分支临时改回旧行为
  （当场翻页 + `revealed = 0`）重跑这个场景 → 红（证据
  `oracle_gatecheck_pre_fix.log`）：

  ```
  AssertionError: field_page: frames must be 0 px, got
    f0=924px, f1=924px, f2=924px, f3=928px, f7=34px
  ```

  改回来 → 12 帧全 0 px、exit 0（`oracle_5scenes_report.json`、
  `oracle_61scenes_report.json` 里的 `field_page` 一栏）。
- `SCENE_EXCLUDE["field_page"] = [(53, 137, 64, 151)]`：**等待光标自己的格子**。
  ROM 每 **9** 帧换一个姿势（`downArrowDelay` 要数 `CURSOR_DELAY = 8`
  （src/text.c:11）到 0 才重画，:478-518），端口每 **8** 帧
  （`wait_frames / CURSOR_DELAY`）—— 同一条轴，`field_dialogue` 用
  `ANIMATED_SCENES` 停相位、这个场景报而不门控。两侧在按键帧都把当时那个
  姿势冻住，所以只差格子里的 29 px（改前那几帧里它贡献 40 px：
  964 → 924 就是这条带的差值，盒内那片文字一个像素都没被圈进去）。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1375 passed / 0 failed / 10 ignored**（改前 1373 + 新增 2）|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m897/play` | **13/13，exit 0**（§5.1）|
| `python3 scripts/visual_oracle.py --scenes bedroom,field_box,field_typing,field_dialogue,field_page` | **exit 0**：五个场景全 **0 px**，校准 3/3（§5.2）|
| `python3 scripts/content_regression.py` | **37/37，exit 0**（§5.3）|
| `bash scripts/battery.sh`（全量） | 见 §5.4 |

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m897/play` → exit 0：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 840.6}
```

（第一次跑被我的后台任务 600s 超时掐了，不是游戏的问题：日志停在 t=409.8s 的
`m11`、进程还在打 Route 24 的野；重跑一次走完，数字与 M895/M896 的
**467 战 / 6 白屏**逐字相同。日志归档 `playthrough.log`。）

### 5.2 oracle（四个老场景 + 新场景）

`--scenes bedroom,field_box,field_typing,field_dialogue,field_page`
→ **exit 0**，五个场景全 **0 px**，校准 3/3，`needs_review` 空
（`oracle_5scenes_report.json`，52.0 s）：

| 场景 | px | 说明 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `field_box` | 0 | M896 那个逐帧场景仍是 0 px（盒子那 4 帧没被动）|
| `field_typing` | 0 | M895 那个打字拍仍是 0 px |
| `field_dialogue` | 0 | `\l` 停住的相位（这个场景本来就是 400 帧之后，相位无关）|
| `field_page` | **0**（12 帧**每帧** 0；原始差 29 px = 光标格）| 新场景，§4 |

### 5.3 content_regression

`python3 scripts/content_regression.py --output /tmp/m897/content` → exit 0，
**37/37 pass**（48.3 s）。与 `docs/regression-m895/content_report.json` 逐条比：
**37 个 id 的状态完全一致**（包括 `pallet-npc-dialogue-parity`、
`viridian-city-sign-parity`、`fishing-old-rod-cast-and-hook` 这些走对话的）。
证据 `content_report.json` / `content_regression.log`。

### 5.4 battery（全量）

`bash scripts/battery.sh --out /tmp/m897/battery` → **exit 0，21/21 阶段 PASS，
总时长 31 分 55 秒**（日志 `battery.log`）。要点：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（1375 / 313 / 编译检查）|
| `content` | PASS 48s（37/37）|
| `oracle` | **PASS 458s：全 61 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 842s（13/13）|
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS（24s / 69s / 45s / 319s / 10s / 14s / 22s）|
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` / `blocking` | 全 PASS（`blocking` 是 REPORT，不当闸门）|

**逐项对照改动前**：把这一跑的全 61 场景报告与
`docs/regression-m896/oracle_60scenes_report.json`（改动前最后一次全量）逐场比：

- **60 个公共场景一个都没变**（`changed common scenes: []`）；
- 6 个既有非零场景（`intro_gender` 6 / `battle_move_anim` 182 /
  `summary_flip` 26 / `starter_yesno` 20 / `save_prompt` 2 /
  `naming_screen` 19 px）**数值一字不差**；
- 新场景 `field_page` 的 12 帧 = `[0,0,0,0,0,0,0,0,0,0,0,0]`（原始差 29 px =
  光标格）。

**最终树复验**：电池跑完之后又在最终树上跑了一遍
`cargo build -p firered-app --release` + `cargo test -p firered-app --lib`
（**1375 / 0 / 10**）+ `cargo test -p firered-data --lib`（**313/0**）+
五个场景的 oracle（exit 0、五场全 0 px、`field_page` 每帧 0 px）。电池与这一
棵最终树之间只差两处**注释**（都在 `visual_oracle.py`：`SCENE_PAGE_*` 的说明
与 `rom_field_page_scene_lines` 的 docstring，把原先写的"余量 > 30 帧"改成量出来
的 20 / 11 与 45 / 37 帧），没有代码差别。

## 6. 还欠的 / 不确定

1. **`\l` 滚动那条没改**（§1.4 量到了：清箭头早 1 帧、滚动早 1 帧、滚动后的
   首字早 3 帧）。它跟 `\p` **不是同一条链** —— `RENDER_STATE_SCROLL` 每帧自己
   `CopyWindowToVram`（src/text.c:881-899），"没有 copy 所以冻结"这套不适用，
   而且端口的滚动是"哪一帧走到 15px"（`FIELD_LINE_PX`）跟真机的
   `scrollDistance` 递减还差一拍。要单独一片量 + 改；这一片按"只改门控证明的
   那一处"**没碰**。门控也没盖它（窗口从 `\p` 按键后起）。
2. **`{PAUSE_UNTIL_PRESS}` 的恢复**同族：`advance()` 里 `wait_press = false`
   也是按键帧当场上效，真机那边同样要等下一次 copy；没量没改。
3. **按键帧本身没进场景**：两端都能抓（§1.1 的探针），但端口那套普通
   `press` + `step` 驱动抓不到（`debug_step` 会补释放帧），所以门控窗口从
   按键后第 1 帧起 —— 改前那一帧的差（964 px）由窗口第 1..4 帧体现，
   按键帧的像素只在探针里（§1.2）。
4. **"翻页挂起期间再按一下"这一路没单独量真机**：端口走的是 `advance()` 那条
   `finish_turn()` + "打印本段剩余"的短路（照 `canABSpeedUpPrint` +
   `hasPrintBeenSpedUp` 的语义），真机那条链（`JOY_HELD` + `delayCounter = 0`
   的逐帧行为）没有逐帧对照。驱动器不这么按（playthrough/content 全绿），
   但这条是**推断**，不是实测。
5. **挂起那 5 帧的"状态层"仍是旧页**：`dlg.page` / `dlg.shown` /
   `printer_waits_with_arrow()` / `printer_done()` 在那几帧读到的都是旧页
   （真机 `currentChar` 其实已经指着新页了，只是缓冲没 copy）。新增
   `dlg.turning` 让驱动能认这一相；现有驱动器等的是"盒子真的没了/真的到位"，
   不受影响（61 场景 + 13 里程碑全绿）。
6. **其它文本路径没动**：对战消息框（`B_WIN_MSG`）、Oak speech、白屏恢复语、
   进化收尾页各有自己的打印机时钟（`Dialogue` 只有场地框与钓竿在用）；
   钓鱼竿那条走 `tick_fishing_box`，**故意**不接这个挂起（真机钓竿框是
   `Task_Fishing` 自己的那一格）。
7. **只有 MID 那一相进场景**：SLOW / FAST 只在单测里钉了帧数
   （8 → 9、4 → 5、1 → 2），没上真机 —— 与 M895 §6.3 同款取舍。
8. **门控的判别性靠一次临时改**（§4 的 gatecheck）：那次跑的是"旧行为"，
   证据留在 `oracle_gatecheck_pre_fix.log`；树里现在没有那段临时代码
   （`git diff` 里只有正式改动）。
