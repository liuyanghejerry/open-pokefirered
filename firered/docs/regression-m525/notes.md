# M525 — 火箭游戏城的老虎机

M523/M524 之后，玉虹火箭游戏城只剩"兑换壳"：兑奖台、代币柜台的脚本都在
（`docs/regression-m503`），但**老虎机本体没有**——`playslotmachine` 没接，
机器前的 sign 脚本落到通用文本分支。本轮照 `src/slot_machine.c`（2527 行）
把规则、流程与入场补齐，规则全部抽成纯函数（本仓库 `summary::flip_phase` /
`berry_pouch::wobble_angle` 同款写法），逐条标 decomp 行号。

代码：`crates/firered-app/src/slot_machine.rs`（新，约 1500 行含测试）、
`crates/firered-app/src/game.rs`（入口 sign、`ChoiceAction::PlaySlots`、
`slots` 字段、mode `slots`、绘制挂点）、`crates/firered-data/src/sfx.rs`
（五个音效常量）。

---

## 1. 一次旋转：从按键到结算

### 1.1 入场（脚本层，`data/maps/CeladonCity_GameCorner/scripts.inc`）

| 行 | 脚本/命令 | 说明 |
|---|---|---|
| `:233-387` | `…_EventScript_SlotMachine0` … `…SlotMachine21` | 22 台机器的 sign 脚本：`lockall` + `setvar VAR_0x8004, N` |
| `:243-244` | `…_EventScript_SlotMachine` | `goto_if_unset FLAG_GOT_COIN_CASE → …_SlotMachineNoCoinCase`（`:389-392` 打印"A COIN CASE is required…"，text.inc:126） |
| `:245-246` | `msgbox …_Text_SlotMachineWantToPlay, MSGBOX_YESNO` | text.inc:133 = "A slot machine!\nWant to play?"；NO → `…_DontPlaySlotMachine`（`:239-241`） |
| `:247-257` | `setfieldeffectargument…` + `dofieldeffect FLDEFF_SMILEY_FACE_ICON` | 玩家头顶笑脸图标，`waitfieldeffect` 等它 |
| `:258` | `specialvar VAR_RESULT, GetRandomSlotMachineId` | **机器号是抽的**：`sSlotMachineIndices[Random() % 22]`（`src/field_specials.c:362-384`、`:387-391`）= `0×11, 1×2, 2×3, 3×3, 4×2, 5×1` |
| `:259` | `playslotmachine VAR_RESULT` | `ScrCmd_playslotmachine`（`src/scrcmd.c:1983-1988`）→ `PlaySlotMachine(idx, CB2_ReturnToFieldContinueScriptPlayMapMusic)` |
| `:260-261` | `releaseall` / `end` | 退出机器后脚本继续（CB2 回来时） |

注意：sign 脚本里 `setvar VAR_0x8004, N` 的 N **从未被读**——`playslotmachine`
读的是 `VAR_RESULT`，所以站在哪台机器前都一样（本端口照此实现）。

`PlaySlotMachine`（`slot_machine.c:863-878`）：`ResetTasks()`、分配状态、
`machineIdx` 夹到 `0..5`（`sReelBiasChances` 只有 6 行，`:871`）、
`InitSlotMachineState`（`:880-895`：三个盘 pos=0、subpixel=0、spinning=FALSE、
`destReelPos=REEL_LENGTH`=21 作为"无目标"哨兵）。

### 1.2 画面与任务（`CB2_InitSlotMachine`，`:897-926`）

`SLOTTASK_GFX_INIT`（`SlotsTask_GraphicsInit`，`:2007-2099`）建 BG3 暗化底、
BG2 机器图、三组精灵（reel_icons 5×3、digits、clefairy），淡入后建两个 task：

- `MainTask_SlotsGameLoop`（优先级 0，`:946-1051`）
- `Task_SpinReels`（优先级 1，`:1274-1302`）

之后每帧 `CB2_RunSlotMachine`（`:938-944`）：`RunTasks` → `AnimateSprites`
→ `BuildOamBuffer` → `UpdatePaletteFade`。

