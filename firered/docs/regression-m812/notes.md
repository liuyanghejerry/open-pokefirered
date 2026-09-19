# M812 — SOFTBOILED / MILK DRINK 的场地上用（用者与受者分开）

## 缺口

`use_bag_item_on_mon` 里有一段**端口自己写的** SOFTBOILED：把"队伍首位"当用者、
回受者一半上限、不花任何代价，而且判定用的招式名拼成 `"SOFTBOILED"` —— 真实的招式名
是 `SOFT_BOILED`（原作的 `MOVE_SOFT_BOILED`），所以那段在生产里根本走不到，只有
一条按它自己写的单测在喂这个字符串。原作那条规则是另一回事：
`Task_TryUseSoftboiledOnPartyMon`（src/fldeff_softboiled.c:36-63）。

## 原作形状（本次照抄的对象）

1. `SetUpFieldMove_SoftBoiled`（:16-24）——**用者**（队伍页里那一只）自己的
   `curHp > maxHp / 5` 才成，否则队伍页印 `PARTY_MSG_NOT_ENOUGH_HP`
   （`gText_NotEnoughHp`＝"Not enough HP‥"）。MILK DRINK 共用这个函数。
2. `ChooseMonForSoftboiled`（:26-34）——同一个队伍页转成"给谁用"模式，
   印 `PARTY_MSG_USE_ON_WHICH_MON`（"Use on which POKéMON?"）。
3. `Task_TryUseSoftboiledOnPartyMon`：选中倒下 / 满血 / **就是用者自己** →
   `gText_CantBeUsedOnPkmn`（"This can't be used on that POKéMON."）并退回"给谁用"。
4. 成了：`PartyMenuModifyHP(…, user, -1, maxHp(user)/5)` —— **用者先自付**上限的
   1/5（循环在 0 HP 处停；上面的门保证不会掉到 0）；接着受者按同样多（`+1` 一帧、
   撞到自己上限就停）回血，页面印
   `gText_PkmnHPRestoredByVar2`＝"{受者} 的 HP 由 {实际回的血} 点回复"。
5. `Task_FinishSoftboiled`：页面回到 `PARTY_MSG_CHOOSE_MON`，站着不动。

## 落地

- `battle.rs`：`PartyPick::FieldMoveSoftBoiled(usize)`（载荷＝**用者**的槽位）。
- `game.rs`：`field_move_from_party` 的 `"SOFT_BOILED" | "MILK_DRINK"` 分支按 1)
  2) 走（用者不够 HP 就把 `NOT_ENOUGH_HP` 交给队伍页那句；成了就
  `open_party_pick(FieldMoveSoftBoiled(用者), "Use on which POKéMON?")`）；
  答案由新的 `softboiled_picked(用者, 受者)` 处理：三条拒绝回到"给谁用"并给出
  `gText_CantBeUsedOnPkmn`，成了就按 4) 结算并印那句话、页面回到
  `Choose a POKéMON.`。
- 文案（`party_menu.rs`）：`NOT_ENOUGH_HP`（注意原文的是 `‥` 这个字符）、
  `CANT_BE_USED_ON_POKEMON`、`hp_restored_message(昵称, 点数)`；
  `SE_USE_ITEM`(=1) 借用既有的常量（原作两次 `PlaySE(SE_USE_ITEM)`）。
- **删掉**端口那段与 `"SOFTBOILED"` 拼写的老实现与它的单测
  （`softboiled_heals_half_lead_max`）：规则现在只有原作那一条，原处留了说明。

## 测试

- `game.rs::softboiled_spends_the_users_hp_on_a_member`（新）：`SOFT_BOILED` 行 →
  页面问"给谁"；选自己 / 满血的那只 / 倒下 的那只 → 都是
  "This can't be used on that POKéMON." 且一点 HP 都没动；选受伤的那只 →
  用者 60→48（自付 12）、受者 10→22，页面印 "PIDGEY's HP was restored by 12 point(s)."；
  用者自身 ≤ 上限/5 时 → 队伍页那行 "Not enough HP‥"。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1229 passed / 0 failed / 5 ignored**（+1 新 / −1 老） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（476.9 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 还没做的

- **FLY / SURF / WATERFALL** 的队伍页入口；**「放出宝可梦」那一拍**
  （`Task_ShowMon_Outdoors`，M808 起挂着）；以及 `use_bag_item_on_mon` 里
  FLASH / TELEPORT / DIG / SWEET_SCENT 那几条同样"只剩测试在走"的分支——
  M811 之后规则已经移到队伍页那条路上，值得下一轮一并清理。
