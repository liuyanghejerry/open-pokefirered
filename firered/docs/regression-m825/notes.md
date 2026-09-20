# M825 — 双打也逐只结算经验（把 M824 的时机补完）

## 缺口

M824 把单打的 `Cmd_getexp` 搬进了战斗（对面一倒下就结账），双打那边还是老样子：
`faint_pass` 只记 `(species, level)`，等整场结束由地面用**最后的** `slot_party_index`
当参与者一次性补算。于是双打里：战败同样不留经验、升级不在战斗内生效、参与者名单
还是错的（后上场的会被当成全程参与）。

## 落地

- `DoubleBattle` 新增 `sent_in: Vec<bool>`（`gSentPokesToOpponent`）：开局两只 +
  每一次换人（`slot_party_index[..] = …` 的三处 + 倒下补位那处）都打标记。
- `DoubleBattle::grant_faint_exp(dex, species, level)`：对面倒下时立刻结账——
  参与名单是**那一刻**的 `sent_in`，经验落在 `player_party` 行上（收官写回的就是这
  些行），`MonGainEVs` 跟着走；在场且拿到经验的那只按 ROM 的 `gBattleMons` 刷新块
  补上等级/经验/HP/上限（五个能力值照 M824 的取舍留在收官时生效）；消息进
  `self.messages`（双打的页队列），`SE_EXP` 与 `MUS_LEVEL_UP` 进 `pending_sfx`。
- 学习问句、升级开出的进化、土居忍士的壳记在 `exp_learns`/`exp_evolutions`/
  `exp_shell`，由地面在收官时接手——`take_battle_exp` 拆出共用的 `take_exp_bank`，
  两台引擎同一套（只有赢才排进化）。
- `finish_double` 的行回写照单打一样带上 `exp/level/五维/EV/友谊/moves/known_moves`；
  原来那段 `grant_exp_from_foes` 补算删掉。
- `grant_exp_from_foes` 现在只剩测试在用（两台引擎都自己结了）：标成 `#[cfg(test)]`
  并写明它是"测试驱动共用结算的手段"，`main.rs --levelup` 那条改走
  `exp_awards` + `Growth::grant_exp`（同一套数学，不再是第二条实现）。

## 测试

- `game.rs::double_battle_exp_lands_at_the_faint`（新）：双打里只放倒第一只——行上
  已经有经验、页队列里有 ROM 那句 `X gained N EXP. Points!`、第二只还站着；收官后
  这份经验落到地面队伍。
- 既有的 `double_battle_win_flow` 继续覆盖"两只都倒 → 赢 → 奖金"；单打那三条 M824
  测试不变。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1241 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **309 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（467.8 s，467 场战斗 / 6 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 说明

- 双打的换人规则里"AI 让对手换人"（`B_ACTION_SWITCH`）不经过 `slot_party_index`，
  那是**对面**的事，与玩家参与名单无关。
- 现在两台引擎的经验时机、消息、EV、升级、学习/进化交接都在一处（`exp_awards` +
  `Growth::grant_exp`），后面再加"经验条动画"或"野战胜负 BGM 提前"只需要动一处。
