# M437 — 双打界面·第十刀：目标选择

双打按 FIGHT→选招之后的目标选择此前是黑底文字（"Target? A=confirm B=back"）；本轮
换成原作的形态——**被选中的宝可梦精灵闪烁**，并把"什么时候需要选目标"改成原作规则。

## 做了什么

- **闪烁光标**（`SpriteCB_ShowAsMoveTarget` / `SpriteCB_BlinkVisible`，
  battle_main.c:2020）：选中目标的精灵可见 8 帧、隐藏 8 帧地循环（计数 `target_t`
  从光标打开那一帧起算，等同 ROM 的 8 帧定时器）。`draw_field` 里对闪烁中的那只
  跳过 blit；
- **选择规则**改成 `MoveData.target` 位掩码驱动（HandleInputChooseMove,
  battle_controller_player.c:470）：RANDOM(4)/BOTH(8)/DEPENDS(1)/FOES_AND_ALLY(32)/
  OPPONENTS_FIELD(64)/USER(16) 这些"自己挑目标"的招式不问目标；且当
  `CountAliveMonsInBattle(BATTLE_ALIVE_EXCEPT_ACTIVE) <= 1`（除行动者外只剩一个
  活着的）时自动锁定。此前是写死的 EARTHQUAKE/MAGNITUDE/HELPING_HAND 名单——现在
  SURF/SWIFT/GROWL(BOTH)、EXPLOSION(FOES_AND_ALLY) 等也正确地不再弹目标选择；
- **默认光标**：打开时指向左侧对手，左对手倒下则指右侧
  （battle_controller_player.c:493）；D-pad 上/左=后一个、下/右=前一个
  （`HandleInputChooseTarget` 的 identity 环，本引擎只环两个对手槽、跳过濒死的）；
- 退掉最后一块黑底占位文字（目标选择不再画任何窗口——光标就是闪烁的精灵）。

## 验证

- 新增 `target_picking_blinks_the_chosen_foe`：按 A 两次（FIGHT→SCRATCH）进入目标
  态，光标默认在左对手；→ 走到右边、↑ 走回来；随后按 8 帧节拍比对帧缓冲——第
  8..15 帧与"亮"帧差 >300px，第 16 帧起与"亮"帧相差 <60px（即精灵回来）；
- 新增 `target_picking_follows_the_roms_rules`：SCRATCH/SLEEP_POWDER 要选，
  GROWL/SWIFT(8)、EXPLOSION(32)、HELPING_HAND(16)、COUNTER(1) 不选；队友倒下仍要选
  （两个对手还在），再倒一个对手后自动锁定；`default_target` 随左对手存活切换；
- `capture_doubles_screens` 增加 `target_lit` / `target_dark` 两张（本目录 `screens/`）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 698 全绿（app 543 + data 155，另 3 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 顺带查清的两件事

- **选目标时招式窗留在屏上**：原作进目标态不改 `gBattle_BG0_Y`（招式列表页是 320，
  由 `HandleChooseMoveAfterDma3` 设定；B 退回招式列表时再设 320），所以目标选择页
  和招式列表页是同一屏——我们的渲染本来就一致（截图 `target_lit` 可核对）；
- 目标选择的 **healthbox 弹跳**（`DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`）
  与 **招式预览染色**（`PreviewDeterminativeMoveTargets`：浏览招式时把该招会打到的
  精灵调色板向白色淡入 y=8，每帧重置）**未实现**——前者需要一个已标定的双打盒子
  y 基准（双打没有 ROM savestate 可对帧），后者是逐精灵调色板混合，引擎目前没有
  这套机制。两条都记在这里，留待有 ROM 帧可比时再做。

## 下一刀

双打的换人（`bench_picking`）仍是黑底文字：原作走的是**战斗中的宝可梦列表屏**
（party_menu.c 的一套美术：六格 + 图标 + 血条 + 光标），单打这边同样没有——这是一个
独立的大件（含素材抽取），建议单独一轮做；之后给双打补第 10 个 oracle 场景
（ROM 侧双打 savestate，路由 14 twins 最近）。
