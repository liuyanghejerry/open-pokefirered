# M685 — 「X used MOVE!」消息与动画的先后：端口是对的

上一轮我从一个探针的读数怀疑：端口出招后**动画立刻开始、消息不见踪影**，而真机
是先打字幕再放动画。这一轮查清楚了，结论是**端口没有错**，但顺手给调试状态补了
一个字段。

## 一、真机的顺序（battle_scripts 的语义）

`BattleScript_EffectHit` 之类的脚本是：

```
attackcanceler
attackstring        <- 打出「X used MOVE!」（Cmd_attackstring 只是 *启动* 打字机，
                       不等待，脚本继续往下走）
ppreduce
attackanimation     <- 动画
...
```

所以真机里**字幕和动画是重叠的**（字幕还在打字，动画已经开始），字幕一直留到
玩家按 A。端口 `Step::Attack` 的执行器在同一个 Step 里既 `start_move_anim()` 又
把 `self.message` 设成 `["X used", "MOVE!"]` —— 与真机一致。

## 二、顺手补的字段

战斗的调试状态过去只报 `anim{label, frame}`，看不到消息。这一轮加了
`st.battle.message`（`game.rs` 的 battle json），于是这类问题以后可以直接量：

```
f00 label=Move_SCRATCH frame=12 msg=['CHARMANDER used', 'SCRATCH! ']
...
f07 label=None         frame=None msg=['CHARMANDER used', 'SCRATCH! ']   # 动画结束、字幕等 A
```

golden trace（`assets/golden/*.jsonl`）按文档里的两条命令重新生成：smoke 79 条
**逐字节不变**，sight 138 条里只有 4 条多了这个字段（那 4 条正好是有战斗消息的
记录），其余全部不变。

## 三、顺带确认的

- 端口**会等**玩家在招式表里按 A：只按一次 A（打开招式表）然后空转 30 次，
  phase 一直停在 `moves`，不会自己出招。
- 上轮那个「动画已经跑到 frame 16」的读数是我自己的驱动帧数记错（两次 tap 之间
  的 `step(81)` 把动画时间也推进了），不是端口的问题。

电池：`firered-app --lib` 1145 通过。
