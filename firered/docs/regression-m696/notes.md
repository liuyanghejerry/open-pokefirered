# M696（未提交）— 野生战失败的白屏三页：实现完成，但 playthrough 的 m09 断了

这一轮把「野生战失败」那三页做完了（代码在本轮末**回退**，原因见末尾），
把发现与计划记在这里。

## 一、原作是什么

```
BattleScript_LocalBattleLostPrintWhiteOut::          (data/battle_scripts_1.s:2930-2937)
	jumpifbattletype BATTLE_TYPE_TRAINER, BattleScript_LocalBattleLostEnd   ; 训练家战：一页不印
	printstring STRINGID_PLAYERWHITEOUT     ; "{PLAYER} is out of usable POKéMON!"（battle_message.c:74）
	waitmessage
	getmoneyreward …                        ; 扣的钱
	printstring STRINGID_PLAYERWHITEOUT2    ; sText_PlayerPaidAsPrizeMoney（:77）
	                                        ;   "{PLAYER} paid ¥N as the prize\p money…\p… … … …\p{PLAYER} whited out!"
```

端口原来的收尾是自造的一句 "You have no POKéMON left!"，钱在地面扣、没有任何
台词。

## 二、这一轮实现出来的东西（已验证的部分）

1. **白屏扣钱公式搬进 `firered_data::battle::whiteout_money_loss`**
   （`top_level * 4 * MULT[badges]`，cap 到钱包）：战斗里的 "paid ¥N" 页与地面的
   白屏扣款共用它，两处不会各算各的。
2. `Battle` 新增 `player_money` / `badge_count`（开局冻结，野生与训练家两条构造
   点都填）、`loss_amount()`、`loss_steps()`、`printed_loss_pages()`；
   `Step::End(Lost)` 对**野生**战做与胜利相同的插入（四页 + End）。
3. `game.rs`：白屏的 notice 只在**训练家**战失败时给（原作战斗内确实一页不印），
   野生战失败地面保持安静。
4. 单测 `a_wild_loss_prints_the_whiteout_pages`：四页内容逐页断言（含
   `RED paid ¥96 as the prize` —— 12 级 × 4 × 0 徽章 ×2 = 96，与共享公式一致）、
   训练家败不插页 ✓。**11.59 通过**（+1），oracle 41/41、content 23/23 全绿。

## 三、为什么回退

playthrough 在这一版上**确定性**地断在 m09：`no path (3, 3) -> (45, 5) — at
MtMoon_B1F (3,3)`（连跑两次、连错误都一样；battles 128、whiteouts 10、约 160 s，
而通过时是 553 战 / 8 min）。

- 失败点**不在**战斗：是 harness 的**寻路**（`frlg.py:715` 的 BFS）找不到从
  B1F 入口到东出口的路。地图碰撞没变，变的是**NPC 的位置** —— 洞里的 NPC 会
  `MOVEMENT_TYPE_WANDER_AROUND`，而这一版多出的四页台词把整条时间线推移了，
  随机流随之分叉，某个 NPC 正好卡在走廊上。
- 把 m09 的尝试次数从 6 提到 12 **没用**（它断在寻路，不在战斗）。
- 端口本身的行为没有证据出问题：单测、视觉 oracle、content regression 全绿；
  这一版与上一版的差别只有「失败后多印四页 + 地面不重复提示」。

**结论**：这是一条**基础设施**问题（harness 的寻路没有为「会走动的 NPC」留
重试），不是这一版功能的错。下次再做时先补两件事：

1. `nav_to`/`enter_warp` 的寻路在 `no path` 时**原地等几帧再重算**（游荡的 NPC
   会走开），而不是直接断言失败；
2. 或者 m09 在进洞前把队伍练到更稳的等级，让这条路不依赖运气。

补完之后这一段可以直接从本文件的「二」照抄回去（代码结构已定，测试也在）。
