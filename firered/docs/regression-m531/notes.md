# M531 — 卡住台词的两个小系统：屋顶售货机 + 口渴女孩（外加性别分支与赌徒币满）

M530 的 notes §7 把"第二条台词还剩约 30 条"归因到几个**没做的小系统**。这轮把
其中能做的做掉，并让它解锁的台词落进 `story_text.rs`：**台词表 91 → 105 行**
（`scripts/verify_story_text.py` 逐字节校验 **0 diff**、注错校准 **3/3**）。

## 一、自动售货机（`CeladonCity_DepartmentStore_Roof/scripts.inc:200-283`）

- **菜单**：`multichoice 12, 0, MULTICHOICE_CELADON_VENDING_MACHINE, FALSE`
  （scripts.inc:209）→ `sMultichoiceList_CeladonVendingMachine`
  （**src/script_menu.c:162-167**）三行 + `gOtherText_Exit`，行文本是
  `gText_FreshWater_200` / `gText_SodaPop_300` / `gText_Lemonade_350`
  （**src/strings.c:422-424**，`{CLEAR_TO 0x57}` + 小字号价格）。
- **价格与流程**：FRESH WATER **¥200**、SODA POP **¥300**、LEMONADE **¥350**
  （scripts.inc:222-236 的 `setvar VAR_TEMP_0, ITEM_x` + `checkmoney`）；
  `…_TryBuyDrink`（:246-258）依次 `checkmoney` → `checkitemspace` →
  `removemoney` → `updatemoneybox` → `playse SE_VEND` → `msgbox 罐子出现` →
  `additem`；EXIT / 取消走 `VAR_RESULT` 127，`copyvar VAR_TEMP_1, VAR_RESULT`
  之后 `msgbox …_Text_NotThirsty`（:210-216）。
- **端口**（`crates/firered-app/src/game.rs`）：
  - 新 `VendingMachine`（`CounterStage::Greeting/Choose/Result` +
    `MultichoiceMenu::new(12, 0, …)`，复用 M525 的 prize/coin 计数器那套多选与
    钱箱绘制；钱箱是 `showmoneybox 0, 0`，整段访问都在，`hidemoneybox` 才收）。
  - 买下后回到列表（`…_ChooseNewDrink`，:262-266）：端口把 stage 退回
    `Greeting`，罐子那句一关又开出列表。
  - `SE_VEND` 是本轮新加的音效常量（**include/constants/songs.h:103** =
    id 99 `se_vend`；M510 的表里本来就有这条，只是端口没登记）。
  - 台词走**子脚本键**：`…_BuyFreshWater` / `…_BuySodaPop` / `…_BuyLemonade`
    各自只带一条分行（`VAR_TEMP_1` 存菜单选择，与 decomp 的 `copyvar` 同义），
    `…_TryBuyDrink` 带钱不够那条（`checkmoney` 的 `VAR_RESULT`），
    `…_VendingMachine` 带 EXIT 那条。
  - `…_Text_DrinkCanPoppedOut` 里有 decomp 自己的 `{STR_VAR_1}` 占位
    （`bufferitemname STR_VAR_1, VAR_TEMP_0`）：新加的
    `FireRedGame::say_branch_line_buffers` 在取表时把缓冲名填进去。

## 二、口渴的女孩（`CeladonCity_DepartmentStore_Roof/scripts.inc:3-190`）

- `CheckPlayerHasDrinks`（:15-37）把玩家身上的饮料打包进 **VAR_TEMP_1**：
  FRESH WATER 1、SODA POP 2、LEMONADE 4；`VAR_TEMP_1 == 0` 只说
  `…_Text_ImThirstyIWantDrink`（:13）。
- 有饮料时问一句 `MSGBOX_YESNO`（`…_Text_ImThirstyGiveHerDrink`，:39-41），
  YES 之后是 **"Give her which drink?"**（:43-44）加**按持有组合**不同的
  multichoice（`MULTICHOICE_THIRSTY_GIRL_*` 七种，**src/script_menu.c:211-248**，
  每张表都是"持有的饮料 + EXIT"）。
- 每种饮料换一张 TM：FRESH WATER → **TM16**、SODA POP → **TM20**、
  LEMONADE → **TM33**（:105-135），每张只给一次：下次再给同一种，
  `goto_if_set FLAG_GOT_TM*_FROM_THIRSTY_GIRL, …_NotThirstyAfterAll`
  让她改口（:105-127）。
- **端口**：新 `ThirstyGirl`（`drinks` 列表 + `MultichoiceMenu::new(0, 0, …)`
  的行与之对应；EXIT/取消就是 `…_DontGiveDrink`——**一句话都不说**，所以端口
  在这条路上把对话框直接清掉）。YES/NO 用新的
  `ChoiceAction::ThirstyGirlAsk`；领奖的那段（`Yay!…` + "收到 TMxx" + TM 说明）
  照 decomp 的三条消息合并成一段对话，并放 `MUS_LEVEL_UP` 的 fanfare。
- 台词同样走**子脚本键**：`…_ThirstyGirl`（没饮料那句）、
  `…_GiveFreshWater` / `…_GiveSodaPop` / `…_GiveLemonade`（改口那句）。

## 三、顺带做掉的两小块

