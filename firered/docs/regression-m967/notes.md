# M967 — 收尾那一段：**757 → 271 px**（末尾的窗口里 ROM 在**打字**，而端口以为那里是空的）

日期：2026-09-26。上一片之后整段 757 px，剩下的三块里 `f119..f160` 的 **486 px 从没人看过**。
本片把它压到 **0**，整段 **757 → 271 px（0.1432%）**。

## 1. 那 486 px 是什么（**纠正了一处早先的错误读法**）

差异像素**一帧都不在 f119..f153**，全在 **f154..f160**：逐帧 `40,40,40,40,82,122,122`。

* **f154..f160**：ROM 在收尾换进那个**旁白窗**，而它**不是空的 —— 它在往里打字**，每 4 帧一个字符
  （MID 文字速度）。把字形与 `graphics/fonts/latin_normal.png` 做位图匹配（墨色 `(99,99,99)`、
  字身 `(214,214,206)`）得到 latin 单元 `0xC9,0xBB,0xC5,0xBA` = **`O`,`A`,`K`,`:`**，
  笔位 x16、墨线 y124..131。再用一次**只跑 ROM** 的加长抓图（f0..f299）读到整行：
  **"OAK: Oh, for Pete's sake…"** —— 也就是 `gText_ForPetesSake`（`src/battle_message.c:507`），
  由 `PrintOakText_ForPetesSake`（`src/battle_controller_oak_old_man.c:626`）打印，
  它的 state 1 画的就是这个窗（`BtlCtrl_DrawVoiceoverMessageFrame`，`:2238`），
  state 2 把那句放上去（`:652-653`）。
  ⇒ **M927 §1 当时的读法（"那是换窗留下的残留字形，端口不该在那里打任何字"）是错的**：
  那是一句**正在打出来的消息**。
* **f159/f160 的 +40 px**：端口自己那个按 A 的红色三角画在 `(10,141)-(20,147)`，
  因为它的**自己那套**消息（"Go! CHARMANDER!"）在 `sendout_t` 到 160 时读作"打完了"，
  而它的框里显示的其实已经是别的东西。

ROM 上的节拍（两次独立运行一致）：`O` 落在 f154（= 换窗那一帧）、`OA` 158、`OAK` 162、`OAK:` 166、
空格 170、`OAK: O` 174。

## 2. 改了什么（`battle.rs`，+96/−6）

* 新增 `VOICEOVER_LINES` + `voiceover_revealed(t, per)`：`intro_box_cleared` 那一支里，
  端口现在按**旁白窗自己的笔位** `(16, 121 + i*16)`、用 `sBattleWindowTemplates[B_WIN_OAK_OLD_MAN]`
  的调色板（`src/battle_bg.c:359-367`，palette 7）与其打印机模板
  （`sTextOnWindowsInfo_Normal[B_WIN_OAK_OLD_MAN]` x0/y1/fg2/shadow3，`src/battle_message.c:2690-2701`）
  打这两行，并从 `SEND_OUT_BOX_CLEAR` 那一帧**预置一个字符**（这是量出来的节拍）。
* `first_battle_voiceover(loss_multistring)`：原作只有 `BATTLE_TYPE_FIRST_BATTLE`
  才走到这句（`StartTrainerBattle`，`src/battle_setup.c:896-899`；控制器选择
  `src/battle_controllers.c:101`），端口里对应 `loss_multistring == 1`
  （研究所对战的 flags 里的 `RIVAL_BATTLE_TUTORIAL`，`data/maps/PalletTown_ProfessorOaksLab/scripts.inc:333`；
  22 号道路那个字是空的，`Route22/scripts.inc:61`）。
* 光标那一段加上 `&& !box_cleared`（换进来的框不是光标那个框；它自己的箭头是普通美术，
  `useAlternateDownArrow = FALSE`，`src/battle_message.c:2768-2771`）。

## 3. 数字（主树复核，落地字节）

| 段 | f000..f078 | f079..f093 | f094..f118 | **f119..f160** | **整段** | 判定 |
|---|---|---|---|---|---|---|
| M966 | 45 | 226 | 0 | **486** | 757（0.3177%） | pass |
| **M967** | 45 | 226 | 0 | **0** | **271（0.1432%）** | pass |

最差帧现在是 **f93（55 px）**，也就是 M965 记的那个粒子时钟块。
另外把带托盘的整套场景在**同一份代码**上重量：bedroom、battle_intro、battle_typing、
battle_sendout、double_battle、battle_oaks_lab_rival、battle_moves —— **全 0 px**，`strict_ok true`。

`cargo test -p firered-app --lib` = **1418 passed / 0 failed / 10 ignored**（没有测试需要改）。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1418 passed / 0 failed / 10 ignored** |
| 逐帧复核（主树） | 整段 **271**（0.1432%、`pass`）、四段 45 / 226 / 0 / 0 |
| 同码场景组 | 七个对战/托盘场景全 0 px，`strict_ok true` |
| 电池 21 阶段 | **全部 PASS**，37 分 53 秒（证据 `/tmp/m967/battery/`）—— oracle 70/70 严格通过、playthrough 13/13、内容回归 37/37 |

## 5. 还剩下的

* **45 px**（f000..f078）：托盘球精灵压在立绘上，需要 OBJ/BG 分层（M966 §5 已定性）。
* **226 px**（f079..f093）：ROM 在 t=95 把精灵层压住一帧（M965 记的确定性时钟差，最差帧就是它）。
* **窗口换入与暗场目前对每场对战都画**（M927 的模型），而原作只有旁白战
  （`BATTLE_TYPE_FIRST_BATTLE` / `BATTLE_TYPE_OLD_MAN_TUTORIAL`）才走；本片只把**文字**按这个门控，
  要给"换窗 + 暗场"本身加门控需要一份**非旁白**送出的 ROM 证据（目前没有场景覆盖）。
* 教学剩下的页（按键翻页）仍未建模：端口的模型还是"下一次按键直接开行动菜单"；
  本场景在 t=160 结束，所以只比到那行的第 2 个字符。
