# M796 — 饲育屋用例的第二次尝试：没做成，留下失败点与下一步

目标：给 Route 5 的饲育屋（前期就能用到的功能，M768/M769 做的）补一条真实按键的
内容回归用例——寄存 → 走步 → 取回付费。

## 现状（本轮查到的、下次直接用的）

| 事实 | 出处 |
|---|---|
| 屋里只有一位老先生在 (4,4)；门在 (3..5, 7)；房间 12x9 | `Route5_PokemonDayCare/events.json` |
| 调试状态里有 `daycare: {sp, steps}`（寄存中的物种 + 步数） | `game.rs` 的 `debug_server_state` |
| 走步有 `daycare_step {count}` 调试命令（专门为这条链加的） | `debug_srv.rs` |
| 内容回归的每局**默认没有队伍**，要 `give_pokemon` 摆好 | 本轮实测（`party[0]` 直接 IndexError） |

## 两次尝试的失败点

1. 第一次：以为可以直接读 `party[0]` ⇒ IndexError（每局空队伍，得先 give_pokemon）。
2. 加好队伍后：**寄存没落地**——「站在他下面、A 连点」这套朴素驱动 60 轮也没进到
   「已寄存」状态。老先生的脚本是「问候 → 问句 → 队伍页 → 选一只」的菜单流（M768
   的实现在 `daycare` 相关脚本 + `ChooseSendDaycareMon`/`ShowDaycareLevelMenu` 两个
   special 上），驱动它需要**按菜单语义走**（问句按键、队伍页选行、确认），而不是
   盲按 A；这一步和 M795 的 `take_itemball` 一样，属于「harness 得先学会这个菜单」。

## 处置

用例撤掉（内容回归保持 **31/31**，不留红）。下一步建议：照 M768/M769 自己的用例把
「寄存菜单的按键序列」抽成 harness helper（`s.deposit_at_daycare()` 之类），再写这条
用例；`daycare_step` + 状态里的 `daycare` 已经够做断言，缺的只是菜单驱动。

## 电池

内容回归 **31/31**；其余未动（app 1224 / data 306 / 通流程 13/13 / 审计不变）。
