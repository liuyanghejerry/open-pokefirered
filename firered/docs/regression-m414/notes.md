# M414 — 开场文案与打字机

M413 的整帧比对里最大的一块是消息文本（837px）。原作的开场是
`sText_Trainer1WantsToBattle`（battle_message.c:388）：

```c
_("{B_TRAINER1_CLASS} {B_TRAINER1_NAME}\nwould like to battle!\p")
```

而且**逐字打印**（文本打印机）。我们此前写成 `"{} wants to battle!"` + `"Go!"` ✗。

## 量到的打字速度

用每 2 帧一张的 ROM 抓帧（/tmp/bs5）统计消息框内墨迹像素：

| 帧 | 墨迹 px |
|---|---|
| 21249 | 20 |
| 21297 | 222 |
| 21337 | 313 |
| 21385 | 440（完整） |

整段 34 字符 ≈ 136 帧 ⇒ **4 帧/字符**（也就是 OPTION 的 MID 档）。开场后约
f=21245 开始打印（= 开战即开始）。

## 实现

- **文案**：`new_trainer` 的 message 改成 `[trainer_name, "would like to battle!"]`
  （我们的 `trainer_name` 本身就带 "CLASS NAME"，与 `{B_TRAINER1_CLASS}
  {B_TRAINER1_NAME}` 同形）。
- **打字机**：`Battle.typing/typed_frames`；`TYPED_FRAMES_PER_CHAR = 4`；绘制时按
  已打印字符数截断两行（跨行连续）；**开场里第一次按 A 先快进到底、第二次才翻页**
  （原作的文本打印机语义）。
- oracle 的 Rust 侧驱动相应多按一次 A（快进 + 翻页），并把后续等待保持 48 帧
  —— 相位的锚点是"菜单打开"那一帧，所以 bob 的 t=60 不变 ✓。

## 复测

| 场景 | 结果 |
|---|---|
| 开场整帧（同龄 120 帧，两侧都打完字） | 2103 → **465px**（余量全部是对手**名字** 399px + 它带来的打字进度差 66px） |
| oracle 七场景 | 不变（6×0px、battle_moves 353px） |
| 内容回归 / playthrough | 11/11 · m01–m05 |
| cargo test | 530+152（golden traces 已按新行为重生成） |

**名字差异是 harness 的事**：ROM 的驱动把 "AAAAAAA" 打进了**对手命名**界面（所以
ROM 显示 "RIVAL AAAAAAA"），我们的引擎没有这个命名场景、名字来自训练家数据
（"RIVAL EARLY TERRY"）。要消掉这块得给调试协议加一个改对手名字的命令。

`typing_compare.png` 是同龄两帧的消息框并排（上 ROM / 下 我们）。
