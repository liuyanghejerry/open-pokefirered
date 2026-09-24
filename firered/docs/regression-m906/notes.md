# M906 — 按住 A/B 加速打字（`canABSpeedUpPrint`）：一按「上膛」+ 一个字，按住每帧一个字

日期：2026-09-24。范围：`crates/firered-app/src/game.rs`（`Dialogue` 与 `IntroScene`
两台打印机的「上膛」）、`crates/firered-app/src/battle.rs`（对战消息打印机）、
`crates/firered-app/src/debug_srv.rs` + `scripts/debug_drive.py`（新命令
`hold_button`）、`scripts/frlg.py` / `scripts/playthrough_frlg.py` /
`scripts/content_regression.py`（驱动改成「按住读盒」）、`scripts/visual_oracle.py`
（新场景 `field_hold_a`）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`
（68 → 69）、`docs/regression-m906/`。

## 0. 结论

M898 §6.2 与 M900 §6.4 挂过两次的那条账：端口的「打字中按一下 A = 把这一段剩下的字
一次打完」**与真机不是一回事**。原作（`src/text.c:638-651`）：

```c
if (JOY_HELD(A_BUTTON | B_BUTTON) && subStruct->hasPrintBeenSpedUp)
    textPrinter->delayCounter = 0;              // 上膛之后：按住 → 每帧一个字
