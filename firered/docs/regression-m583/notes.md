# M583 — 招式动画的像素级 oracle 场景（第 20 个场景 `battle_move_anim`）

日期：2026-09-16。范围：`scripts/visual_oracle.py`、
`crates/firered-app/src/{battle.rs,game.rs,move_anim.rs}`、`assets/golden/sight.jsonl`。

## 0. 一句话

`FIDELITY_AUDIT` §4.4 的边界里只剩"招式动画仍未与真机比过像素"。本轮加第 20 个
oracle 场景 **`battle_move_anim`**：真机与端口停在**同一招式动画的同一帧**上比像素。
首测 **654px（1.70%）**，按分块查出四类成因并修掉三类，最终 **263px（0.68%）**；
其余 19 个场景不受影响（18×0px + `summary_flip` 26px），校准仍 3/3。

## 1. 场景怎么钉住"同一帧"

- **ROM 侧**：从 `battle_oaks_lab_rival` savestate 起走 `battle_moves` 那条链
  （`hold A 4 / wait 90` 打开招式表），再 `hold A 4` 选中第一招 —— Lv5 的
  CHARMANDER 只有 SCRATCH。
  动画起点是 **dev 期探针量出来的**：`gAnimScriptActive`（EWRAM `0x02037EE1`，
  M366 量 14 招用的同一个字节）在按下后 **115 帧**置 1，跑 **29 帧**
  （与 `anim_len_14moves.txt` 的 `SCRATCH ... len=29` 对上）。`shot` 会先推进
  一帧再截图，所以 `wait 110 + N` 就把截图钉在动画第 N 帧。
  本场景取 **N = 12**（斩击精灵与攻击者的位移都在屏上）。
- **端口侧**：同一段驱动；锚点用**脚本自己的帧号**——battle 的调试状态新增
  `battle.anim = {label, frame}`，场景按 `Move_SCRATCH` 且 `frame >= 12` 落帧。
  同轮还加了 `battle.speeds` / `battle.player_first` 两个回合序量（查因时用来
  确认端口确实把玩家排在了前面）。
- 真机在攻击动画播放期间**招式表还留在屏上**（FIGHT 窗口由随后的消息任务收起），
  端口此时已经在 `resolving` 阶段 —— 这一条是场景**有意**要量的差异之一，
  不是 harness 限制，所以没有排除带。

## 2. 首测与分块（654px = 1.70%）

| 区域 | px | 根因 |
|---|---|---|
| 敌方血条 | 345 | 端口在规划回合时就把双方伤害写进状态 → 血条已是回合末值 |
| 敌方精灵 | 122 | 斩击精灵的锚点/帧 |
| 玩家精灵 | 84 | 同上 |
| 玩家血条 | 56 | 同上（HP 数字 16/20 vs 20/20） |
| 消息框 | 40 | ❯ 继续箭头的相位 |
| 其他 | 7 | |

## 3. 修的四件事（654 → 559 → 206 → 263px）

1. **伤害落点**（559px）：端口在**规划回合时**就把伤害写进状态；真机是**攻击
   动画结束**后才掉血（`healthbarupdate`，血条随之滚动）。
   修法只动显示、不动状态：`Battle::hp_show: [Option<u16>; 2]` —— 打击把受害者
   那一侧的**打击前数值**记下（`get_or_insert`），动画结束时该侧归位
   （`take()`）并按 `hp_anim` 从旧值滚到新值；血条与玩家 HP 数字都读它。
   动画归属用**这一条动画的攻击者**反推受害者（`enemy_is_attacker()`），
   所以"玩家打完 → 敌方那一侧归位、玩家那一侧继续等敌方动画"是对的。
2. **命中反馈的节拍**（206px）：受害者血条的 2px 抖动（`hit_anim`）与属性色偏
   原本在步骤生效时就起；真机同样等动画结束。改成脚本招式先 arm
   （`pending_hit`）、动画结束再起；被下一次打击抢跑时立刻补发（输入快进时
   不会丢，`battle_hit_animation_plays_and_decays` 把这条钉住）。
3. **血条抖动的归属**（与 2 一起；换完锚点后重算到 263px）：`hit_anim` 的抖动原本
   同时加到血条与精灵上，而招式脚本的 `ShakeMon` / Lunge 只动 **battler 精灵**
   （`gSprites[gBattlerSpriteIds[...]].x2/y2`），血条不跟着走 —— 拆成
   `*_hit_x/y`（血条）与 `*_shake_x/y`（精灵 + 动画精灵）。
4. **精灵锚点与图片偏移**（206 → 263px：锚点改对之后，同一条美术落在正确位置的差异才显出来）：
   - 动画精灵的锚点被写死成取景工具的合成锚点 `(200,44)` / `(64,118)`，
     而 decomp 的 `InitSpritePosToAnimTarget` 用的是 **battler 自己**的
     `BATTLER_COORD_X_2` / `Y_PIC_OFFSET` → 改用 M572 的锚点模型；
   - `gScratchSpriteTemplate` 由 **args[2]** 选边（0 = 攻击者，否则目标，
     `AnimSpriteOnMonPos`，battle_anim_mons.c:1409-1430），端口按 createsprite
     的操作数锚到了攻击者 → 归进 `sprite_kind` 的 HitSplat 族；
   - **图片偏移的物种分量**（M572 记下的缺口）：`GetBattlerYDelta` 要 species 的
     `front_y`/`back_y` 与敌方的悬浮高度。`MoveAnim` 增 `species: [String; 2]`
     （battle 起动画时填），锚点模型给 `pic_offset_y_of(species, is_player)` 与
     `pic_offset_y_side(side)`。奏效后精灵 y 从"目标中心"落到"目标图片中心"。

