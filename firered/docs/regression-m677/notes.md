# M677 — 招式动画：会移动的 sprite（咆哮的音波线）

两个 `needs_review` 场景里，GROWL 的 371 px 有一大半是**招式动画解释器不画
「离开锚点」的 sprite**：端口把每只 sprite 画在锚点 + 指令给的偏移上，而
`AnimRoarNoiseLine_Step` 之类的 callback 是自己在跑。

## 一、音波线（`AnimRoarNoiseLine`，src/battle_anim_effects_3.c:1005-1054）

```c
// _Init：位置直接在攻击者身上，不是「锚点+偏移」
sprite->x = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_X) + args[0];
sprite->y = GetBattlerSpriteCoord(gBattleAnimAttacker, BATTLER_COORD_Y) + args[1];
if (args[2] == 0)      { data[0] =  0x280; data[1] = -0x280; }
else if (args[2] == 1) { vFlip = TRUE; data[0] = 0x280; data[1] = 0x280; }
else                   { StartSpriteAnim(sprite, 1); data[0] = 0x280; }   // 第二套图
if (攻击者不是玩家方)  { data[0] = -data[0]; hFlip = TRUE; }

// _Step：每帧 2.5px 地飘，第 14 帧销毁
data[6] += data[0]; data[7] += data[1];
x2 = data[6] >> 8;  y2 = data[7] >> 8;
if (++data[5] == 14) DestroyAnimSprite(sprite);
```

端口新增 `SpriteMachine::NoiseLine`（Q8.8 累加器 + 14 帧寿命 + 右移向下取整，
所以往左上是 +2/-3 而不是 +2/-2），并给渲染层补上三件事：

1. `MoveAnim::offset(sp)` 返回 callback 留下的 `x2/y2`，渲染时加到锚点上
   （音乐符号、飞沙等自己记坐标的 sprite 也一并接上）；
2. `AnimSprite.variant`：`StartSpriteAnim(sprite, 1)` 选的第二套动画帧；
3. `AnimSprite.flip`：sprite 自己的 `hFlip`/`vFlip`，与帧自带的翻转异或。

`GROWL` 一次 `call RoarEffect` 放三条线（y 分别 -8/0/+8），`delay 15` 后再放
三条；单测 `growls_noise_lines_come_in_two_waves` 核对了两波的帧号与寿命，
`the_roar_noise_line_drifts_and_dies` 核对了漂移的整数值。

## 二、还剩什么

GROWL 场景 371 → **329 px**（0.97% → 0.86%），仍是 `needs_review`。剩下的
差异是**两边的动画时钟差 3 帧**：真机侧 `RoarEffect` 那两波之间实测约 20 帧，
端口是 17 帧（`delay 15` 的 16 帧 + `call/return` 1 帧），于是场景截的那一帧
真机第二波还没出来、端口已经出来了。

**这不是解释器的 frame 记账错误**（`loadspritegfx` 吃 3 帧、`delay N` 吃
N+2 帧都与源码一致，本轮逐条量过），而是那个场景的锚点：真机侧是
`PRESS_OFFSET(102) + 20`，端口侧等的是自己的 `anim["frame"] >= 20`，两边
1:1 对不上。逐帧扫端口的 20 帧，**第 35 帧与真机的场景帧只差 9 px**，说明
机制本身能对上，需要对的是场景的锚点。

下一步（M678）应当先把真机那两个 102/107 的常数重新量准，再决定端口侧等
哪个 frame；在锚点对齐之前，这个场景的 px 数不能当机制正确性的判据。

## 三、电池

`firered-app --lib` 1145 通过（新增两个单测）；SCRATCH 场景未动（223 px，
是另一回事：它的 slash 贴图在那一帧与真机形状不同，尚未查）。

## 四、把真机的时间轴量到 1 帧（为 M678 留数据）

用同一套驱动（`hold A 4` 选 GROWL）后 `wait 90`，再连拍 70 张（`shot` 自己
走 1 帧，所以是逐帧）：

| 事件 | 真机帧（相对出招按键结束） |
|---|---|
| 第一波音波线出现 | +112 |
| 第一波消失 | +125 |
| 第二波出现 | +129 |
| 第二波消失 | +142 |

两波间隔 17 帧，与端口的 17 帧**完全一致**（`delay 15` + `call/return`）。
端口侧同一条时间轴（`MoveAnim` 的 frame）：第一波 4..17、第二波 21..34。

于是差异只剩一个常数：**真机的第一波比脚本帧号晚约 6 帧出现**（若脚本 0 取
场景注释里的 +102）—— 也就是说真机在动画开始后还有一段约 6 帧的前置（精灵
上色/入场那类），端口没有。场景的 `MOVE_ANIM2_PRESS_OFFSET` 我试过 107
（注释里另一个数），结果更差（558 px vs 329 px），所以按 102 保留。

下次要继续这块，得让探针**读真机的动画帧计数**（现在这套只截图，读不到），
或者找到那段前置延迟的来源；在那之前 GROWL 场景的 px 数只能当"两边脚本帧相
同时精灵状态差几帧"的度量，不能当机制判据。

## 五、M680：锚点为什么调不动（工具侧的两条约束）

这一轮试了 102 / 103 / 104 / 107 四个偏移，逐次记录：

| `MOVE_ANIM2_PRESS_OFFSET` | GROWL 场景 diff |
|---|---|
| 102（原值，最佳） | 329 px |
| 103 | 329 px |
| 104 | 593 px |
| 107 | 558 px |

两件事让这个旋钮失效：

1. **端口侧的等待条件里带了 label**：`anim["label"] == "Move_GROWL" and
   anim["frame"] >= 20`。脚本在 `call RoarEffect` 期间 label 是 `RoarEffect`，
   所以条件最早也要等它 `return` 之后才成立 —— 端口**永远停在它自己的第 21
   帧**，把阈值从 20 改成 19/18 都没用（实测三次抓到的是同一帧，逐字节相同）。
2. 端口的逐帧轮询本身是 1 帧粒度（实测 14,15,16,…），所以问题只在 label 这一条。

要真正对齐，需要 (a) 端口侧改用「frame 精确相等」或者在 RoarEffect 内部就取
帧，并且 (b) 真机侧锚点用探针读 `sBattleAnimScriptPtr`（现在这套只截图，锚点
只能按注释里的常数猜，而注释里 102/107 两个数本身就矛盾）。
