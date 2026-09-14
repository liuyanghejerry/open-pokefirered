# M442 — 双打：分页开场（Intro 相位）

M436 记的余量：双打的开场文案是**不分页**的（只用 `messages.last()` 挂一行，之后还会在
首轮结算里被当页重放）。本轮补上真正的开场相位。

## 做了什么

- 新增 `DPhase::Intro`：战斗一开就是它，把 `new_trainer` 塞进队列的送出文案**一页一页**
  过——每页 `INTRO_PAGE_FRAMES = 60` 帧自动翻页，A 立即跳过（与单打开场的 A 快进同构）；
- **四框要等文案过完才开始滑入**：`box_entry_t` 在 Intro 期间不计数，所以
  `StartHealthboxSlideIn` 的 43 帧从最后一页之后才开始（此前是从战斗第一帧起）；
- 文案过完后：`intro_last` 留住**最后一页**（ROM 里送出最后一句在滑入期间仍挂在框上），
  队列里送出自己的几行**丢弃**（不再被首轮结算当页重放），进场特性（威吓等）在它们
  **之后**入队的行则保留给首轮结算；
- `box_text()`：Intro → 当前页；Choose 且框还在滑入 → `intro_last`；滑入完成 → 行动提示。

## 验证

- 新增 `the_send_out_pages_before_the_menu`：开局在 Intro（4 页：want to battle / Go! /
  两个 come on）、60 帧后自动翻到第 2 页而框仍未动、三次 A 跳完后进入 Choose 且最后一页
  留在框里、送出文案不在结算队列、滑入 43 帧后变行动提示且框就位；
- 受影响的测试全部补齐开场：10 个 `session()`/`setup()` 构造器加 `settle_intro()`
  （A 跳页），game.rs 三个流程测试与 Trainer Tower 测试各补 4 次 A；
- `capture_doubles_screens` 增加 `sendout_page.png`（本目录 `screens/`，已肉眼核对：
  场地四只 + 框里 "GIA & JES want to battle!" + 四框都还没入场）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 710 全绿（app 552 + data 158，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins，A 连打即可跳过开场）/ m01–m05 |

## 已知余量

- 单打的送出是**逐字打字机 + 立绘/球入场**；双打这轮只做了"分页"，球的抛出/宝可梦
  入场动画仍是开战即在场（单打有 `SEND_OUT_LEN` 那套，双打没有）——记档待做；
- 每页 60 帧是取的整数拍子（原作靠文本长度 + 脚本 wait），没有双打 savestate 可量。

## 下一刀

双打的送出动画（球抛出 + 宝可梦入场，照单打那条链路的做法）或列表屏的正式 oracle 场景。
