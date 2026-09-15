# M530 — 枯叶市粉丝俱乐部（剧情/世界线）+ 分支台词表 80 → 91 行

这轮按优先级打两块：先补**枯叶市宝可梦粉丝俱乐部**（原作里唯一给自行车券的
剧情点，端口原来只是"对话即发券"），再把 M521/M522 留下的"第二条台词"续一批
（`text_fallback` 里按旗标改词的那批）。台词表从 M522 收尾的 80 行加到 **91 行**，
`scripts/verify_story_text.py` 逐字节校验 **0 diff**、注错校准 **3/3**。

## 一、粉丝俱乐部（`data/maps/VermilionCity_PokemonFanClub/scripts.inc:1-119`）

四条独立的线，逐条对脚本行号：

1. **会长**（`:7-35`）：`goto_if_set FLAG_GOT_BIKE_VOUCHER` → `AlreadyHeardStory`
   （`:17-20`，`…_Text_DidntComeToSeeAboutMonsAgain`）；否则
   `msgbox …_Text_DidYouComeToHearAboutMyMons, MSGBOX_YESNO`，YES →
   `ChairmanStory`（`:22-30`：`…_Text_ChairmansStory` → `checkitemspace` →
   `setflag FLAG_GOT_BIKE_VOUCHER` → `giveitem_msg` → `…_Text_ExplainBikeVoucher`），
   NO → `…_Text_ComeBackToHearStory`。没有 `goto_if_eq VAR_RESULT, YES` 这一行的
   YES 分支在脚本里是**直落**（`:13-15` 的 NO 先 return）。
   - 端口：`game.rs` 的会长 handler 从"对话即发券"改成
     `Dialogue::with_choice` + 新的 `ChoiceAction::FanClubChairman`，答复落在
     `fan_club_chairman_answer`（YES：发券 + `got_bike_voucher` + notice +
     故事三段的合并对话框；NO：`ComeBackToHearStory`）。
   - 重访分支：`say_branch_line` 走台词表的 `DidntComeToSeeAboutMonsAgain`
     （M522 起 NPC 通用分支查找已接，只要 handler 不提前 return 就生效）。
   - `checkitemspace ITEM_BIKE_VOUCHER`（`:24-25`）与 `…_Text_MakeRoomForThis`
     （`:32-35`）**不可达**：端口背包没有容量模型（与 M522 的 Oak 助手同一处理）。

2. **女 / 胖男互看**（`:51-91`）：`.set SPOKE_TO_WOMAN_LAST, FLAG_TEMP_2`
   / `.set SPOKE_TO_FAT_MAN_LAST, FLAG_TEMP_3`（`:1-2`）。
   - **语义要点**（本轮实测确认，容易写错）：台词只在**对方说完而自己还没回应**
     时换词；说完换词的那次会 `clearflag` 掉对方的标记，**不设自己的**。所以
     "女 → 胖男（换词）→ 胖男（换回自己的）→ 女（换词）"才是完整一轮。
   - 端口用变量层存这两个**临时旗标**：`self.vars.set("FLAG_TEMP_2", …)`。
     这是本刀第零块（`crates/firered-data/src/vars.rs` 的 `is_temp` 加
     `FLAG_TEMP_` 前缀）的依据——`ClearTempFieldEventData`
     （**src/event_data.c:49-56**）同时 memset flags 的 temp 段与 vars 的 temp 段，
     端口每次 `enter_map` 调 `vars.clear_temp()`，于是"出房间再回来就复位"
     与原作一致。

3. **皮卡丘 / 海豹**（`:93-111`）：`waitse` → `playmoncry SPECIES_PIKACHU|SEEL,
   CRY_MODE_NORMAL` → 各自文本。端口在 NPC 分支里调
   `self.sfx.cry(species, CryMode::Normal, 0)`（M529 的接线），再出资产台词。

4. **WorkerF**（`:37-49`）：`goto_if_set FLAG_SYS_GAME_CLEAR` →
   `…_Text_ChairmanReallyAdoresHisMons`。端口用 `national_dex_ready` 作
   "通關"标记（M522 起就有的约定），行在台词表里，本轮未动。

**澄清用户举例的 `ScriptGetFavoriteMonMetaInfo`**：这个 special 在 FRLG 的
反编译里**不存在**（`grep -rn "ScriptGetFavoriteMonMetaInfo"` 全库 0 命中；
它是 Emerald 的 `src/pokemon.c` 那套"记住玩家先头宝可梦"）。FRLG 的会长讲的是
**固定**的 RAPIDASH / FEAROW（`…_Text_ChairmansStory`、`…_Text_ExplainBikeVoucher`），
端口照 FRLG 的文本与分支实现。