**时间线（关键帧）**：

| 事件 | 帧数 | 出处 |
|---|---|---|
| 一个符号 | **3 帧**（`reelSubpixel` 0,1,2；第 3 帧 `reelPositions--`，<0 → 20） | `:1286-1293` |
| 副像素位移 | 每帧 **8px**（`ypos = reelSubpixel * 8`），一行 24px = 3×8 | `:1850`，精灵间距 `44 + 24*j`（`:1826`） |
| 停盘键 → 停住 | 最多 **4 格 = 12 帧**（候选偏移只在 `nextPos` 起 0..4 格内） | `:1395-1405`（reel1）、`:1426-1449`、`:1468-1488` |
| 克里法莉跳一下 | **1 帧**（`SlotsTask_ClefairyUpdateOnReelsStart`，`SetClefairySpriteAnim(1)`） | `:2134-2138`、`:1012` |
| 中奖线闪 | 每 **8 帧** 换一次 payout 灯（`data[2] += 32; &= 0x7F`），亮度 = `gSineTable[data[4]] >> 5`，`data[4] += 8` 每帧 | `:2398-2430` |
| 输（Darn） | **60 帧**（`data[1] > 60`）后回下注相，全程克里法莉晕倒 | `:1142-1168`、`:2166-2170` |
| 赢：跳舞 | **113 帧**（`data[1]` 从 8 涨到 >120） | `:1183-1195` |
| 赢：滴币 | 每 **8 帧** 一枚（`AddCoins(1)` + `SE_PIN`）；**按住 A → 2 帧** | `:1207-1218` |
| 赢：一次取完 | 按 START（且 fanfare 已结束）→ `AddCoins(payout)` | `:1199-1203` |
| 退出 | `SlotsTask_FadeOut`（`:2101-2115`）→ 还原 CB2 → `CleanSupSlotMachineState` | `:1248-1266` |

### 1.3 下注 / 转盘 / 停盘（`MainTask_SlotsGameLoop`，`:946-1051`）

- **case 0（下注相）**：`GetCoins() == 0` → `MainTask_NoCoinsGameOver`（`:954-957`）；
  `DPAD_DOWN` → `bet++` + `RemoveCoins(1)` + `SE_RS_SHOP`（`:958-966`）；
  `R_BUTTON` → `toAdd = 3 - bet`，币够则 `bet = 3`，否则 `bet += GetCoins(); SetCoins(0)`
  （`:967-984`）；`A` 且 `bet != 0` → 开转（`:985-988`）；`B` → 退出确认（`:989-992`）；
  `DPAD_RIGHT` → 帮助/COMBOS（`:993-996`）。
- **case 1**：下注动作的等待；`bet == 3 || GetCoins() == 0` → 直接开转，否则回 case 0
  （`:998-1006`）。
- **case 2**：`SetQLPlayedTheSlots()`（任务日志）、`CalcSlotBias()`、`StartReels()`、
  `currentReel = 0`、`SLOTTASK_CLEFAIRY_BOUNCE`（`:1007-1014`）。
- **case 3**：`A` → `StopCurrentReel(currentReel)` + `PressReelButton` + `SE_CONTEST_PLACE`
  （`:1018-1023`）。
- **case 4**：当前盘停稳 → `currentReel++`；三盘都停 → `CalcPayout()` → `bet = 0`
  → `PAYOUT_NONE` 走 `MainTask_DarnNoPayout`，否则 `PAYOUT_7` 记
  `GAME_STAT_SLOT_JACKPOTS` + `ResetMachineBias()` + `MainTask_WinHandlePayout`
  （`:1027-1048`）。

**没有"自动停盘"**：原作三台盘都要玩家自己按 A（case 3 等 `JOY_NEW(A_BUTTON)`），
只有"押满 3 枚 / 币用光"会**自动开转**（case 1 → case 2）。本端口照此：不按键就
一直转下去。

