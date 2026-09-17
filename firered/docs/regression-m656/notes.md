# M656 — `lock` / `lockall` 精确化（只有要锁的脚本才按住玩家）

端口此前对"脚本按住玩家"是**粗粒度**的：只要 `script_run` 有值就不接受方向键
（`game.rs` 的 `hopping` 门）。原作不是这样——`lock` / `lockall` 才调
`LockPlayerFieldControls`（src/overworld.c:648-660），而**后台脚本**（地图的
`ON_FRAME` 检查、记录牌之类）是在玩家照常走动的情况下跑的。M652 当时记下了这条
（试过一版精确实现，因为把输入替换做在了全局，连对话框的按键一起吞掉，回退了）。

## 一、做法

- 新字段 `script_lock`：`"lock" | "lockall"` 置位、`"release" | "releaseall"` 清位
  （src/scrcmd.c:1207-1237）。字段的文档注释写清了它取代 `script_run.is_some()` 的
  原因与那条后台脚本的差别。
- 场地那一处门改成读 `script_lock`：
  `let hopping = airborne || self.ledge_hop.is_some() || self.script_lock;`
  ——**只**影响"按住方向走/转身"，对话框、菜单的按键路径一行没动（这正是上一版
  失败的地方）。
- 兜底：脚本跑完（`ScriptFlow::Done`）时把锁清掉。原作不会清（它的脚本都成对写
  `lock`/`release`），但端口的运行器可能在一条没实现的命令上**中断**，半跑的脚本
  不能把玩家永久冻住。注释里写明了这是端口的兜底、不是原作行为。
- 调试状态新增 `locked`（驱动与 golden 都能看到）。

## 二、验证

- 新单测 `only_a_locking_script_freezes_the_player`：置 `script_lock` 时方向键无效、
  放开后能走；而**跑着但没锁**的脚本（一个 `delay 30` 的假脚本）期间玩家照常走。
- golden traces 需要重生成（状态多了一个 `locked` 字段）。重生成前后**逐字段比对**过：
  两个基线（smoke 79 行、sight 138 行）的差异只有新字段 `st.locked`（以及 M655 早先
  加的 `st.menu.entry` / `fade_y`）与 `fb` 渲染哈希；**没有任何行为字段变化**。
  重生成命令写在测试的文档注释里（`firered-app --script … --map … --trace …`）。
- `cargo test -p firered-app` **1129 通过**；oracle **34 场景**（三个既有 needs_review
  不变）；playthrough **11/11**（553 战、10 全灭）。

## 三、留给下一轮的

1. `lock` 的**另一半**没做：原作的 `lock` 还会冻住脚本自己那个对象、`lockall` 冻住
   场上的所有人（端口只做了玩家的那一半；NPC 的游走在脚本期间照旧）。
2. 端口自己的**手写脚本串**（测试夹具、部分 `ScriptRun` 字面量）里没有 `lock`——
   精确化之后它们的语义与原作一致了（不锁＝不冻），但如果哪个是"当年靠粗粒度门
   蒙对"的，现在会露出来；这一轮的全量电池没有露出的。