1. **赌徒的币满**（`CeladonCity_GameCorner/scripts.inc:12-13、53-54、77-78`）：
   三个赌徒的 `checkcoins VAR_TEMP_1` + `goto_if_ge VAR_TEMP_1,
   (MAX_COINS + 1) - <币数>, …_*NoRoomForCoins`。端口把金币数写进 VAR_TEMP_1
   再查那条分行，三行文本分别是 "You don't need my COINS!" / "You have lots of
   COINS!" / "You've got plenty of your own COINS!"。行按 decomp 的
   `…_*NoRoomForCoins` 标签登记（与"已给过"那三行同脚本但条件不冲突）。
2. **`checkplayergender` 的分支**（新增 `Cond::PlayerMale`，取值
   `!FireRedGame::player_female`，端口的开场不会问性别所以恒为男）：
   - `PokemonTower_1F_EventScript_Woman2`（**PokemonTower_1F/scripts.inc:21-33**）：
     资产里带的是 "…heart, **girl**."，男性分支是 "…heart, **son**."——端口原来
     一直念错，本轮修掉。
   - `SSAnne_1F_Room6_EventScript_Woman`（**SSAnne_1F_Room6/scripts.inc:4-28**）：
     问句是 `Text_TakeAShortRest`（资产里那条），YES 走
     `EventScript_OutOfCenterPartyHeal` + "everyone is refreshed"，
     NO 时 `checkplayergender` → 男性 "You look like my little **brother**…"。
     端口补上了这条休息台（原来只有一句静态台词）。

## 四、测试（app 804 → 809）

| 测试 | 断言 |
|---|---|
| `rooftop_vending_machine_sells_the_three_cans` | 机器自述句 → 列表（FRESH WATER 在首行）→ 买 ¥200 的水（`SE_VEND`、`VAR_TEMP_1` = 0、罐子那句）→ 回到列表 → 买 ¥350 的柠檬水 → EXIT 出 "Not thirsty!"（`VAR_TEMP_1` = 127）→ `hidemoneybox` |
| `rooftop_vending_machine_refuses_a_short_wallet` | ¥150 时 `…_Text_NotEnoughMoney`，钱与背包都不动 |
| `thirsty_girl_trades_drinks_for_tms` | 没饮料只说渴 → 有 FRESH WATER 时问句与"只有这一行的列表" → 换来 TM16（收到 TM16 + LIGHT SCREEN）→ 再给一次改口 → SODA POP/LEMONADE 两行按持有列出，柠檬水换 TM33（REFLECT） |
| `game_corner_gamblers_refuse_a_full_coin_case` | 9,995 币时三个赌徒各说各的"币满了"句，币数不变、旗标不置 |
| `gender_branches_pick_the_male_lines` | 宝可梦塔念 "son."；圣安奴号房间 NO 念 "little brother…" 且不回血，YES 回满血并说 refreshed |
| `the_used_ids_match_the_table`（data） | 新增的 `SE_VEND` = 99 对表（`se_vend`） |

## 五、证据

```text
cargo test -p firered-data -p firered-app
  → app 809 passed（M530 804 + 5）/ data 213 passed
cargo test -p firered-app --features audio
  → app 817 passed（809 + 8 条 audio 单测）
python3 scripts/verify_story_text.py              → 105 行 0 diff
python3 scripts/verify_story_text.py --calibrate  → 3/3 injected faults detected
python3 scripts/content_regression.py --output /tmp/m531-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m531-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m531-vo           → 18 场景 pass、校准 3/3
```

## 六、没能验证的部分（如实说明）

- **售货机的 `checkitemspace`**：端口背包没有容量模型，`…_NoMoreRoomForStuff`
  与女孩子的 `…_DontHaveSpaceForThis` 两支永远走不到（测试也没覆盖）。
- **女孩子的 multichoice 组合表**：decomp 为 7 种持有组合各写了一张表；端口用
  一张"持有的饮料 + EXIT"动态表，**行的顺序与每张表一致**（水 / 汽水 / 柠檬水），
  但没有逐表比对；光标初值都是第一行。
- **`MUS_LEVEL_UP` 的 fanfare**：端口只记事件、`audio` feature 才出声（与 M529
  的叫声同一限制），本轮没做 fanfare 的优先级/等待语义（decomp 是
  `playfanfare` + `waitfanfare`）。
- **性别分支只登记男性那侧**：端口只有男主角（`player_female == false`），
  "girl / sister" 那些女性专用行没有进表。

## 七、仍卡住的台词与原因（下一刀候选）

| 系统 | 卡在哪 | 涉及的第二台词 |
|---|---|---|
| **训练家粉丝俱乐部**（`SaffronCity_PokemonTrainerFanClub`） | 需要 `VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB` 的三态、8 个成员的粉丝标记与位置表、`special Script_TryLoseFansFromPlayTime` 的游玩时间衰减 | 16 条（4 个"还没当冠军" + 8 个"是你的粉丝/只剩你一个" + 4 个"不再是粉丝"） |
| **树果粉末男**（`CeruleanCity_House5`） | 需要 Berry Powder 系统（`FLAG_SYS_GOT_BERRY_POUCH` 已可由树果袋代替，但 `DisplayBerryPowderVendorMenu` 的 12 项兑换表与粉量计数没有） | 3 条（`…_Text_HaveYouBroughtBerryPowder` 等） |
| **Route 12 钓鱼屋的巨鲤记录牌** | 需要"体型记录"（端口没有个体体型） | 2 条（`MostGiganticMagikarpXInches` 等） |
| 道馆雕像 / 奖品兑换员的"没有硬币盒" | 已被端口专门实现**遮蔽**（文本相同） | 8 + 3 条（登记即可，无行为） |
| 背包容量类 | 端口无容量模型 | 约 8 条（`DontHaveRoomForThis`、`MakeSpaceForThis` 一族） |