**本端口按键映射**：GBA 的 `R_BUTTON`（一次押满 3 枚）在 `GbButton` 里没有对应键
（枚举只有 A/B/Start/Select/方向），本端口用 **SELECT** 代；`START`（赢相一次取完）
照旧。这一条记在 §5 的缺口里。

### 1.4 结算与账本

- 赢：`MainTask_WinHandlePayout`（`:1170-1246`）
  - fanfare：`PAYOUT_ROCKET`/`PAYOUT_7` → `MUS_SLOTS_JACKPOT`（268），其余 →
    `MUS_SLOTS_WIN`（269）（`:1177-1180`，`IsFanfareTaskInactive()` 决定何时能取钱）
  - `SLOTTASK_ANIM_WIN` = 克里法莉跳舞 + `CreateTask(Task_FlashWinningLine, 3)`
    （`:2140-2145`），只闪 `winFlags` 为真的线（`:2390-2394`）
  - `SLOTTASK_END_ANIM_WIN` 把克里法莉放回 idle（`:2147-2164`）
- 代币账本走 **既有的 `game.coins`**：
  - `RemoveCoins`（`src/coins.c:36-44`）下注时扣
  - `AddCoins`（`:21-34`）封顶 `MAX_COINS = 9999`（`include/constants/coins.h:4`）；
    滴币阶段即使 `AddCoins` 因满包返回 FALSE，`payout` 也照减（`:1211-1215`）——本端口照抄
  - 退出时 YES 退还本局赌注（`:1120`）
- 币光：`MainTask_NoCoinsGameOver`（`:1053-1072`）：`gString_OutOfCoins` = "You've run
  out of COINS.\nGame over!"（`src/strings.c:980`），任意键离开。

---

## 2. 规则（纯函数 + 行号）

| 规则 | decomp | 本端口 |
|---|---|---|
| 三条 21 格转盘表 | `slot_machine.c:318-386` | `REEL_ICONS`（符号分布断言：reel 2 **没有樱桃**，reel 0 皮卡丘 5 个） |
| 七个符号 id | `:51-59` | `ICON_7/ROCKET/PIKACHU/PSYDUCK/CHERRIES/MAGNEMITE/SHELLDER` |
| 赔付表 | `:388-396` | `PAYOUT_TABLE = [0,2,6,8,15,100,300]` |
| 五条中奖线 + 最小赌注 | `:253-259` | `ROW_ATTRIBUTES = [[0,4,8,3],[0,3,6,2],[1,4,7,1],[2,5,8,2],[2,4,6,3]]`（索引 = `reel*3 + row`） |
| 可见 9 格 | `:1727-1741`（`reelPos+1..+3`，绕 21） | `visible_icons()` |
| 中奖判定 | `:1748-1757` | `calc_payout()`：col1 是樱桃 → col2 也是樱桃 ? `CHERRIES3`(6) : `CHERRIES2`(2)；否则三格同号 → `ReelIconToPayoutRank`；每条中奖线各加一次表值 |
| 属性表 | `:1638-1658` | `test_reel_icon_attribute()`（`PAYOUT_NONE` = "**不是**樱桃"：`icon ^ 4`） |
| 符号 → 赔付档 | `:1660-1678` | `reel_icon_to_payout_rank()` |
| 转盘步进 | `:1274-1302` | `Reel::step()`（3 帧一格、到 `destReelPos` 才停） |
| 下一格位置 | `:1333-1343` | `Reel::next_position()` |
| 第一盘带偏停盘 | `:1345-1408` | `stop_reel1()` |
| 第二盘 | `:1410-1455` | `stop_reel2()`（**无随机**，取第一个合格候选） |
| 第三盘 | `:1457-1493` | `stop_reel3()` |
| 两盘校验 | `:1495-1566` | `two_reel_bias_check()` |
| 一盘校验 | `:1568-1636` | `one_reel_bias_check()` |
| 偏置抽取 + 冷却 | `:1680-1705` | `calc_slot_bias()` + `Bias`（阈值表 `:261-316`） |
| 机器号抽取 | `field_specials.c:362-391` | `roll_machine_idx()` |

