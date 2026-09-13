# visual oracle：战斗屏对照（M381，审计 P2#13「1 场战斗」）

本轮把像素级视觉 oracle 从 3 个室外/室内场景扩到**一场真实战斗**，并把
测到的像素差如实落盘。不修游戏行为、不排除任何区域、不为通过而调门禁。

## 场景

| 项 | 值 |
|---|---|
| 场景名 | `battle_oaks_lab_rival` |
| 战斗 | 大木研究所首次对手战 `TRAINER_RIVAL_OAKS_LAB_SQUIRTLE`（我方 CHARMANDER Lv5） |
| 对照帧 | **双方都停在行动菜单**（`What will CHARMANDER do?` + `FIGHT/BAG/POKéMON/RUN`，两体满血、无伤害随机数） |
| 地形 | `terrain` 8（室内，`battle_bg.c` TERRAIN_INDOOR）；Rust 侧 `st.battle.terrain==8` 已断言 |

为什么不是 Route 1 的小学生：**FRLG 的 Route 1/Route 2 没有训练家**
（`data/maps/Route1/scripts.inc` 无 `trainerbattle`，object_events 只有
`MartClerk` + `Boy`）。全游戏第一场训练家战就是研究所对手战，它由 8 行的
三个 coord 事件触发（`RivalBattleTrigger{Left,Mid,Right}`），是到达成本最低
且完全确定的一场战斗（双方物种/等级固定）。

## 复现

```bash
# 一次跑全（4 场景 + 校准；本次实测 20.7s，含一次性 setup）
python3 scripts/visual_oracle.py --output /tmp/vo-battle
# 只关心战斗（bedroom 是校准的被比对象，需在 --scenes 里）
python3 scripts/visual_oracle.py --output /tmp/vo-subset \
    --scenes bedroom,battle_oaks_lab_rival
```

四次独立跑（`/tmp/vo-battle`、`/tmp/vo-battle-final`、`/tmp/vo-subset`、
`/tmp/vo-final`）的四个场景数字**逐位相同**（0 / 0 / 0 / 12245px），即 ROM
侧驱动与 Rust 侧重放都是可复现的定值。

- ROM 侧配方（`visual_oracle.py` `ROM_SETUP_BATTLE` + `rom_battle_scene_lines`）：
  一次性 setup 把新游戏从卧室一路驱到**大木拦截 → 研究所 → 御三家场景
  → CHARMANDER → 昵称选 NO**，存 `states/battle_oaks_lab_rival.ss1`
  （停在实验室 (10,5)，自由状态）；场景脚本再从该 state 走
  `DOWN 32 → LEFT 64 → DOWN 16` 踩进 (6,8) 的触发格，然后以 88 帧
  间隔点 A **39 次**——第 39 次正好是关掉大木最后一句教程台词、菜单弹出
  的那一下（再多一次就进 FIGHT 招式表）。
- Rust 侧配方：文档化的前置注入 `warp PalletTown_ProfessorOaksLab 5 5`
  + `give_pokemon CHARMANDER 5` + `set_flag starter_chosen`（真实剧情链会
  置的同一位），随后真实输入：`face up` + A 触发战斗 → 1 次 A 走完
  intro → 停在 `battle.phase == "menu"`。**未新增任何 debug 命令**。
- 防呆：场景脚本在菜单帧后再等 30 帧拍第二张，要求 ROM 自身
  `rom_stability_diff_pixels == 0`（菜单不收输入不前进；若驱动跑偏进了
  动画，这里会立刻非 0）。

## 实测（engine HEAD fbd5e5d，工作树 crates/ 无改动；二进制 sha256 前缀 67250c1b）

| 场景 | diff | 偏移 | bbox | verdict |
|---|---|---|---|---|
| bedroom | 0.00%（0px） | [0,0] | – | pass |
| house_1f | 0.00%（0px） | [0,0] | – | pass |
| pallet_outdoor | 0.00%（0px） | [0,0] | – | pass（含花坛动画，相位帧 8） |
| **battle_oaks_lab_rival** | **31.888%（12245px）** | **[0,0]** | **[8,14,240,160]** | needs_review |