## 二、分支台词表（`crates/firered-data/src/story_text.rs` 80 → 91 行）

本轮加 11 行，全部 `scripts/verify_story_text.py` 逐字节校验：

| 脚本 | 条件（端口侧） | decomp 分支 / 文本标签 |
|---|---|---|
| `VermilionCity_PokemonFanClub_EventScript_Woman` | `VarEq("FLAG_TEMP_3", 1)` | `SPOKE_TO_FAT_MAN_LAST` → `…_Text_SeelFarMoreAttractive` |
| `VermilionCity_PokemonFanClub_EventScript_FatMan` | `VarEq("FLAG_TEMP_2", 1)` | `SPOKE_TO_WOMAN_LAST` → `…_Text_PikachuTwiceAsCute` |
| `CeladonCity_GameCorner_EventScript_Fisher` | `FlagSet("got_10_coins_from_gambler")` | `FLAG_GOT_10_COINS_FROM_GAMBLER` → `…_Text_WinsComeAndGo` |
| `CeladonCity_GameCorner_EventScript_Scientist` | `FlagSet("got_20_coins_from_gambler")` | `FLAG_GOT_20_COINS_FROM_GAMBLER` → `…_Text_NeedMoreCoinsForMonIWant` |
| `CeladonCity_GameCorner_EventScript_Gentleman` | `FlagSet("got_20_coins_from_gambler_2")` | `FLAG_GOT_20_COINS_FROM_GAMBLER_2` → `…_Text_WatchReelsClosely` |
| `SaffronCity_MrPsychicsHouse_EventScript_MrPsychic` | `FlagSet("got_tm29")` | `FLAG_GOT_TM29_FROM_MR_PSYCHIC` → `…_Text_ExplainTM29` |
| `SilphCo_7F_EventScript_LaprasGuy` | `FlagSet("lapras_given")` | `FLAG_GOT_LAPRAS_FROM_SILPH` → `…_Text_RocketBossWentToBoardroom` |
| `ViridianCity_EventScript_TutorialOldMan` | `VarEq("VAR_RESULT", 1)` | 徽章后的问句 YES → `…_Text_MyGrandsonOnTheShow` |
| 同上 | `VarEq("VAR_RESULT", 2)` | 同上的 NO → `…_Text_TooBusyForTeachyTV` |
| 同上 | `TrainerDefeated("LEADER_BROCK")` | `FLAG_BADGE01_GET` → `…_Text_HowsTeachyTVHelping`（问句本身） |
| `Route25_SeaCottage_EventScript_Computer` | `FlagSet("got_ss_ticket")` | `RETURN_AFTER_SS_TICKET` → `…_Text_BillsFavoriteMonList` |

校验器这轮加了一处机制：**`EXTRA_TEXT_LABELS`**——电视爷爷的三行都挂在同一个
NPC 脚本上，但问句与两个回答在兄弟标签（`…_AskIfTeachyTVHelpful` /
`…_TeachyTVNotHelpful`）里，"沿一条分支走"找不到它们；那份名单把这三个文本
标签直接列给校验器，**仍然逐字节比对**（只放宽"从哪找"，不放宽"比什么"）。

## 三、引擎侧改动（`crates/firered-app/src/game.rs`）

- **会长**：新 `ChoiceAction::FanClubChairman` + `fan_club_chairman_answer`
  （YES 走故事 + 发券，NO 走 `ComeBackToHearStory`）；重访交给 `say_branch_line`。
- **两个会众**：`FLAG_TEMP_2/3` 的置/清，换词行从台词表取。
- **皮卡丘 / 海豹**：`playmoncry` → 事件总线（物种名 + `CRY_MODE_NORMAL`）。
- **赌徒**：新 `GAMBLERS` 表（脚本 / 币数 / 旗标）+ handler——没有 COIN CASE 时
  说 `…_Text_DontHaveCoinCase`，否则 `addcoins` + 收到币的提示；
  币满（`checkcoins` → `DontNeedMyCoins` 等）**没做**（端口没有"币满"状态）。
- **Mr. Psychic**：TM29 + `got_tm29`。注意**资产 `objects[].item` 就是脚本的
  `giveitem`**，通用"地上道具"分支会先接走，所以把他加进那份排除表（和
  台长/Mr. Fuji/茶女一样）。
