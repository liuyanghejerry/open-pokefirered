# M436 — 双打界面·第九刀：消息框的提示与分页

双打的消息框此前只会显示 `messages.last()`（一条常驻的行），且 Resolve 相位用黑底
`line(...)` 把 `messages.first()` 直接盖在框上（两行文字重叠）。本轮把"框里该显示
什么"做成一个显式函数，并给菜单加上入场时序。

## 做了什么

- `DoubleBattle::box_text()`：本帧框里的内容
  - **Choose**（四框入场结束后）：原作的行动提示 `gText_WhatWillPkmnDo`
    = "What will\n{名} do?"（battle_message.c:1278，印在 B_WIN_ACTION_PROMPT 上，
    名字取**当前行动槽自己**的宝可梦）——单打同款两行；
  - **Resolve**：当前页 = `messages.first()`（`page()` 每次弹队首）；
  - **Done**：最后一条消息（原作把最后一句留在框里）；
  - 入场滑入期间仍是送出文案（本引擎的送出还没做分页，见余量）。
- **菜单时序**：新增 `BOX_ENTRY_FRAMES = 43`（115px ÷ 5px + 右框 20 帧延迟）与
  `entry_done()`，`draw` 里 Choose 的菜单/招式窗/提示只在入场结束后出现——修掉 M434
  记下的"窗口从第一帧就压着消息框"。
- 退掉两处黑底占位：`DPhase::Resolve` 的 `line(...)`（现在框本身就是当前页）与
  `DPhase::Done` 的 "Battle over! Press A."。
- `resolve_turn` 在 `turn == 0` 时清掉送出文案：那些行属于入场阶段，不该在首轮结算
  里被当页重放（它们是 `new_trainer` 塞进 `messages` 的）。

## 验证

- 新增 `box_carries_the_prompt_and_the_pages`：入场第 10 帧框里是送出最后一句、
  没有菜单窗（(215,132) 仍是框底色）；第 45 帧框里是 "What will\nCHARMANDER do?"
  （两行墨色像素计数）、菜单窗已上屏；第一槽选完招后提示换成 SQUIRTLE；结算后
  `box_text()` 跟随 `messages.first()` 且**不含**送出文案，`page()` 后换页；
- 更新 `message_box_uses_the_rom_frame`（M433）：Resolve 现在真的往框里写字，
  探针从 (120,130) 挪到 (230,150)（避开两行字的墨迹）；
- 新增 **`#[ignore]` 的 `capture_doubles_screens`**：把双打五个菜单态渲染成
  `/tmp/doubles-screens/*.png`（双打暂无 oracle 场景，肉眼核对用；本目录 `screens/`
  就是这次跑出来的五张）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 696 全绿（app 541 + data 155，另 3 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 送出（"XX 来参战！"/"上吧！XX！"）仍是**不分页**的：入场期间只显示最后一句，
  原作是一页一 A 打完再开菜单。要做"双打分页开场"需要给双打加一个 Intro 相位
  （输入在送出期间按脚本吞掉），留作后续；
- 换人列表与目标选择仍是黑底占位文字（下一刀）；
- 行动菜单仍是本引擎的两项（FIGHT/SWITCH），只用窗口第一行的两个槽位。

## 下一刀

双打的换人列表（bench）与目标选择窗口：原作里 PKMN 列表用 B_WIN_* 的列表窗
（`handleswap`/`HandleInputChooseMove` 之外的单打面板），把它们从黑底文字换成窗口；
之后是给双打补第 10 个 oracle 场景（需要 ROM 侧双打 savestate，路由 14 twins 最近）。