校准 3/3 通过（ROM 自比 0 / Rust 自比 0 / 注入 8×8 精确 64px，bbox 正确）；
全流程 20.7s；`rom_stability_diff_pixels = 0`。

## 差在哪（`battle_diff_regions.txt`，非重叠分区）

| 区域 | diff | 占该区域 |
|---|---|---|
| 行动菜单框 `FIGHT/BAG/POKéMON/RUN` | 5456px | **98.0%** |
| 我方 HP 框（含 HP/EXP 数字条） | 3311px | 69.0% |
| 敌方 HP 框 | 2021px | 42.1% |
| 消息框（同一句 `What will CHARMANDER do?`） | 1157px | 19.4% |
| 敌方精灵格 | 300px | 3.9% |
| **背景 + 两只战斗精灵** | **0px** | **0%** |

两条硬结论：

1. **背景与两只精灵是逐像素一致的**：室内战斗背景（含脚下椭圆平台）全屏
   0 diffs；敌方正面图 (144,20)-(208,60) 0 diffs；我方背面图
   (36,52)-(100,108) 0 diffs —— M379 的落点（sBattlerCoords/MonCoords）与
   素材不是这 31.9% 的来源。
2. **差的全部是战斗 UI chrome**，且集中在两处**几何**而不是颜色：
   - HP 框：以 `healthbox.pal` 槽 6 的边框色量测可见范围，原作敌方框
     (13,16)-(111,44) = 99×29，本项目 (12,14)-(139,45) = **128×32**
     （宽 29px、高 3px、整体上移 2px）；原作我方框 103×37，本项目
     **114×53**（高 16px，多出来的部分把 HP 数字/EXP 行也一起改了位置）。
     `assets/battle_interface/healthbox_opponent.bin` 的 RGBA **alpha 全
     非零**（128×32 无透明像素），整幅直接落屏就会画成 128 宽的框——与量
     到的 128 一致，这是"框偏宽"的直接嫌疑（美术/摆位归属另一工作流）。
   - 行动菜单框：98% 的像素不同——原作把四个选项 2×2 排在消息框右侧的
     同一行高度里，本项目画成 4 行的独立高框；这是整场战斗里最大的一块。
   - 消息框：同一句话，但字形落点/框高不同（19.4%）。

## 附加量测（不入 report 门禁）：训练家立绘入场帧

同一 state 再跑一次、只点 6 次 A（不点满 39 次、其后每 12 帧拍一张）可拿到
**立绘入场定格**（对手立绘停在敌方位、我方背身训练家 sprite 在左、消息框
空、球数圈还在渐入；本次驱动落在 f≈21236），与 Rust 侧
`battle.phase == "intro"` 帧对照（Rust 侧同配方，只把"点 1 次 A 进菜单"
换成"停在 intro 相位再 `capture_frame`"）：

```
trainer-portrait intro frame: 31.175% (11971px) offset=[0,0] bbox=[4,14,240,152]
```

见 `intro_frame/`（ROM 帧 `rom_battle_intro_frame.png`、本项目帧
`ours_battle_intro_frame.png`、合成 `cmp_battle_intro.png`）。该帧两侧的
信息面本就不同构：本项目 intro 相位已经画出两只精灵 + 两个 HP 框 + 消息
文字，而原作此刻只有立绘/我方背身 + 空消息框；消息文本也不一样（ROM 侧的
玩家/对手名是被 A 连打命名屏打出来的 `AAAAAA`，Rust 侧是 `RED` /
`RIVAL_EARLY TERRY`）。主场景（行动菜单帧）不含任何姓名，不受此影响。

## 边界

- 只对照了**菜单定格**：招式选择、HP 减少、战斗结算等过程帧未对照（伤害
  随机数两侧不同构，属另一类问题）。
- 审计 P2#13 的「**1 个菜单**」仍未做：本轮的"菜单"是战斗内的行动菜单这
  一帧，不是 START 菜单 / 背包 / 宝可梦列表那类独立菜单屏。
- 菜单帧的"同一时刻"是**同一逻辑状态**而非同一帧号：ROM 的入场动画是
  时间线驱动，本项目 intro 是一个静态相位，两边帧号不可比。
- 数字绑定构建：见上表头。若 `battle.rs` 继续改动，重跑同一命令即可重测。
