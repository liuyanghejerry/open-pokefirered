# M407 — 战斗开场的队伍球条：ROM 逐帧反解

ROM 侧用 `tools/mgba/headless.c` + `visual.lua` 抓帧（脚本里 `shot` 命令本身消耗 1 帧，
所以相邻两张 shot 相隔 3 帧；下面的帧号取自 `run.log` 的 `f=`）。

## 复现

```
# 1) 用 visual_oracle 的 setup 生成研究所需 savestate（或复用已有 work dir 的 states/）
python3 scripts/visual_oracle.py --output /tmp/vo --setup-only
# 2) 抓战斗开场：走到触发器后每 2 帧一张（shot 自占 1 帧）
cd tools/mgba && printf '/tmp/bs3/script.txt\n/tmp/bs3/run.log\n' > visual_script.txt \
  && /tmp/mgba-headless /tmp/vo/rom.gba visual.lua
# 脚本正文见上面注明的路径；分析脚本按 healthbar.pal / healthbox.pal 的量化色找像素。
```

## 量到的几何（单打，训练家战）

| 元素 | 锚点/公式 | 屏幕落点 |
|---|---|---|
| 托盘（玩家） | sprite (232, 96)，subsprites `-96..+32` | 美术占 x136..263（可见 136..239），y96..103 |
| 托盘（对手） | sprite (8, 40)，h-flip 后片子镜像 | 美术占 x-24..103（可见 0..103），y40..47 |
| 球（玩家 slot i） | 8x8 精灵 (160+10i, 92)，中心到角 (-4,-4) | 美术块 (156+10i, 88) |
| 球（对手 slot i） | 8x8 精灵 (80-10i, 36) | 美术块 (76-10i, 32) |
| 球的艺术 | tile 66 普通 / 67 空位 / 68 异常 / 69 濒死 | 空位球是唯一只含 healthbar.pal 5 号色的 |

## 量到的时序（帧号 = 该次运行的绝对帧）

| 事件 | 帧 | 推算 |
|---|---|---|
| 托盘/球创建 | 21244 | 托盘左缘 226 ⇒ x2=90（100 起步、5px/帧） |
| 托盘到位 | 21264 | 左缘 136 |
| 玩家 slot0 球半途 x2=36 | 21261 | 延迟 10 + 第 7 步（累计 84） |
| 玩家 slot0 球到位 | 21263/21264 | 第 9 步越 0 夹住 |
| 玩家 slot5 球半途 x2=12 | 21297 | 延迟 45 + 第 8 步（累计 108） |
| 对手球消失（淡出结束） | ≈1034+ | 权重 16→0 每 2 帧 1 步 ≈32 帧 |
| 玩家球消失 | ≈1146 | 同上，晚约 110 帧（各自的送出时机） |

淡出期间球像素的实测走向（对手 slot0 的球色 74,66,90 → 背景 247,247,247）：
95,88,109 → 106,99,119 → 128,122,139 → 138,133,148 → 160,156,168 → 171,167,178 →
192,190,197 → 203,201,207 → 225,224,227 → 236,235,237 —— 即逐像素朝**底下的画面**
混合（`BLDALPHA` 权重衰减），不是简单的消隐。

## 我方实现对照

- 单测 `party_tray_timeline_matches_the_rom_frames` 把上表的帧值钉死；
  `party_tray_draws_at_the_rom_coordinates` 逐像素校验两侧 12 颗球与托盘（含对手镜像）。
- `ours_intro_tray.png` 是我们 `PartyTray` 到位后的整屏帧（`compare_intro.png` 与
  ROM 同状态帧并排，`compare_trays.png` 是两个托盘区域的 4 倍放大对照）。
  **已知差异**：ROM 的开场帧里没有血条框（框随送出动画才出现），我们引擎一直画着，
  所以球条画在框上面；ROM 的 OAM 排序其实把框放在球前面（两者在 ROM 里从不重叠）。
