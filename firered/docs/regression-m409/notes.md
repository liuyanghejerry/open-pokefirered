# M409 — FIGHT 招式列表：窗口与字体按 ROM 帧对齐（6.9974% → 0.9193%）

从 M405 留下的 battle_moves 场景（2687px）逐处量、逐处改，全部证据取自 ROM 帧
（`rom_battle_moves.png` + `ours_battle_moves.png` 同状态并排见 `compare.png`）。

## 三轮改动与测得的收益

| # | 问题 | 依据 | 差值 |
|---|---|---|---|
| 1 | 两块窗口画到了 y159 | ROM 下缘色带：S(154)/L(155-156)/X(157)/K(158)，y159 是消息框自己的暗行 | 2687 → 1786 |
| 2 | 招式名用了正体 | `sBattleWindowTemplates[B_WIN_MOVE_NAME_1..4].fontId = FONT_SMALL`；ROM 的 "SCRATCH" 只占 x16..49（4.9px/字符）而正体是 6.1px | 1786 → 1458 |
| 3 | 列表 ▶ 用了场地菜单那枚 | ROM 帧 x9..14/y124..133 的 runs = 2,3,4,5,5,5,4,3,2、色 (41,49,49)/(214,206,214) | 1458 → 1304 |
| 4 | 第二列起点差 1px | ROM 两列名称起点 x16 / x88（列距 72） | 1304 → 1304 中并入 |
| 5 | PP 窗文字用了招式名的调色板 | `B_WIN_PP`/`B_WIN_PP_REMAINING`：fgColor 12 / shadowColor 11 = ROM 帧的 (33,33,33)/(222,222,222)；位置 PP(168,122)、数字(202,122) | 1304 → 795 |
| 6 | "TYPE/{type}" 的字体拆分 | `B_WIN_MOVE_TYPE` 是 FONT_SMALL，但实测 "TYPE/"（x168..190，T4 Y4 P5 E5 /5）与属性名（"NORMAL" 6px/字符）不是同一套宽度 | 795 → 515 |
| 7 | 招式窗左缘少一列暗色 | ROM 在 x0..5 读作 K,K,A,L,L,S（场地菜单 K,A,L,L,S）；实现为整窗右移 1px + 补一列 K | 515 → 353 |

## 剩余 353px（0.9193%）

全部落在**玩家宝可梦精灵**的范围（bbox 20,69..96,146）。这不是平移：ROM 自己的
行动菜单帧与招式列表帧在该区域差 4041px（dy=-2..+2 都不是最小残差），即原作的战斗
精灵有**待机动画**（相位随机/周期性），我们两个 oracle 场景画的是同一个静止帧——
恰好行动菜单帧的相位对上了。**下一刀**：按 battle sprite 的动画表接上待机动画。

## 复现

```bash
cd firered
# 局部快速回路（不走完整 oracle）：驱动到招式列表并抓帧，再与 ROM 帧比对
python3 docs/regression-m409/drive_moves.py /tmp/mv-work /tmp/mv-shots
python3 - <<'PY'
import sys; sys.path.insert(0, 'scripts')
from visual_oracle import load, diff_stats
print(diff_stats(load('/tmp/m409-vo/shots/rom_battle_moves.png'),
                 load('/tmp/mv-shots/ours_moves.png')))
PY
```
