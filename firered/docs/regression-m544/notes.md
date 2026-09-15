# M544 — 双打目标：己方目标接进引擎 + 四格循环（做）+ BAG 槽（未做）

## 1. 原作：目标光标就是"一个 battler id"

双打里选目标，控制器吐给引擎的不是"对手 0/1"，而是**四只里的一只**：

- 初始光标：`HandleInputChooseMove`（`src/battle_controller_player.c:482-500`）——
  `MOVE_TARGET_USER` 的招指向**自己**，其余一律 `GetBattlerAtPosition(position ^ BIT_SIDE)`
  （对面的 LEFT 位）；LEFT 缺席时改指对面 RIGHT 位（`:493-497`）。
- 循环：`sTargetIdentities`（`:171`）= `{PLAYER_LEFT, PLAYER_RIGHT, OPPONENT_RIGHT,
  OPPONENT_LEFT}`；`HandleInputChooseTarget` 里 **LEFT/UP 往前、RIGHT/DOWN 往后**
  （`:357-393` / `:395-434`），每走一格跳过：
  1. **被指挥的那只**——除非当前招式的 `target` 带 `MOVE_TARGET_USER_OR_SELECTED`
     （`:378-390`）；
  2. 不存在的 battler（`gBattlersCount`，`:384-386`）与 `gAbsentBattlerFlags` 标记缺席的
     （`:381`）。
- 确认：A 把 `gMoveSelectionCursor | (gMultiUsePlayerCursor << 8)` 交回去（`:339-346`），
  这个 id 就是 `gBattlerTarget`——之后**整条效果脚本链都读它**，所以"打搭档"和"打对手"
  走的是同一条管线，只是那一个变量不同。
- 选中标记：`SpriteCB_ShowAsMoveTarget`（`src/battle_main.c:2020-2034`）把精灵设成每 8 帧
  翻转一次 `invisible`；同时 `DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`
  （`battle_controller_player.c:326`）让**它的血条框**按 `y2 = Sin(index, 1) + 1`
  （`battle_main.c:2160-2170`）摆 ±1px，并把其余三只的框 bounce 停掉（`:331-337`）。
  没有箭头精灵——"指示"就是**眨眼 + 血条摆动**。

端口里对应的三个量：动作表 `Action { side, slot, target, target_side }`、
每只 battler 的 `alive()`（本端用"未倒下"代替 `gAbsentBattlerFlags`）、以及
`TARGET_IDENTITIES`（新，四格环）。

## 2. 引擎：`Action` 扩到己方目标

`crates/firered-app/src/double_battle.rs`

| 改动 | 位置 | 说明 |
| --- | --- | --- |
| `Action` 增 `target_side: Side` | `:299-321` | `target` 仍是槽位，但**归哪一侧**由它定；换人动作里 `target` 还是队伍下标 |
| `choose_action_at(dex, chart, slot, move, side, slot_)` | `:775` | 新增的落点；旧的 `choose_action(...)` 变成它的 `Side::Player.other()` 薄壳（337 处调用点不动） |
| `pick_target` 返回 `(Side, usize)` | `:3569` | 己方目标（`target_side == action.side`）**直取**：FOLLOW_ME / LIGHTNING_ROD / RANDOM 都是"打对面"才有的改向，`:339-346` 交回去的 id 就是目标本身 |
| PP 计费 | `:1451` | `Cmd_ppreduce`（`battle_script_commands.c:1123-1144`）默认分支读 `gBattlerTarget` 那一格 |
| 落点派发 | 30 处 `pick_target` 调用点 | 效果分支改用 `pick_target` 交回的侧：伤害（`strike(dex, chart, action, tgt_side, target, …)`，`battle_scripts_1.s` 的 damage 链读 `gBattlerTarget`）、状态/能力变化（`BattleScript_EffectStatDown` 一族）、`Cmd_copyfoestats`(PSYCH_UP)、`Cmd_tryswapitems`(TRICK)、`Cmd_painsplitdmgcalc`(PAIN_SPLIT)、`Cmd_setseeded`、`Cmd_trysetencore`/`taunt`/`torment`/`disable`、`EFFECT_BIND`、`ATTRACT`/`TRANSFORM`/`SWAGGER`/`FLATTER`/`MEMENTO`/`ROLE_PLAY`/`NIGHTMARE`/`CURSE`/`SKILL_SWAP`/`TICKLE`(MultiDrop)/`FORESIGHT`/`LOCK_ON`/`MEAN_LOOK`/`MIRROR_MOVE`/`ROAR` 等 |
| 派生动作 | `:1379`/`:1407`/`:1492`/`:2279` | 抢夺/魔法外衣反弹/`NATURE_POWER`/`MIRROR_MOVE` 各自带上目标侧 |

