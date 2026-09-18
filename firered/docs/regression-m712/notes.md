# M712 — `CB2_WhiteOut` 的 120 帧黑屏（白屏系列最后一段时序）

M703–M711 把白屏的台词、醒来位置、值班 NPC、护士/妈妈场景、场地毒链条都搬成
原作了，只差最前面的那两秒黑屏：端口一直是"输掉→立刻传送→醒来语"。

## 一、原作是什么

`CB2_EndTrainerBattle` / `SetCB2WhiteOut` 把场地回调换成 `CB2_WhiteOut`
（src/overworld.c:1545-1568）：

```c
void CB2_WhiteOut(void)
{
    if (++gMain.state >= 120)          // 120 帧：屏幕黑着、场地不动
    {
        FieldClearVBlankHBlankCallbacks();
        StopMapMusic();
        ResetSafariZoneFlag_();
        DoWhiteOut();                  // 扣钱、回复、重置、SetWhiteoutRespawn、WarpIntoMap
        SetInitialPlayerAvatarStateWithDirection(DIR_NORTH);
        ...
        gFieldCallback = FieldCB_RushInjuredPokemonToCenter;
        ...
    }
}
```

淡出属于刚结束的那场战斗（战斗那边自己 fade 过），所以这 120 帧是**纯黑 + 锁定**。

醒来那一侧的淡入是 `FadeInFromBlack()`（`Task_RushInjuredPokemonToCenter`
state 2/5）＝ `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, …)`
（src/field_weather.c:748），16 级、每帧一级 —— M705 那个 `WHITEOUT_TEXT_HOLD
= 16` 正好就是它，本轮把这件事写进注释。

## 二、这一轮做了什么

1. `whiteout()` 拆成两拍：它现在只**进入** `CB2_WhiteOut` 的 120 帧黑屏
   （`whiteout_blackout = Some(120)` + `script_lock`，重复调用不叠加），
   原来的身体改名 `do_whiteout()`（扣钱、回复、传送、醒来语）。
2. 场地时钟里数满 120 帧才调 `do_whiteout()`；黑屏期间**整帧让路**
   （`whiteout_blackout` 一起就 `return`，只剩时钟自己在走）：原作那 120 帧是
   回调切换，场地上的任何东西都不跑 —— 这一步是实测逼出来的，见"四、"。输入
   自然也锁着（`FieldCB_RushInjuredPokemonToCenter` 的
   `LockPlayerFieldControls`）。
3. 绘制：黑屏期间整屏黑（`whiteout_blackout.is_some()` 时只 clear），
   黑屏结束后接 M705 的那扇恢复语窗。
4. 驱动侧：debug 状态加 `whiteout_blackout`（剩余帧数），`frlg.py` 的 `st()`
   与 `settle_whiteout` 把它和白屏语、毒链一起等。
5. 单测辅助 `whiteout_now()`：老测试想直接要"醒来之后"的状态时先跑完这 120 帧
   （4 条测试改用它）。

## 三、单测

新 `the_whiteout_holds_a_black_screen_first`：`whiteout()` 之后黑屏计数 = 120、
场地锁着（按方向键不动）、钱还没扣、白屏计数还是 0；跑到第 119 帧仍黑着、
第 120 帧才 `do_whiteout`（计数 +1、扣钱、醒来语上屏）。

## 四、为什么"整帧让路"是必须的（一次真实的踩坑）

只加"数满 120 帧再 `do_whiteout`"这一版，playthrough **确定性地**断在 m07
（两次重跑都一样：m06 用了 82 s、前 6 个里程碑 8 次白屏，正常是 10 次白屏跑完
全程）。日志里 harness 反复报 `condition 'battle' not reached in 600 frames`。

根因：黑屏期间端口仍让场地继续跑 —— 玩家踩进草地照样掷遭遇、`encounter_intro`
照样推进、战斗照样开起来；而 120 帧数满时 `do_whiteout()` 里那句
`self.battle = None` 会把刚开起来的战斗**抹掉**。harness 于是"看到进入战斗、
又看到战斗消失"，卡在等 `battle` 上。

原作不会这样：那 120 帧里场地回调根本不在（`CB2_WhiteOut` 是另一条回调），
所以把整个场地帧让路才是对的。改完 playthrough 立刻回到 11/11。

## 五、电池

- `cargo test -p firered-app --lib`：**1167 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、468.5 s
  （报告 `playthrough_report.json`）—— 10 次白屏每次都会多这 120 帧黑屏。

## 六、白屏系列到此的形状

| 阶段 | 出处 | 状态 |
|---|---|---|
| 败北页（野生/训练家/早期对手） | `BattleScript_LocalBattleLost` | M703/M704 ✓ |
| 场地毒：昏倒语 + 白屏文本 + fade + `SetCB2WhiteOut` | `EventScript_FieldPoison` | M710 ✓ |
| 120 帧黑屏 | `CB2_WhiteOut` | M712 ✓ |
| 醒来位置 + 值班 NPC | `SetWhiteoutRespawnWarpAndHealerNpc` | M705 ✓ |
| 恢复语窗（黑屏白字、4 帧/字符） | `Task_RushInjuredPokemonToCenter` | M705 ✓ |
| 中心护士 / 自家妈妈两条场景 + 鞠躬 | `EventScript_AfterWhiteOut*` | M706/M708/M707 ✓ |

还没做的：战斗结束到白屏之间的**战斗侧淡出**（端口现在直接从战斗画面切到黑屏）、
`WarpFadeInBlack` 之类的地图切换淡入、以及双打引擎的台词/前缀。
