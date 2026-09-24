# M935 — 试做「送出台词由脚本自己接上」：证据齐、改动做完，但牵动开场那一串状态机 —— **整片回退**，只留记录

日期：2026-09-24。M920 §3 记着这件事：端口那两句 "RIVAL sent out X!"/"Go! <mon>!" 是
**按键驱动**的，而原作里它们是**战斗脚本自己接上**的（`BattleIntroPrintPlayerSendsOut` 在
`BattleIntroOpponentSendsOutMonAnimation` 结束时跑），玩家那台控制器在整段送出期间是
`BattleControllerDummy`（src/battle_controller_player.c:2732）—— 于是"敌对那台球还在飞的时候
按 A"在原作里被丢掉、在端口里却能把下一句顶出来。M920 当时试过只把"送出中忽略按键"那道检查
提前，电池的 oracle 驱动因此停在 `intro`，整片回退。

这一片按 M920 的结论做了**完整**的一版：

1. **tick 里自动接上**：`is_trainer && sendout_t.is_none() && !sendout_pending &&
   foe_sendout_t >= SEND_OUT_LEN` 时把 "Go! <mon>!" 置上（对应原作那两步），
   按键处理里那条 "Go!" 分支删掉；
2. 顺带把**狂野对战**那条路留下（它没有敌方的送出可等：原作在野怪那句之后直接印
   `STRINGID_INTROSENDOUT`），否则野怪开场会卡死在 "…appeared!" 那句；
3. 交给行动菜单时把消息框收掉（`message.clear(); typing = false;` —— 原作那边这句由脚本
   关掉，端口原来留着 "Go! <mon>!" 的 typing 状态）。

## 结果：7 条单测红，其中 6 条修好了，1 条没修好

* 修好的 6 条：`battle_screen_draws_the_rom_chrome`、`exp_gain_walks_the_bar_through_a_level_up`、
  `player_exp_bar_follows_the_level_range`、`player_side_bounce_follows_do_bounce_effect`、
  `status_condition_draws_the_badge_art`、`the_battle_cries_on_sendout_and_faint` —— 都是
  **野怪开场卡死**那一个根（第 2 条修法）。
* 修不好的 1 条：`exp_bar_matches_the_roms_own_frames`。它的期望是"经验条从 `beat+14` 起
  **每帧 1 像素**走到 64"（`beat` 由 `pos` 里第一个 `Step::ExpBar` 的帧号推出来），而实测
  变成"先 22 帧 0、再 4/9/14/19/24/28、然后 +1" —— 也就是说**这一版的节拍是错的**，
  而它依赖的正是开场结束时残留的消息/打字状态（`typing`/`typed_frames`/`message`）。
  第 3 条修法（收掉消息框）没有解决它。

因为"绝不留红电池"，这一版**整片回退**（`git checkout crates/firered-app/src/battle.rs`），
树停在 M932 的绿状态（1391 passed）。

## 下一片要带上的东西

* `rust_enter_rival_battle` 的驱动时钟要**重标**：端口 t=0 现在从"tap + 66"变成
  "敌方送出结束 + 打字 + LEAD"（可照 M921 那套量法：从 tap 起逐帧拍，找立绘首动那一帧）；
* 那 6 条"野怪开场卡死"的修法（第 2 条）要**跟着落地**，否则一堆测试红；
* `exp_bar_matches_the_roms_own_frames` 那条的节拍要先**查清**（`strip` 的逐帧数据与
  `pos` 一起打出来看，本片试过加打印但改错了测试的位置，没跑起来）；
* 顺带确认：`settle_intro` 这类"按 A 走完开场"的助手在脚本驱动之后要不要改成"只等时钟"。

## 门控

本片**没有代码落地**：`git status` 只剩未跟踪的 `docs/regression-m935/`；
`cargo test -p firered-app --lib` = **1391 passed / 0 failed**（与 M932 相同）。