留在 `side.other()` 的地方是**本来就该指对面**的：`Cmd_ppreduce` 的 OtherSide/Field 分支、
BIDE 的还击、SNATCH/MAGIC_COAT 的持有者、SPIKES 落点、`TARGET_BOTH`/`FOES_AND_ALLY` 横扫。

## 3. UI：四格环

- `TARGET_IDENTITIES`（`:64`）= 原作顺序；`target_cursor` 变成**表下标 0..3**。
- `default_target()`（`:5818`）：对面 LEFT，缺席时对面 RIGHT（`:493-497`）。
- `target_step(dex, slot, name, ±1)`（`:5848`）：先跳"被指挥的那只"（`MOVE_TARGET_USER_OR_SELECTED`
  例外），再跳倒下/缺席的；环长 4，转满一圈没得选就停在原地。
- `target_pick()`（`:5836`）：把下标换成 `(side, slot)`，A 提交时交 `choose_action_at`。
- `target_blink_off(side, slot)`（`:5872`）：两只己方背影也参与眨眼（原来只有对手正面）。
- `target_bounce_off()`（`:5881`）：`Sin((128 + 15t) mod 256, 1)`，与动作菜单那条
  `bounce_off`（delta = 7）同一个正弦，只是 15/帧；画框时按 `target_pick()` 加到**那一只**
  的框上（`:6175-6185`），两侧通用。

**没做到的**：跳"自己"这条规则里的 `MOVE_TARGET_USER_OR_SELECTED` 分支**没有招式能触发**——
原作 386 条招里没有一条 `target` 带这个位（`grep -c "target = MOVE_TARGET_USER_OR_SELECTED"
src/data/battle_moves.h` = 0），所以只有代码路径、没有可跑的用例（HELPING_HAND 是
`MOVE_TARGET_USER`(16)，压根不开选择器）。

## 4. 测试（撤销即红，都验过）

`crates/firered-app/src/double_battle.rs` 的 `tests544`：

| 用例 | 断言 |
| --- | --- |
| `the_target_cursor_walks_all_four_battlers` | 从对面 LEFT 出发：Right → 搭档（跳过自己）→ Right → 对面 RIGHT → Right → 回到对面 LEFT；Left/Up 反向同理；连按 8 次 Right 都**不出现自己** |
| `the_target_cursor_steps_over_a_down_battler` | 搭档倒下时 Right 从对面 LEFT 直接跳对面 RIGHT；对面 RIGHT 倒下时 Right 落在搭档 |
| `an_ally_aimed_attack_lands_on_the_partner` | 光标停在搭档后 A：SCRATCH 打掉搭档 HP（200→<200），自己满血、两只对手满血（同伴那发 TAIL_WHIP 不掉血） |
| `an_ally_aimed_status_move_lands_on_the_partner` | SAND_ATTACK 指搭档：搭档 ACCURACY -1，对手两级不动 |
| `the_picked_ally_blinks_and_its_box_sways` | 光标在搭档身上时：搭档背影每 8 帧消失一次（>300px 差）、下一周期原样回来；`target_bounce_off` 走满 {-1, 0, +1} |

