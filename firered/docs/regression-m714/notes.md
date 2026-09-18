# M714 — 双打的训练家败北台词（`trainerbattle_double` 的 `lose_text`）

M713 收尾时留下的缺口：双打的胜利页面里少了中间那页 —— 训练家被你打败时说的
那句（单打早就有 `pending_defeat_text` 那条路，M693）。这一轮补上。

## 一、原作是什么

`trainerbattle_double TRAINER, intro, lose, not_enough, …`
（asm/macros/event.inc:751-759）的第 3 个参数就是 `lose_text`，战斗胜利时由
`BattleScript_LocalTrainerBattleWon` 印出来：

```
	printstring STRINGID_PLAYERDEFEATEDTRAINER1          ; "Player defeated\n{CLASS} {NAME}!"
	trainerslidein BS_ATTACKER
	waitstate
	printstring STRINGID_TRAINER1LOSETEXT                ; ← lose_text（多页）
	getmoneyreward …
	printstring STRINGID_PLAYERGOTMONEY                  ; "{player} got ¥N\nfor winning!"
```

（data/battle_scripts_1.s:2912-2921；单打的双胞胎只是没有 `trainerslidein`。）

## 二、这一轮做了什么

1. `DoubleBattle.trainer_defeat_text`（宏的 `lose_text`），由
   `game.rs` 的双打构造点用 `self.pending_defeat_text.take()` 交棒 ——
   宏的分支（`trainerbattle_single | _double | _no_intro`）本来就把 lose_text
   存进 `pending_defeat_text`，所以双打只是之前没取。
2. `win_pages()` 在 "Player defeated" 与奖金页之间插入败北台词，切页用新助手
   `text_boxes()`：`GameText` 已经按原作的 `\p` / `\n` / `\l` 断好，一页一框、
   两行用 `\n` 连起来（和单打 `text_pages` 的配对规则一致）。

## 三、单测

`the_doubles_end_pages_speak_the_singles_script` 扩写：给
`trainer_defeat_text = "You two are tough!\pBetter luck\nnext time."` 之后，
`win_pages()` 是四页 —— `Player defeated\nGIA & JES!` / `You two are tough!` /
`Better luck\nnext time.` / `RED got ¥…`。

## 四、电池

- `cargo test -p firered-app --lib`：**1168 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、`playthrough_report.json`。

## 五、还没做的

- 双打出招的**节奏**（页间按键、`trainerslidein` 立绘）：双打的页目前还是队列里
  一个字符串一页，没有单打 M695 那套立绘滑回。
- 战斗结束到白屏之间的**战斗侧淡出**（单打双打都缺）。
- `lines.json` 里 178 条日文条目（上游同源，需以 (U) 版 ROM 为源才能清）。
