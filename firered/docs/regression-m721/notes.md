# M721 — 木牌"走开就关"的阅读框（signmsg / SetWalkingIntoSignVars）

Pallet Town 招牌大姐那场戏是这张地图最后一段手写。它一直没交出去，是因为
脚本里有两个端口没实现的 `special`（`SetWalkingIntoSignVars`、
`DisableMsgBoxWalkaway`）。这一轮把这对连同它们背后的机制一起补上，
`PalletTown_EventScript_SignLadyTrigger` 和她的对象脚本
`PalletTown_EventScript_SignLady` 都变成可跑。

## 一、原作是什么

三条命令，出处都在 `src/script.c` / `src/field_control_avatar.c`：

| 命令 | 原作 | 作用 |
|---|---|---|
| `signmsg` / `normalmsg` | `MsgSetSignpost` / `MsgSetNotSignpost`（script.c:280-288） | 从这里开始的框子用木牌（灰）外观 |
| `special SetWalkingIntoSignVars` | :260-264 | `gWalkAwayFromSignInhibitTimer = 6` + `sMsgBoxIsCancelable = TRUE` |
| `special DisableMsgBoxWalkaway` | :245-248 | `sMsgBoxWalkawayDisabled = TRUE`（这个框必须读完） |

真正的机制是 `FieldInput_HandleCancelSignpost`（field_control_avatar.c:301-330）：
框子开着时**先**数那个 6 帧抑制（免得开框那一步顺手把它关掉），之后只要
按住一个与朝向不同的方向，就关框（那一帧不迈步——原作会先锁场子跑
`EventScript_CancelMessageBox`）。按 START 也是同样的取消（顺带开菜单）。

两个状态各自的作用域是**一条脚本**：`ScriptContext_SetupScript`（:347-351）
每次起脚本都会把 `sMsgBoxIsCancelable` 清掉、把 `sMsgBoxWalkawayDisabled`
恢复。走进木牌（`TrySetUpWalkIntoSignpostScript` → `SetUpWalkIntoSignScript`，
:745/:805-812）开的那种框会自己把 cancelable 立起来——按 A 读的框不会
（它走 `ScriptContext_SetupScript`）。

原型例子是招牌大姐：她先念自己抄的那页（普通框），然后
`SetWalkingIntoSignVars` + `signmsg` 展示 TRAINER TIPS 那页（灰木牌外观），
最后 `normalmsg` 收尾——同时她还要确保这页被读完，所以也就上了
`DisableMsgBoxWalkaway`。

## 二、这一轮做了什么

1. **端口**（`game.rs`）：
   - `signmsg` / `normalmsg` 从 no-op 里拆出来，改成真的开关 `msg_signpost`
     （框子逐帧按它画，所以效果和原作一样是"立刻换外观"）；
   - 新字段 `msgbox_cancelable` / `walkaway_inhibit` / `msgbox_walkaway_disabled`；
   - `special SetWalkingIntoSignVars` / `special DisableMsgBoxWalkaway` 落成真实现；
   - `start_script` / `start_script_at` 起脚本时照 `ScriptContext_SetupScript`
     清掉这两个状态；
   - 走进木牌开框的那条路（`TrySetUpWalkIntoSignpostScript`）照
     `SetUpWalkIntoSignScript` 立 `walkaway_inhibit = 6` + cancelable；
   - **对话接管输入那个分支的最前面**加 `FieldInput_HandleCancelSignpost`
     的规则（这一步很关键：端口的框子会 `return`，走开取消必须在那之前判）。
2. **抽取器**：`SPECIALS` 加 `SetWalkingIntoSignVars`；重生成之后
   `PalletTown_EventScript_SignLadyTrigger`（触发）和
   `PalletTown_EventScript_SignLady`（她的对象脚本，闭包里带 `ShowSign`）
   双双变成 runnable，于是 PalletTown 那条"整表可跑就走语料"的闸门
   （M720 加的）自动把两场戏都接管了。
3. **删手写**：`run_coord_script` 里招牌大姐那段 `start_cutscene` 整段删掉
   （她的场景、她的两个 `setvar`、`setflag` 现在都是语料的）。

## 三、测试

- 新增 `walking_away_closes_a_board_reading`：走进华蓝市那块木牌开框（抑制期内
  按键不关）→ 按住反方向 → 框关、木牌样式脱下、状态清零；
- `the_sign_lady_scene_turns_the_pair_before_the_line` 改成脚本节拍（两段
  `applymovement` 走完才出框、她朝右玩家朝左）；
- `sign_lady_arms_after_the_start_menu` 补上第二页：`signmsg` 之后那页必须是
  灰木牌（`msg_signpost`），且 `msgbox_cancelable && msgbox_walkaway_disabled`；
- `an_npc_speaks_in_its_sprites_colour`：她的对象脚本现在可跑（多了一段
  感叹号和让路），翻完再断言"对着空气按 A 回到中性色"；
- `every_whitelisted_special_has_an_implementation` 的表里补上这两个名字。

## 四、电池

- `cargo test -p firered-app --lib`：**1172 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**287 通过**。
- content regression：**23/23**。
- playthrough：**11/11 pass**，469 战、8 次白屏
  （`/tmp/pt-m721/first-clear-progress.json`）。
- 抽取器 `--check`：object scripts / local ids / heal locations 一致。

## 五、还没做的（下一轮候选）

- 研究所里剩下那几个 NPC（Aide1/2/3、Pokedex、两块木牌）——脚本都可跑，照同样
  闸门整张地图交出去即可；
- 战斗**开场**过渡（`GetWildBattleTransition` / `GetTrainerBattleTransition`）；
- 双打的 `trainerslidein` 训练家立绘。