**撤销即红**（人工验证）：把 `choose_action_at` 里己方目标强制回 `Side::Player.other()`
（等价于"没扩到己方"），前两条打搭档的用例 FAILED；把 `target_step` 里"跳过被指挥的那只"
去掉，五条全 FAILED。

原有两条 M437 用例按新环改过期望：`target_picking_blinks_the_chosen_foe`（Right 现在落在
搭档、Up 回到对面 LEFT）、`target_picking_follows_the_roms_rules`（`default_target()` 现在
是表下标，用 `TARGET_IDENTITIES[...]` 解码）；`game.rs` 的 `double_battle_menu_navigation`
同理（对面 LEFT → Right → 对面 RIGHT 要按两次）。

## 5. 验证（本轮实测）

| 电池 | 结果 |
| --- | --- |
| `cargo test` | **1065 通过**（app 836 + data 229），基线 1060 + 新增 5 条 |
| `cargo test --features audio -p firered-app` | **844 通过**（基线 839 + 5） |
| visual oracle（`--output /tmp/m544-vo`，19 场景） | 十八个 **0px** + `summary_flip` **26px = 0.0677%**（带排除，未改 `SCENE_EXCLUDE`）；`double_battle` **0px**；校准 3/3（`rom_self_zero` 0px / `ours_self_zero` 0px / `injection_detected` 64px） |
| `scripts/content_regression.py` | **13/13** pass |
| `scripts/playthrough_frlg.py` | m01–m05 全到（`{"status": "pass", "reached": ["m01"…"m05"]}`） |

oracle 的 report 抄在本目录 `report.json`。

## 6. 截图

`docs/regression-m544/target-*.png`（本目录 `shots.py` 重跑同一场 Route 12 年轻夫妇双打）：

| 图 | 内容 |
| --- | --- |
| `target-left-foe-lit.png` | 选择器开在对面 LEFT（`HandleInputChooseMove` 的默认位） |
| `target-left-foe-dark.png` | 8 帧后：对面 LEFT 的正面消失 |
| `target-partner-lit.png` | 按一次 Right——**落到搭档身上**（跳过被指挥的自己） |
| `target-partner-dark.png` | 8 帧后：**己方背影**消失（M544 新做的） |
| `target-partner-sway-a/b.png` | 搭档仍处于暗相位、屏幕别处一动不动，唯一差的就是**它自己那只框**的 1px 摆动（脚本在 20 帧里逐对比：190 对中 42 对是"只动框"的，最大一对差 1455px） |
| `target-right-foe.png` | 再按 Right：对面 RIGHT |

两点读图提示：
- `OPPONENT_LEFT` 的**正面画在屏幕右上**（`OPPONENT_LEFT_CENTER_DOUBLES = (200, 40)`），
  所以"开在对面 LEFT"在图上被眨眼的是右侧那只粉 Nidoran♂（`left-foe-*` 两张的差值只在
  它的立绘与它的框上）；
- 与 M543 那三张（`double-5/6/7-*`）是同一场、同一个选择器：那次光标只有两格，
  `7-target-right` 停在对面 RIGHT（差值落在 (135,32)-(167,60)，即 `OPPONENT_RIGHT_CENTER_DOUBLES
  = (152,32)` 那只）；本目录的 `right-foe` 是走完"搭档"之后按到的同一格，`partner-*`
  三张则是 M544 新增的那一格。

## 7. 未做

- **BAG 槽**：双打引擎仍没有背包相位（`BattlePhase::BagMenu` 与双打的动作/目标管线不同），
  双打用道具还要接"道具的目标选择"（原作可对四只中的任意一只用）。与 M543 同一条欠账。
- **敌方 AI 不指向自己人**：`enemy_action` 的目标永远是玩家侧槽位（`target_side =
  Side::Enemy.other()`），所以原作里"给搭档 HELPING_HAND"这类敌方配合没有建模——本轮
  只做了玩家侧的选择器与派发。`Action` 现在带得动这个信息，接 AI 是下一刀。
- `summary_flip` 的 26px（M542 结论）仍在 `SCENE_EXCLUDE`，未动。
