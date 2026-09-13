# M424 — 招式动画的混合层与精灵隐现（审计 P2 #11 的前半）

审计里「`fx_log` 在 `move_anim.rs` 之外没有任何读取方」意味着招式动画的
**整层混合**（`setalpha`，约 44% 招式）与**战斗精灵隐现**（`invisible`/`visible`）
从来没有画出来过。本轮把这两项接进渲染器（`monbg`/`fadetobg` 需要 50 张动画背景
素材，留下一轮）。

## 原作的语义（src/battle_anim.c）

- `Cmd_setalpha`：不是"给某个精灵设透明度"，而是**直接写混合寄存器**——
  `BLDCNT = BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_ALL`、`BLDALPHA = (EVA, EVB)`
  （两个立即数，命令里低字节在前）。`Cmd_blendoff` 把两者清零。
  ⇒ 效果 = 动画层整体以 `EVA/16` 与底下的画面混合。
- `Cmd_invisible` / `Cmd_visible`：按参数（`ANIM_ATTACKER=0`/`ANIM_TARGET=1`）
  找到对应的 **battler 精灵**，置 `invisible` 位。

## 实现

- `move_anim.rs`：
  - 新增**活状态**（不是只写日志）：`blend_eva: Option<u8>`、`hidden: [bool; 2]`
    （索引 `[敌, 我]`，由 `target_is_player` 把脚本侧映射到实际 battler）；
  - `setalpha`/`blendoff`/`invisible`/`visible` 四条命令在推进时同时更新这两个状态，
    并提供 `alpha_blend()` / `mon_hidden()` 给渲染器读。
- `battle.rs`：
  - 新的 `draw_anim_sprite_blended()`：在 `setalpha` 生效时，把动画精灵的每个不透明
    像素与目标像素按 `EVA/16` 混合（原来直接覆写），`draw_anim_sprite` 变成它的
    `blend = None` 包装；
  - 绘制战斗精灵时读 `mon_hidden()`：被 `invisible` 的一侧本帧不画（`visible` 恢复）。

## 验证

- 新增两个单测：`setalpha_and_invisible_track_live_state`（EVA 12 / `blendoff` 清空 /
  `visible` 复位）、`invisible_maps_the_script_side_to_the_battler`（同一脚本在
  "敌攻我"/"我攻敌"两种映射下命中不同的 battler）。
- 全套电池：685 测试全绿（app 532 + data 153）；visual oracle 九场景
  0/0/0/0/0/4/0/0/0（校准 3/3，无回归）；内容回归 11/11；playthrough m01–m05。

证据：`report.json` + 内容/playthrough 报告。
下一轮候选：`monbg`/`clearmonbg`/`fadetobg`/`restorebg`（要从 decomp 抽 50 张
`graphics/battle_anims/backgrounds/*`，并在动画播放期间换背景）。