- **电视爷爷**：`goto_if_set FLAG_BADGE01_GET` 在脚本最前，所以拿到灰色徽章后
  他只问 TEACHY TV——端口原来不管徽章都走教程线，本轮补上（问句 + 两个回答
  复用 `ChoiceAction::StoryQuestion` 的 `VAR_RESULT` 机制）。
- **BILL 的电脑**：回到小屋（`got_ss_ticket`）以后，电脑给的是
  `BILL's favorite POKéMON list!`（`:97-105`）；端口原来错用了 BILL 自己的
  "来我的电脑看宝可梦"那句。
- **拉普拉斯员工**：重访改走台词表（原来读资产第一条）。

## 四、测试

- app **797 → 804**（+7）：`fan_club_chairman_asks_then_hands_over_the_voucher`
  （YES/NO 两路、重访分支行、`{PLAYER}` 展开）、
  `fan_club_regulars_trade_barbs_once_each`（一轮互看 + `FLAG_TEMP_*` 的置/清 +
  `enter_map` 复位）、`fan_club_mon_greet_with_a_cry`（事件总线里 `PIKACHU`/`SEEL`
  + `cry_mode == "normal"`）、`game_corner_gamblers_pay_once_each`
  （无 COIN CASE 不给 / 10+20+20 / 只给一次）、
  `mr_psychic_hands_over_tm29_once`、`viridian_teachy_tv_man_asks_after_the_badge`、
  `bills_pc_opens_the_favorite_mon_list`。
- 既有的 `bike_voucher_to_mach_bike` 跟着会长改成 YES/NO（原来一次 A 就发券）。
- data **213 不变**（vars.rs 的 `FLAG_TEMP_*` 断言与 3 行新台词都有测试覆盖）。

## 五、证据

```text
cargo test -p firered-data -p firered-app
  → app 804 passed（M529 797 + 7）/ data 213 passed
cargo test -p firered-app --features audio   → app 812 passed（804 + 8 条 audio 单测）
python3 scripts/verify_story_text.py              → 91 行 0 diff
python3 scripts/verify_story_text.py --calibrate  → 3/3 injected faults detected
python3 scripts/content_regression.py --output /tmp/m530-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m530-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m530-vo           → 18 场景 pass、校准 3/3
                                                                    （最差仍是 summary_flip 26px = 0.0677%，无漂移）
```

## 六、没能验证的部分（如实说明）

- **自行车券的 `checkitemspace` 分支**：端口背包无容量模型，`MakeRoomForThis`
  这一支永远走不到（测试只覆盖 YES / NO / 重访三条）。
- **赌徒的币满**：`checkcoins` 的三条"币满了"文本没接（`MAX_COINS` = 9999）。
- **`MSGBOX_YESNO` 的取值差异**：decomp 里 YES = 1 / NO = 0，端口内部约定
  1 = YES / 2 = NO（`story_text.rs` 注明的既有口径），台词表的 `VAR_RESULT` 行
  都按端口口径写。
- 粉丝俱乐部的**移动**（`applymovement … FaceOriginalDirection`、`waitmovement`）
  没做：端口 NPC 面向由交互本身决定，原作的"说完转回去"看不到。

## 七、缺口 / 未做（下一刀候选）

1. **台词表里仍缺的第二台词**基本都卡在**缺系统**上（约 30 条）：
   - 百货楼顶：售货机（3 种饮料 ¥200 + 多选菜单）与口渴女孩
     （TMs 16/20/33 三份回礼 + 7 种组合的多选）——需要 3–4 项 multichoice UI；
   - 玉虹游戏中心赌徒的**币满**行（需要 MAX_COINS 检查）；
   - Route 12 钓鱼屋的**巨鲤记录牌**（需要体型记录系统）；
   - **训练家粉丝俱乐部**（16 条：需要 `VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_
     TRAINER_FAN_CLUB` 的粉丝计数 + 8 个成员的位置/时间衰减 + `special
     Script_TryLoseFansFromPlayTime`）；
   - 树果粉末男（需要粉末系统）、各处的**性别问答**（端口只有男主角，
     没有 `checkplayergender`）。
2. **TradeCenter 的 2 条联机坐标触发器**：联机地图，端口范围外（保持"未做"）。
3. 会长的 `FLAG_SYS_GAME_CLEAR` 仍按端口的 `national_dex_ready` 近似。
