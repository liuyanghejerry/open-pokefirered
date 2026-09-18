# M713 — 双打的收尾台词与 `Foe ` 前缀（和单打同一套脚本）

审计里那条"单打双打各自维护一套结算"的一小块：双打引擎的收尾还是自造句
（`You defeated X!` / `You have no more POKéMON that can fight!`），对手名也没有
前缀。这一轮把它对齐单打已经做过的那套（M693/M694/M703/M709/M711）。

## 一、原作是什么

双打的收尾跑的是**同一批脚本**：胜利 `BattleScript_LocalTrainerBattleWon`
（`"Player defeated\n{CLASS} {NAME}!"` → 训练家的败北台词 → `getmoneyreward`
的 `"{player} got ¥N\nfor winning!"`，src/battle_message.c:373/:73），失败
`BattleScript_LocalBattleLost` 的训练家分支（M703 已经搬过一遍，
data/battle_scripts_1.s:2940-2947）。名字前缀同样是 `HANDLE_NICKNAME_STRING_CASE`
（:1807-1813）：FIRE RED 的双打只可能是训练家战（野生双打不存在），所以对手一侧
一律 `Foe `。

顺带对齐的两句：

- `sText_PkmnCutsAttackWith` = `"{attacker}'s {ABILITY}\ncut {target}'s ATTACK!"`
  （:276）—— 双打的 INTIMIDATE 入场句原来也是自造；
- `sText_PkmnSnatchedMove` = `"{snatcher} SNATCHED\n{victim}'s move!"`（:246）——
  抢招那句原来是单行的 `"{thief} SNATCHED {victim}'s move!"`。

## 二、这一轮做了什么

1. `DoubleBattle` 新增 `player_name` / `badge_count` / `player_money`
   （两处构造点由 `game.rs` 冻结，和单打 M703 的 `stamp_battle_loss_context`
   同一时机），新增 `prize()`（4 × 对方最高等级 × 职业倍率）与
   `loss_amount()`（共享的 `whiteout_money_loss`）。
2. `win_pages()` / `loss_pages()` 取代四处自造 push（回合末与倒下补位两条路），
   页面文案、顺序、钱数都和单打/地面一致（训练家的败北台词缺席 —— 双打构造时
   没有宏的 `lose_text`，记为缺口）。
3. 出招那句用 `{B_ATK_NAME_WITH_PREFIX}`（对手一侧 `Foe `）；INTIMIDATE 与
   SNATCHED 两句换成原作自己的句子（后者同时改成原作的两行）。
4. `game.rs`：双打胜利不再自己贴 "You defeated…\nGot ¥…" 的 notice —— 钱照付
   （`db.prize()`），台词由战斗内那两页印（和单打 M693 的做法一致）。

## 三、单测

- 新 `the_doubles_end_pages_speak_the_singles_script`：败北五页逐页断言
  （含 `RED paid ¥240 as the prize\nmoney…`，30×4×2 的共享公式）＋胜利两页
  （`Player defeated\nGIA & JES!` 与 `RED got ¥…`）＋自造句已消失。
- 三条旧测试跟上新文案：`intimidate_cuts_both_foes_on_entry` 断
  `INTIMIDATE…cut`；两条 SNATCH 测试断 `Foe MEOWTH` 与 `'s move!`。

## 四、电池

- `cargo test -p firered-app --lib`：**1168 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、506.9 s
  （报告 `playthrough_report.json`）。

## 五、还没做的

- 双打的**训练家败北台词**（`trainerbattle_double` 宏的 `lose_text` 没有进双打
  构造；单打有 `pending_defeat_text` 那条路）。
- 双打的收尾**页间按键节奏**（现在还是队列里的一个字符串一页）。
- `CB2_WhiteOut` 之后的战斗侧淡出（单打双打都缺）。
