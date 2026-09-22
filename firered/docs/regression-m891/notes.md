# M891 — 关卡 PC 的「开机 → 那几句文案 → 选择器」小状态机

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`PcAfter` + `PcMenu`
的 `msgs`/`msg_after`、`draw_pc_field_box`、选择器两行改走 `msgbox` 页、开终端
那一拍、`pc_msg` 调试字段、M891 的新单测与九个旧单测的驱动）、
`scripts/visual_oracle.py`（新场景 `pc_boot_message`、三条存储场景的驱动改成
"按脚本的拍数按 A"）、`scripts/battery.sh` 与 `docs/TEST_REGRESSION.md` 的场景数、
`docs/regression-m891/`。

## 1. 每一拍（谁等谁、几次 A）

`data/scripts/pc.inc` + `data/scripts/std_msgbox.inc` + `src/scrcmd.c`。
`msgbox T` = `loadword 0, T` + `callstd MSGBOX_DEFAULT`，而 `Std_MsgboxDefault`
（std_msgbox.inc:18-22）是 **`message` + `waitmessage` + `waitbuttonpress`**：

* `message`（`ScrCmd_message`，scrcmd.c:1264）→ `ShowFieldMessage`：把字打进野外**窗口 0**
  （`DrawDialogueFrame(0)`，打印机 pen = 窗口的 (0, 1)，见 `AddTextPrinterParameterized2`，
  new_menu_helpers.c:402-421），**不等按键**；
* `waitmessage` → `SetupNativeScript(ctx, IsFieldMessageBoxHidden)`：等**打完**
  （`Task_DrawFieldMessageBox` 的 state 2 在打印器停下时把 `sMessageBoxType` 置回
  HIDDEN，field_message_box.c:43-49）；
* `waitbuttonpress` → `WaitForAorBPress`（scrcmd.c:1313-1318）：**A 或 B** 才算过。

| 拍 | 脚本 / 代码 | 屏幕 | 等什么 | 端口 |
|---|---|---|---|---|
| A#1 | `EventScript_PC`:2-10：`lockall` → `setvar VAR_0x8004, 0` → `special AnimatePcTurnOn`（**不等**它，`Task_AnimatePcTurnOn` 五个六帧状态自己跑，field_specials.c:212-240）→ `playse SE_PC_ON` → `msgbox Text_BootedUpPC` | 野外 + 开机句 "PLAYER booted up the PC."（机器在闪，30 帧后停在亮） | 打完 + A/B | ✅ 一拍：`start_pc_turn_on()` + `SE_PC_ON` + `msgs = ["… booted up the PC."]`，`msg_after = Selector` |
| A#2 | `EventScript_PCMainMenu`:21-27：`message Text_AccessWhichPC` + `waitmessage` + `special CreatePCMenu` + `waitstate` | **选择器** + 底下那句 "Which PC should be accessed?"（**同一口窗口 0 被重画**，所以开机句消失） | `waitstate` 等选择器自己的任务（`waitbuttonpress` 是上一条的） | ✅ 拍完开机句 → `selecting = true`；提示句由 `draw_pc_selector` 画着一直留着 |
| A#3 | 选择器的行 → `EventScript_ChoosePCMenu`:29-38 的 `switch VAR_RESULT` | 选择器（光标行由 A 定） | — | ✅ 第 0/1 行各 `playse SE_PC_LOGIN`（:34/:50） |
| A#4 | `EventScript_AccessPokemonStorage`:48-51（或 `EventScript_AccessPlayersPC`:40-43）：`playse SE_PC_LOGIN` → `msgbox Text_AccessedSomeonesPC`（`FLAG_SYS_NOT_SOMEONES_PC` 置位时是 `Text_AccessedBillsPC`）/ `Text_AccessedPlayersPC` | "Accessed Someone's PC." / "Accessed BILL's PC." / "Accessed PLAYER's PC." | 打完 + A/B | ✅ 页 1 |
| A#5 | 存储那条路还有一句：`msgbox Text_OpenedPkmnStorage`（:52）→ 然后才是 `special ShowPokemonStorageSystemPC` + `waitstate` | "POKéMON Storage System opened."，**之后**才切到存储屏 | 打完 + A/B | ✅ 页 2（玩家 PC 那条只有一页） |
| A#6 | 存储屏自己的根菜单（M889）：光标第 0 行 = `WITHDRAW POKéMON` → `FadeScreen` + `EnterPokeStorage` | 箱子页 | 54 帧开机 | ✅（M889 已做） |
| 关机 | `EventScript_TurnOffPC`:78-85：`setvar VAR_0x8004, 0` → `playse SE_PC_OFF` → `special AnimatePcTurnOff`（**没有文案**）→ `releaseall` | 回野外、机器灭 | — | ✅ M890 已接（SE_PC_OFF + 写回 `PCOff`），本轮把 `VAR_0x8004` 的复位点在两处都留了注释 |

**所以"A 的次数"就是屏幕的坐标**：2 拍到选择器、5 拍到存储根菜单、6 拍进箱子、
玩家 PC 那条 4 拍（选择器第 1 行 + 一句 "Accessed …'s PC."）。
M890 之前端口是"1 拍到选择器、2 拍到根菜单"，现在与原作**逐拍对齐**。

## 2. 怎么落的