if (textPrinter->delayCounter && textPrinter->textSpeed) {
    textPrinter->delayCounter--;
    if (gTextFlags.canABSpeedUpPrint && JOY_NEW(A_BUTTON | B_BUTTON)) {
        subStruct->hasPrintBeenSpedUp = TRUE;    // 一按只「上膛」，
        textPrinter->delayCounter = 0;           // 当场多出一个字
    }
    return RENDER_UPDATE;
}
```
`canABSpeedUpPrint` 按路径取值：**场地消息框 TRUE**（`field_message_box.c:104` 的
`AddTextPrinterDiffStyle(TRUE)`）、对战 `B_WIN_MSG`/`B_WIN_OAK_OLD_MAN` TRUE
（`battle_message.c:2778-2789`）、Oak 演讲 TRUE（`oak_speech.c:762`）、命名屏
（`naming_screen.c:754`）、菜单那类（`menu_helpers.c:29`）都是 TRUE；对战的其它
窗口 FALSE。

1. **门控**：新场景 **`field_hold_a`**（68 → 69，逐帧严格、无排除带）。
2. **改前 18/18 帧红**（跨侧 1050 → 839 px：端口把整段一次打完）；**改后 18/18 帧
   0 px**。
3. **端口三台打印机**都按上面那条改（场地框 `Dialogue` / 开场 `IntroScene` /
   对战消息框 `BattleMessage`），每台打印机各自复位「上膛」。
4. **驱动跟着改**：新语义下一次 tap 只上一个字，所以「读盒子」的动作全部改成
   **按住**（`Game::hold_advance()`，点一下 + 按住 34 帧），并量出两条驱动规矩
   （§3）。
5. **playthrough 13/13**（457 战 / 7 白屏 —— 与基线 467/6 不同，见 §5）—— 这一条
   在第二次尝试里达成了，但整场 oracle 仍然红（§1.5），所以整片没有落地。

## 1. 门控 `field_hold_a` 与逐帧读数

夹具沿用自家 1F 那台电视的文本（`field_box`/`field_scroll`/`field_typing_nl` 同一张
`house_1f.ss1`、同一段走位），驱动在盒子第 42 帧**按住** A。真机逐帧（改前自差/跨侧
两张表在 `/tmp/m906/pre_fix_table.txt`）：

| 帧 | 是什么 |
|---|---|
| 42（按键帧）| 画面不动；那一按只「上膛」，不落字 |
| 43…51 | **每帧一个字**（按住 A，`delayCounter` 每帧被清零）|
| 52 | 松手（`SCENE_HOLD_RELEASE`）|
| 55 | 恢复常规节拍后的下一个字（四帧一个）|
| 59 | 窗口末帧（`SCENE_HOLD_FRAMES` = 18）|

窗口 18 帧、两侧同帧号；`SCENE_HOLD_PRESS = 42` / `SCENE_HOLD_HELD = 10`
（按键帧 + 43…51）/ `SCENE_HOLD_FRAMES = 18`。

## 1.5 最终状态：**没有落地**（第二次回退）

这一片实现了、门控了、playthrough 也走通了（下面 §2–§5 的读数都是真的），但
**最终没有落地** —— 卡在 `scripts/visual_oracle.py` **自己内嵌的场景驱动**上：

* 整场 oracle 的对战场景（`rust_enter_rival_battle` 那条）在 `battle_intro` 处报
  `rust battle not on the menu: intro`：那些驱动还在用 `tap("a")` 读盒子，新语义下
  一次 tap 只上一个字，于是走不到「菜单」那一相。
* `visual_oracle.py` 里一共 **55 处 `tap("a")`**：其中大部分是**菜单/选择**输入
  （PC 的 `waitbuttonpress`、包、包里的行、对战选招……**这些必须保持 tap**），
  只有一部分是**读文本盒子**（对战开场/送出、PC 开机文案……）。
* 把「读盒子」那些换成 `hold_advance()` **不难，难的是相位**：很多场景的帧号是按
  「一次 tap 花 13 帧」数出来的（`battle_sendout` 那条注释里就写着 12 + 55 = 67
  帧落 bounce 相位、`rust_shake_anim_frame` 还专门绕开 tap 的 13 帧）。换成长按
  之后每处都要重新推相位，属于**驱动返工**，超出「对齐一个机制」的边界。

所以按项目纪律**整片回退**（第二次），把两次尝试的 diff 都存档：

* `/tmp/m906-attempt/m906-tracked.diff` —— 第一次（只改了 `frlg.py` /
  `playthrough_frlg.py` / `content_regression.py` 三个驱动）；
* `/tmp/m906-attempt/m906-tracked-v2.diff` —— 第二次（多修了 §4 的死锁、加了那条
  B 退出的单测，playthrough 13/13）**这一份是更好的起点**。

**要落地还得做**：把 `visual_oracle.py` 里「读盒子」的 tap 换成长按，并逐场重推
相位（对战开场/送出/招式那几场是重点）。

## 2. 改了哪一处

* `crates/firered-app/src/game.rs`
  * `Dialogue`：新字段 `pad_prev`（**上一帧**的 A/B —— 端口这一帧画的是真机上一帧
    那次 copy 的落点，打印机读的 A/B 也晚一帧）与 `sped_up`（`hasPrintBeenSpedUp`，
    新盒子复位）；`tick` 里按原作那两支推进。
  * `IntroScene`：同一对语义（开场那台打印机与场地框同一把尺）。
* `crates/firered-app/src/battle.rs`：对战消息打印机的 `sped_up` +
  `can_ab_speed_up_print`（`B_WIN_MSG` TRUE；别的窗口端口根本不打字，没有第二台
  打印机要门控）+ `pad_prev`。
* `crates/firered-app/src/debug_srv.rs` / `scripts/debug_drive.py`：新命令
  **`hold_button <btn> <frames>`** —— 跨帧按住（第一帧是上升沿、之后是 held-only、
  下一条命令的第一帧呈现松手）。`drive` 那种「每帧一个全新 `InputState`」的表达
  式做不到按住，这是门控与驱动都需要的底层能力。
* 单测：6 条（上膛那一帧多一个字 / 上膛后每帧一个字 / 新打印机复位 / 三档速度 /
  **B 退出满招学招提示**）。

## 3. 驱动跟着改（这一片真正的难处）

新语义下一次 `tap("a")` 只值一个字，于是所有「读盒子」的调用点都得改成**按住**：

* `Game::hold_advance()`（`frlg.py`）：点一下 A 再按住 `A_HOLD_FRAMES = 34` 帧。
* 调用点：`frlg.py` 的战后/交互循环、`playthrough_frlg.py` 的 `page_scene` / 护士 /
  战斗后 / BILL、`content_regression.py` 的 WARDEN 段。
* **两条量出来的规矩**（都写进注释）：
  1. **`hold` 之后必须有一个 `step`** 才呈现松手帧（`hold_button` 让按键一直按着，
     下一次 press 就没有新的 `JOY_NEW`）—— 少了它，`\p` 停等永远解不开，
     `page_scene` 会撞自己的预算上限；
  2. **菜单与盒子同时在场时，要先把盒子读完再答菜单**（见 §4）。

## 4. 撞出来的一条既有账（M907）：满四招学招提示与活盒子互相死锁

playthrough 跑到 m13（S.S. 安妮号）时卡死：状态是

```json
"mode": "menu", "menu": {"state": "summary", ...},
"notice": "CHARMELEON wants to learn SMOKESCREEN!\nBut CHARMELEON already knows\nfour moves.",
"dlg": {"page": 1, "pages": 4, "shown": 31}, "dtext": ["…rival's four pages…"]
```
—— **学招 summary（menu）与一个还在打的盒子（dialogue）同时在场上**。端口的输入
优先级是「盒子在场时菜单不接输入」（`game.rs` 的 `if self.battle.is_none() &&
self.dialogue.is_none()`），而盒子只吃 A/B 的**按住**、不吃 B；驱动那一轮只会按 B
→ 两边互相等 → 死锁（`SE_SELECT` 每 6 帧都在响，界面一动不动）。

端口的说法是「一个活盒子画在菜单上面（学招屏的信息行就是盒子的 window 7）」，
所以**修法在驱动**：`mode == "menu"` 且 `dtext` 非空时，先 `hold_advance()` 把盒子
读完，下一轮再按 B 退菜单。改完 playthrough 一直到 13/13（§5）。

**留下的账**：真机那边这条流程是「战后先答学招、再回脚本」（`PSS_MODE_SELECT_MOVE`
是整屏 UI），端口把它摆在盒子之上是**端口自己的顺序**。这一片只让驱动能走通，
notes 这条记给以后：**战后的学招提示应该在脚本的下一条 `msgbox` 之前解决**。

## 5. 验收

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1393 passed / 0 failed / 10 ignored**（基线 1386 + 7）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `playthrough_frlg.py` | **13/13，exit 0**（457 战 / 7 白屏，554.6s）|
| `visual_oracle.py`（十场）| **exit 0**：`field_hold_a` **18/18 帧 0 px**、`field_scroll` 18/18、`battle_typing` 70/70、其余 0（`intro_gender` 6）|
| `main_menu_compare.py` | **verdict: pass**（`handover` `worst_frame_diff = 0`）|
| `content_regression.py` | **37/37** |
| `bash scripts/battery.sh`（全量）| 见 §5.1 |
| 68 vs 67 逐场 | 见 §5.1 |

**战斗/白屏数变了（467/6 → 457/7）**：按住 A 读盒子的节拍与「一按跳完一段」不同，
整条时间线（因而 RNG 与偶遇顺序）跟着变。里程碑与检查项本身一个不少，这一点如实
记账。

### 5.1 电池与 69 场景

**没跑成**：电池的 `oracle` 档在 `battle_intro` 处报
`rust battle not on the menu: intro`（§1.5）——`field_hold_a` 之外的对战场景驱动
还没跟上新语义。已做的读数：十场 oracle（含 `field_hold_a` 18/18 帧 0 px）、
`menu` pass、`content` exit 0、单测 1393/0/10、playthrough 13/13（§5）。

## 6. 还欠的 / 不确定

1. **战后学招提示与脚本的顺序**（§4 那条账）：端口现在是「盒子画在学招屏上、由驱动
   先读完盒子」，真机是「先答学招、脚本再继续」。要真对齐得把学招提示挪到战场
   序列里（或至少在脚本继续之前解决），这是一条**没门控**的账。
2. **只有 MID 上了真机门控**：`field_hold_a` 走存档默认（MID 4 帧/字）；SLOW/FAST
   只在单测里钉（8/4/1 帧一个字、上膛那一下三档都成立）。
3. **`field_message_box.c` 的 `InitFieldMessageBox` 把 `canABSpeedUpPrint` 置 FALSE
   只是初值**：每条消息由 `AddTextPrinterDiffStyle(TRUE)` 重新置 TRUE —— 端口是按
   「场地盒子永远 TRUE」建模的。若哪天遇到一条走 `AddTextPrinterForMessage(FALSE)`
   的消息（那条路端口没走），要再分。
4. **对战里别的窗口**（`B_WIN_MOVE_NAME_1..4` 等）在原作是 FALSE；端口这些窗口本来
   就整句上屏、没有打字机，所以没有第二台打印机要门控（§2）。
5. **`make sw` 类工具的 `hold` 语义**：`debug_drive` 的 `hold` 会把按键留在按下状态，
   下一次 `step` 才呈现松手 —— 这条约定写进了注释，但**别的脚本**（比如
   `content_regression.py` 之类的自研循环）如果也要按住，得照这两条规矩来（§3）。
