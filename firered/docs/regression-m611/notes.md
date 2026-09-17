# M611 — Oak 讲话的 `\p` 停车模型（一段一段读）

## 一、机制

ROM 的打印机在每处 `\p` 停下等 A（`TextPrinterWaitWithDownArrow` → 按键后回
`RENDER_STATE_HANDLE_CHAR` 继续印下一段）。端口的 `revealed` 原来是**整条消息**的
字符数，于是一条消息会一口气印完、等待光标只在字符数正好落在边界的那几帧闪一下。

现在 `IntroScene` 多一个 `sub`：当前第几段（`GameText::new(text).pages()` 按 `\p` 切），
`revealed` 改成**段内**字符数。

- 段内没印完：4 帧/字（Oak 段；说明/皮卡丘段仍是 `speed = 0` 一次全出），A/B 跳到**本段**
  末尾。
- 停在 `\p`（还有下一段）：A 把 `sub += 1`、`revealed = 0`，**翻页不发生**。
- 停在最后一段（含尾部 `\p` 切出的空段）：A 才翻页（其余页号的逻辑不变）。

`intro_parked` 改成按段判断：段内印完 **且**（还有下一段 / 本段以 `\p` 收 / 本段是尾部空段）
→ 等待光标抬起并按其自己的相位钟闪。

绘制侧：停在尾部空段时，**显示上一段**（真机就是这样——那段话留在框里，光标压在它后面），
且按「整段已印完」画，而不是按空段的 0 字。

## 二、真机对照

`intro_oak` 场景（第 26 个场景之一）的 savestate 就是「欢迎词停在最后一段、光标抬起」那一帧：
改造后仍 **0 px**（期间抓到过一次回归：停在尾部空段时按 0 字画，框是空的 → 修正后
`ours_intro_oak_f00` 与真机逐像素相同）。

单测 `the_oak_speech_reads_one_paragraph_at_a_time`：第一段印完后 `sub` 仍为 0、`revealed`
等于段长；按 A 后 `sub = 1`、`revealed = 0` 且**页号不变**；走到最后一段再按 A 才翻页。
`the_intro_parks_on_every_page_break` 改成按段断言（中间段停、尾部空段停、没有 `\p` 的招牌不停）。

驱动侧：`intro_oak` 的端口驱动不再等 `shown >= 135`（那是整条消息的总字数），改成等
`intro.sub == intro.subs - 1`（调试协议新增 `sub` / `subs` 两个字段）。

app 1107 通过 / data 271；oracle 全电池不回归。
