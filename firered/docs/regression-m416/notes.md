# M416 — 把开场固化进 visual oracle（`battle_intro` 场景）

M407–M415 的开场成果此前只由一次性脚本验证（每一轮都要重新抓 ROM 帧）。这一轮把它
变成标准电池里的第 8 个 oracle 场景：**任何一处几何回归（球条/立绘/背影图/血条框/
开场框位）都会让差值从 ~600px 跳到数千 px**。

## 场景定义

- **ROM 侧**（`rom_battle_intro_scene_lines`）：与行动菜单场景同一条走位，但只按 9 次
  A（9×88 = 792 帧），再 `wait 42` 落到"球条出现"（走位结束后 834 帧，帧号由驱动
  自己日志给出，docs/regression-m415），再 `wait 120` ⇒ **球条 age 120** 那一帧：
  两侧立绘已到位、球条展开、开场问候打完字。
- **我方侧**：同样的 setup（warp + give_pokemon + starter_chosen + 对话触发），
  `g.wait("battle")` 后 `g.step(240)` —— 我们的时钟 = ROM 的球条时钟 + 120
  （M415 的两段式开场），所以 240 就是同一个画面。

## 复测

| 项 | 结果 |
|---|---|
| `battle_intro` | **628px（1.6354%）**，bbox 全在消息框文字上 |
| 其余七场景 | 不变（6×0px、battle_moves 353px） |
| 校准 | 3/3 |

628px 的构成与 M414/M415 一致：**对手名字**（ROM 的驱动把 AAAAAAA 打进对手命名界面，
我们显示训练家数据里的 "RIVAL EARLY TERRY"）＋它带来的 1 字符打字相位差；几何部分是
逐像素一致的（`compare_intro.png` 并排，`sweep_intro.py` 是当时的相位扫描脚本）。