**赔付表原文**（`slot_machine.c:388-396`）：

```c
static const u16 sPayoutTable[] = {
    [PAYOUT_NONE]      =   0,
    [PAYOUT_CHERRIES2] =   2,
    [PAYOUT_CHERRIES3] =   6,
    [PAYOUT_MAGSHELL]  =   8,   // Magnemite / Shellder 三个
    [PAYOUT_PIKAPSY]   =  15,   // Pikachu / Psyduck 三个
    [PAYOUT_ROCKET]    = 100,
    [PAYOUT_7]         = 300
};
```

**读代码时踩到的三个原作性质（照抄，不"修"）**：

1. `CalcPayout` 的樱桃分支两处属性都查"是樱桃"（`:1748-1749` 传 1 和 2，
   而 `TestReelIconAttribute` 的 `case 1` 与 `case 2` 都返回 `icon == ICON_CHERRIES`），
   所以**第一列 + 第二列都是樱桃就赔 6，第三列是什么无所谓**。
2. `TwoReelBiasCheck` / `OneReelBiasCheck` 里 `icons[0..3]` 恒等于 **reel 0** 的列
   （`:1520`、`:1542`、`:1601`、`:1618`），与"哪台盘先停"无关。本端口照样这么读。
3. `TwoReelBiasCheck` 的 `case PAYOUT_CHERRIES3` 只在 `reel0id/reel1id` 含 2 时
   `return`，否则**穿透**到末尾的通用循环（`:1549-1565`）；`case 0` 的
   `icons[a] == icons[b]` 那套则是正常语义。
4. `StopReel1` 的 no-bias/reel-0 分支里 `destPos` 会取到负数（`nextPos - i + 1`，
   `:1357`），原作是无保护下标读（读到隔壁盘的表尾）；本端口改为**在本盘内绕回**，
   是唯一一处有意偏离，见 §5。

---

## 3. 本端口的实现

```rust
// crates/firered-app/src/slot_machine.rs
pub const REEL_ICONS: [[u8; 21]; 3];      // :318-386
pub const PAYOUT_TABLE: [u16; 7];         // :388-396
pub const ROW_ATTRIBUTES: [[u8; 4]; 5];   // :253-259
pub fn test_reel_icon_attribute(attr, icon) -> bool;      // :1638
pub fn reel_icon_to_payout_rank(icon) -> u8;              // :1660
pub fn visible_icons(pos: [i16;3]) -> [u8;9];             // :1727
pub fn calc_payout(bet: u8, icons: &[u8;9]) -> Evaluation;// :1712
pub struct Reel { pos, subpixel, spinning, dest }         // :98-117
impl Reel { pub fn step(&mut self) -> bool; pub fn next_position(&self) -> i16 }
pub fn stop_reel1/2/3(...) -> StopDecision;               // :1345/:1410/:1457
pub fn calc_slot_bias(idx, &Bias, &mut EncounterRng) -> Bias;   // :1680
pub fn roll_machine_idx(&mut EncounterRng) -> u8;         // field_specials.c:387
pub enum SlotsStage { Betting, Spinning, NoPayout, WinPayout, AskQuit, OutOfCoins, Help }
pub struct SlotMachine { … }   // 一个会话：bet / reels / stop_order / bias / payout …
impl SlotMachine {
    pub fn new(machine_idx: u8) -> Self;                  // :863-895
    pub fn update(&mut self, input, &mut SlotsHost) -> bool;  // :938-944，false = 退出
    pub fn draw(&self, fb, coins);
    pub fn visible(&self) -> [u8;9];
    pub fn lit_lines(&self) -> [bool;5];                  // :2344-2365
    pub fn winning_lines(&self) -> [bool;5];              // :2390-2394
    pub fn line_flash_level(&self) -> i32;                // :2410-2416
}
pub fn clefairy_pose(anim: Clefairy, frame: u32) -> (dx, dy, flat);  // :1932-1937
```