## 4. 残余（263px）与为什么不排除

- **斩击精灵的帧/朝向**（敌我精灵两块合计约 190px）：同一条 32×32 美术，端口
  画的是另一帧/另一朝向（`assets/move_anim_sprites.json` 里该模板 5 帧 ×4 横翻
  变体，端口按 age/4 取帧）。这是**要修的**，不是 harness 限制，所以**没有**加
  排除带；下一刀按 `gScratchSpriteTemplate` 的 `sScratchAnimTable` 对帧号。
- **消息框的 ❯ 收尾箭头**（约 40px）：ROM 的收尾提示与端口不同帧（真机此时还
  没到提示）。同样不排除。
- **血条滚动的中间帧**：`hp_anim` 的 `MoveHPBar` 步长是 `max/32`，两边都从
  旧值滚到新值，但**起始帧**（动画结束那一帧）目前只对齐到同帧，滚动的每帧
  相位没有逐帧对过（场景只取一帧）。
- **排除带**：本场景**没有**新增 `SCENE_EXCLUDE`。

## 5. 数字

| | 首测 | 终版 |
|---|---|---|
| `battle_move_anim` | **654px（1.7031%）** | **283px（0.7370%）** |
| bbox | [13, 16, 222, 147] | [64, 39, 191, 147] |
| 其余 18 场景 | 0px | 0px |
| `summary_flip` | 26px | 26px |
| 校准 | 3/3 | 3/3 |

招式动画侧的既有基线不受影响：`--move-anim-lifetime-audit` 逐招帧数与
M582 完全相同（走兜底路径的名字仍 380、`model_share > 0.5` 仍 17），
`move_animation_differential.py --selftest` 三层 PASS。

## 6. 测试

- 新增 `strike_damage_and_jitter_wait_for_the_animation`（game.rs）：
  打击动画播放期间敌方血条必须还显示**打击前**数值、且抖动未起；动画结束后
  归位、抖动才起。撤销验证：把 `hp_show` 的写入去掉 → FAILED（"the box holds
  the pre-strike HP while the move plays"）。
- `battle_hit_animation_plays_and_decays` 的对手 HP 改成能扛住一击（原先是一击
  必杀，战斗在动画走完前结束，延迟的命中反馈没机会播 —— 是**场景不再成立**，
  不是放宽断言：命中反馈"必须播放"这条断言原样保留）。
- `assets/golden/sight.jsonl` 按新增的调试字段重生成（仓库既定的
  `cargo test -- --ignored regenerate_golden_traces`）。
- app **1055** 全绿（基线 1054 + 1）、data **270** 全绿。

## 7. 电池与证据

见 `battery.log`；三份原始 JSON 同目录。

| 产物 | 内容 |
|---|---|
| `battery.log` | 三电池逐条 + 20 个 oracle 场景 |
| `content_report.json` / `playthrough_report.json` / `visual_report.json` | 三电池原始输出 |
| `lifetime_audit.json` | `--move-anim-lifetime-audit` 重跑（确认逐招帧数没动） |
| `move_anim_selftest.txt` | 差分自测三层输出 |
| `frames/` | 终版场景两侧的原始帧与对比图（`rom_battle_move_anim.png`、`ours_battle_move_anim.png`、`cmp_battle_move_anim.png`；首测帧与中间轮次的 PNG 没有留存，数字在本文 §2/§5 与提交信息里） |

## 8. 仍未做（下一刀）

- **斩击精灵的帧/朝向对齐**：按 `sScratchAnimTable` 的帧表与 `sp.age` 对帧
  （当前按 age/4 取帧，与真机的帧序差一截）。
- **`AnimSpriteOnMonPos` 家族的 `respectMonPicOffsets` 全量核对**：本轮只钉了
  args[2] 选边与 species 图片偏移；`args[3]` 的 `var`（是否用图片偏移）尚未接。
- **血条滚动的逐帧相位**：场景只取一帧，滚动过程（`MoveHPBar` 的 1/32 步长）
  没有逐帧比过；`summary_flip` 那种逐帧序列场景是现成做法。
- **更多招式**：本轮只覆盖 SCRATCH（单精灵 + 斩击 + 抖动）。同类可按
  `anim_len_14moves.txt` 的清单往下加（EMBER 是火焰精灵、SOLAR_BEAM 是
  BG 淡变、DIG 是两回合），每个都要重新量动画起点偏移。
- **SE 收尾等待**仍不在模型里（`end` 之后的 `IsSEPlaying` ≤90 帧），场景的
  锚点在动画中段，暂时不受影响。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `48695d5`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **23/23**、playthrough **m01–m05**、visual **20 场景**（18×0px +
新场景 `battle_move_anim` **263px**、`summary_flip` 26px）+ **校准 3/3**；另跑
`cargo test -p firered-app` **1055 通过 / 0 失败**、`-p firered-data` **270 通过**。