* `PcMenu` 多两件状态：`msgs: Vec<String>`（当前那一页在最前）与 `msg_after:
  PcAfter`（页翻完跑什么：`Selector` / `StorageMenu` / `PlayerPc`）。
  开关卡终端（`MB_PC` 的 A）时推进开机句 + `PcAfter::Selector`。
* 输入：`msgs` 非空时**只认 A/B**（`WaitForAorBPress`），翻掉最后一页就
  `run_msg_after()` 切到下一屏；选择器两行改成把文案推进 `msgs`，不再直接切屏。
* 绘制：`msgs` 非空时整屏就画那口野外对话框 + 那一行（`draw_pc_field_box`，
  与 M889 的逐行描述、M890 的选择器提示**共用**同一函数：外围 `draw_field_message_frame`、
  208x32 白底、pen (16, 121)，行距 15）。
* 关机器那格（metatile）与 `SE_PC_ON` / `SE_PC_OFF` 是 M890 那两处（`VAR_0x8004`
  复位 + `AnimatePcTurnOn/Off`）—— 本轮没再动，只是把"为什么那行 `setvar` 不能少"
  写在了注释里。

## 3. 场景与逐帧数字

* **新场景 `pc_boot_message`（57 → 58）**：ROM = 那条老走法（Viridian 中心 → (11,2)）
  + 420 帧姿态等待 + **一次 A**；端口 = warp + 150 帧（角落男孩姿态）+ 一次 A。
  抓的就是"开机句打完、等 A"那一帧。
* 三条存储场景的**驱动**改成按脚本的拍数按 A（`pc_storage_empty` 里 #1 是开终端
  那一下，然后 #2..#6；`pc_pokemon_storage` 再多一拍 #6 进箱子），中途用
  `pc_msg` 断言每一页确实是那一句 —— **门控没动**。
* `python3 scripts/visual_oracle.py --scenes bedroom,pc_boot_message,pc_selector,pc_storage_menu,pc_storage_menu_deposit,pc_pokemon_storage,pc_storage_empty,pc_item_storage,pokecenter`
  ⇒ **九个全 0 px**，校准 3/3（`oracle_9scenes_report.json`）：

```
bedroom 0 / pc_boot_message 0 / pc_selector 0 / pc_storage_menu 0 /
pc_storage_menu_deposit 0 / pc_pokemon_storage 0 / pc_storage_empty 0 /
pc_item_storage 0 / pokecenter 0
```

* 两句 "Accessed…" 的**帧**也单独比过（`rom_accessed_someones_pc.png` /
  `rom_storage_opened.png` = M884 探针的 `p4a`/`p5a`，与端口同名的两张图）：
  除角落男孩的姿态外 **0 px**（那两张探针帧没写"等姿态"那 420 帧，所以留有 66 px
  的角落差；本切片新场景走的是带等待的那条驱动）。
* **全 58 场景（电池里那一跑）**：exit 0，**58 个全 pass**，其中
  `pc_boot_message`、`pc_selector`、两个 `pc_storage_menu*`、
  `pc_pokemon_storage`、`pc_storage_empty`、`pc_item_storage`、`pokecenter`、
  `bedroom` 都是 **0 px**；其余非零的仍是既有动画余量。日志
  `oracle_58scenes.log`、报表 `oracle_58scenes_report.json`。

## 4. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1361 passed / 0 failed / 10 ignored**（M891 新增一条 `the_field_terminal_walks_the_scripts_message_beats`；另有九个旧单测的驱动按新拍数补齐，三个共用 fixture 也改成按拍数） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle 九场景 | exit 0，**九个全 0 px**（含新场景与七个点名场景） |
| oracle 全 58 场景（严格模式） | exit 0，**58 个全 pass**，九个 PC 场景全 0 px |
| `python3 scripts/content_regression.py` | **37/37**，exit 0（含 `bedroom_pc`） |
| `python3 scripts/playthrough_frlg.py` | **13/13，840.4 s，exit 0**（467 场战斗、6 次白屏；`playthrough.log`） |
| `bash scripts/battery.sh --out /tmp/m891/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，32 分 16 秒，exit 0**（oracle 479 s 全 58 场景、playthrough 841 s 13/13；`battery.log`） |

## 5. 还欠的 / 不确定

1. **文案是"一次打出来"，不是逐字冒**：原作的 `waitmessage` 等的是打印器的进度
   （速度按 OPTION 里的文本速度），端口这一页直接整句出现。**帧**上没有差别
   （场景抓的是打完的那一帧），差的只是那零点几秒的观感 —— 要接的话得给
   `msgs` 配一个逐字计数器（端口 `Dialogue` 里已有 `revealed` 那套）。
2. **大木的 PC（评分）与名人堂 PC 仍只有行、没有屏**（M890 §7 未变）：两个 flag
   打开时行列得出来，A 不切屏；它们各自脚本的第一句（"Accessed PROF. OAK's PC." /
   "Accessed {PLAYER}'s PC." 那类）也没接。
3. **玩家 PC 那台菜单仍是 M883 的 stand-in**（多 `POKéMON STORAGE` / `HEAL POKéMON`，
   少 MAILBOX）—— 与 M890 §7 同。
4. **`FLAG_SYS_PC_STORAGE_DISABLED`**（一岛那句 "usual PC services unavailable"）
   没接：没有场景走到。
5. `pc_msg` / `pc_select` / `pc_leaving` 三个调试字段现在都暴露给驱动器；它们是
   "这一拍在哪一页"的唯一可观测面（探针帧本身也是门控，但驱动要能自己断言）。