`SlotsHost { coins: &mut u32, rng: &mut EncounterRng, sfx: &mut SfxBus }` 就是原作
`GetCoins/AddCoins/RemoveCoins`、`Random()`、`PlaySE/PlayFanfare` 的那三样；这样
规则函数不碰 `FireRedGame`，测试可以直接喂种子和假币。

`game.rs` 侧的接线：

- 字段 `pub slots: Option<SlotMachine>`；`update` 在 field 逻辑**之前**拦下整帧
  （`CB2_RunSlotMachine` 占屏），`debug_state()["mode"] == "slots"`。
- 绘制：`draw` 在对话框之前铺满全屏（原作是独立 CB2，不是窗口）。
- 入场：sign 脚本 `…_EventScript_SlotMachine<数字>`（`is_slot_machine_script`）
  → 有 COIN CASE 则 `ChoiceAction::PlaySlots` + "A slot machine!\nWant to play?"，
  YES 时 `roll_machine_idx(&mut self.rng)` 抽号并开屏；`…UnusableSlotMachineN`
  与 `…SlotMachineNoCoinCase` 不匹配（继续走文本分支）。

**演出上的简化**（规则未简化）：原作的 `graphics/slot_machine/*`（BG 机器图、
七个符号的 16×16 精灵、数字精灵、克里法莉）本端口**没有导入**，用字段字体 +
色块画同样的信息：三列 16px 高、24px 间距的符号格（含副像素 8px 滑动与窗口裁剪）、
五条中奖线（各自配色，押到即亮、中奖按 `gSineTable[i] >> 5` 闪）、克里法莉四种
姿态（idle / 跳 / 舞 / 仰面）、COINS/PAYOUT/WAGER 三个计数器、COMBOS 表。

---

## 4. 测试映射（31 条）

`cargo test -p firered-app slot_machine`（30 条）+ 地图集成 1 条：

| 测试 | 钉住什么 | decomp |
|---|---|---|
| `the_reel_strips_match_the_roms_table` | 三条盘的**符号分布**（reel 2 无樱桃、reel 0 五个皮卡丘…） | `:318-386` |
| `the_payout_table_and_line_bets_match_the_rom` | 赔付表 0/2/6/8/15/100/300；五条线的最小赌注 3/2/1/2/3 | `:388-396`、`:253-259` |
| `the_resting_reels_at_zero_show_the_strips_second_through_fourth_icons` | 可见窗口 = `pos+1..+3` | `:1727-1741` |
| `the_wager_gates_which_lines_pay` | 1 枚只赔中行、2 枚加上下行、3 枚加两条对角线 | `:1745` |
| `a_three_of_a_kind_pays_its_table_value` | 三条同号按表赔，多线累加 | `:1750-1757` |
| `cherries_pay_on_the_first_two_columns_only` | 樱桃赔 2 / 升到 6，第三列无关（原作性质 1） | `:1748-1749` |
| `the_visible_rows_are_the_next_three_icons_on_each_strip` | 绕 21 的窗口 | `:1727-1741` |
| `the_icon_attribute_table_matches_testreeliconattribute` | 属性表（含 `PAYOUT_NONE` = 非樱桃、越界返回 false） | `:1638-1658` |
| `a_reel_advances_one_icon_every_three_frames` | 3 帧一格；无目标时永不停止 | `:1280-1300` |
| `a_stopped_reel_keeps_turning_until_its_destination_lands` | 停盘后走到 `destReelPos` 才停 | `:1294-1298` |
| `next_reel_position_accounts_for_a_mid_icon_stop` | `GetNextReelPosition`（副像素非 0 时 −1，0 绕到 20） | `:1333-1343` |
| `the_first_stop_lands_within_five_icons_of_the_next_one` | 7 个偏置 × 3 个盘，位移都在 0..=4 格 | `:1395-1405` |
| `a_reel_zero_stop_with_no_bias_never_shows_a_cherry_in_the_window` | no-bias 的第一盘**不落樱桃** | `:1353-1369` |
| `the_bias_shifts_the_first_stop_towards_its_icon` | 7 偏置下 reel 1 显著更容易开 7 | `:1373-1393` |
| `the_second_and_third_stops_take_the_first_valid_candidate` | 2/3 盘无 RNG（同输入同输出） | `:1426-1449`、`:1468-1488` |
| `the_second_and_third_stops_also_land_within_five_icons` | 同上，位移 0..=4 | `:1437-1444`、`:1480-1486` |
| `the_second_stop_checks_what_the_first_one_left_showing` | 第二盘的目标依赖**第一盘落点** | `:1503-1513` |
| `the_third_stop_reads_the_settled_reels` | 第三盘依赖另两盘落点 + 自己相位 | `:1575-1588` |
| `a_finished_spin_is_scored_by_calc_payout` | 端到端：定盘 → `calc_payout` = 火箭三连 100 + 两条樱桃 2 | `:1712-1764` |
| `the_machine_id_roll_follows_the_roms_weighting` | 机器号权重 0×11 / 5×1 | `field_specials.c:362-391` |
| `the_bias_roll_picks_a_class_from_the_machines_table` | 偏置从机器自己的阈值表抽（可能抽到 7）；机器 5 比机器 0 少"空手" | `:1680-1705`、`:261-316` |
| `the_seven_cooldown_re_arms_on_a_no_bonus_spin` | 冷却 70% 续期、火箭以上不动 | `:1690-1702` |
| `the_bias_table_has_one_row_per_machine_index` | 6 台机器、阈值递增、7 槽是冷却掷骰的阈值 | `:261-316` |
| `a_one_coin_wager_leaves_the_ledger_and_a_full_one_starts_the_spin` | DOWN 扣 1 枚；R(SELECT) 加满 3 枚后**立即开转** | `:958-1006` |
| `the_wager_comes_back_when_the_player_quits` | 退出 YES 退还赌注；NO 留在下注相 | `:1117-1134` |
| `with_no_coins_left_the_machine_says_game_over` | 0 币 → Game over，任意键离开 | `:953-957`、`:1067-1069` |
| `the_r_shortcut_takes_what_is_left_when_the_case_cannot_cover_it` | 币不够时全押 | `:975-979` |
| `a_seeded_spin_pays_the_table_value_and_leaves_the_ledger_right` | **给定种子 0x5EED + 停盘顺序 0/1/2（第 20/40/60 帧）**：每条目标位移 0..=4、结算 = `calc_payout`、账本 = 37 + 赔付、fanfare 分类、滴币帧数下限，并**钉死金值**（三盘停在 `11/7/0`，赔 **4**） | 全链路 |
| `a_losing_spin_holds_the_darn_screen_for_sixty_frames` | 输相 60 帧 + 克里法莉晕倒 | `:1142-1168` |
| `the_lever_hands_the_screen_back_at_the_end` | 退出时 `update` 返回 false | `:1248-1266` |
| `game::tests::game_corner_slot_machine`（地图集成） | sign 入场（无 COIN CASE 被拒 / NO 不玩 / YES 开屏）、mode 变 `slots`、屏上**玩家不能走**、下注扣币、停三盘后按 `CalcPayout` 结算、B→YES 退注并把屏幕还给野外 | 全链路 |

"撤销实现会 FAIL"：`a_seeded_spin_...` 的 `GOLDEN_5EED`（停盘位置 + 赔付额 + 账本）
与 `the_bias_shift...`（偏置必须显著提高 7 的比例）、`the_wager_gates_which_lines_pay`
（1 枚时上下行/对角线不赔）任一条被改回旧/错实现都会红。

---

## 5. 仍未做（缺口）

1. **原作美术**：`graphics/slot_machine/{firered,leafgreen}/*`（BG 图、符号精灵、
   数字精灵、克里法莉、button_pressed）没导入，符号/线/克里法莉都是字体+色块近似；
   COMBOS 窗是文本表而非原图（`SlotsTask_ShowHelp` 的 BG1 推入动画也没做）。
2. **按键**：`R_BUTTON`（一次押满 3 枚）端口无对应键，用 SELECT 代；
   原作 `START` 一次取完已照做。
3. **入场演出**：`dofieldeffect FLDEFF_SMILEY_FACE_ICON`（笑脸图标）未做；
   `CB2_InitSlotMachine` / `SlotsTask_GraphicsInit` 的 16 帧淡入、`SlotsTask_FadeOut`
   的 16 帧淡出未做（端口是瞬间进出）。
4. **任务日志**：`SetQLPlayedTheSlots()`（`quest_log.c`）未接（端口无 QL）。
5. **统计**：`GAME_STAT_SLOT_JACKPOTS`（`:1040-1041`）只在会话内计数
   （`SlotMachine::jackpots`），不入存档（端口没有 game stats 表）。
6. **音效**：`SE_PIN`/`SE_CONTEST_PLACE`/`SE_RS_SHOP`/`MUS_SLOTS_*` 只入
   `SfxBus` 事件流（端口无音频后端，与既有各屏一致）。
7. **唯一有意偏离**：`StopReel1` 的 no-bias/reel-0 分支里原作会**负下标读**
   `sReelIconAnimByReelAndPos[reel][nextPos - i + 1]`（`src/slot_machine.c:1357-1361`，
   `nextPos < i - 1` 时），读到的是隔壁盘的表尾；本端口在本盘内绕回（`rem_euclid`）。
   影响面：只有 `machineBias == 0 && whichReel == 0` 时候选集的边界。
8. **按钮按下像素**：`SetReelButtonPressed`/`ReleaseReelButtons`（`:2492-2521`）
   的 BG tile 切换，本端口记录了 `pressed`（8 帧）但没有对应的按钮贴图可切。

---

## 6. 电池与数目

| | 结果 |
|---|---|
| `cargo test -p firered-app` | **762 passed / 0 failed**（731 + 31） |
| `cargo test -p firered-data` | **208 passed / 0 failed** |
| `cargo test -p firered-app --features audio` | **767 passed / 0 failed** |
| `scripts/content_regression.py --output /tmp/m525-content` | **13/13 pass** |
| `scripts/playthrough_frlg.py --output /tmp/m525-play` | **m01–m05 全到** |
| `scripts/visual_oracle.py --output /tmp/m525-vo` | **18 场景全 pass**（17 个 0px + `summary_flip` 26px = 0.0677%，与本刀之前逐像素相同 → **无漂移**），校准 **3/3**（注入 64px 被抓到） |

截图（`docs/regression-m525/`，脚本同目录 `shots.py`，即 `/tmp/m525_slots_shots.py` 的副本）：

| 文件 | 内容 |
|---|---|
| `slots-1-betting.png` | 走进机器后：三盘静置、COINS 0060、WAGER 0、五条线全暗 |
| `slots-2-spinning.png` | 押满 3 枚开转：五条线全亮、三条线画出、盘在滑 |
| `slots-3-settle.png` | 三盘停稳结算：中奖线闪、PAYOUT 015 正在滴 |
| `slots-4-combos.png` | 下注相按 RIGHT：COMBOS 赔付表（300/100/15/8/6/2） |

---

## 7. 提交列表（本刀）

| 提交 | 内容 |
|---|---|
| `6fa17e9` | 第一块：纯规则（转盘表 / 赔付表 / 中奖判定 / 带偏停盘）+ 23 条测试 |
| `ce0bcde` | 第二块：流程与入场（下注 / 转盘 / 停盘 / 结算 / 退出）+ sfx 常量 + 8 条测试 |
| `63e3693` | 第三块：屏幕绘制 + 截图证据（本目录） |
| `b2424f0` | 收尾：文档（本文件 + PROGRESS + FIDELITY_AUDIT） |
| `503c4d3` | 补：停盘键按下的盘下标记（`SetReelButtonPressed`） |
