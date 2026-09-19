# M769 — 四岛育婴屋（男/女两台柜台）回语料：蛋要自己去拿，取回要选槽

M768 把 5 号道路的单槽柜台交给语料之后，四岛这台双槽的还走手写。这一轮把它的两组脚本
（`FourIsland_EventScript_DaycareMan` / `FourIsland_PokemonDayCare_EventScript_DaycareWoman`）
一起落地，顺带修正一个语义偏差：**蛋不再直接进队伍**。

## 一、原作执行层（照抄用）

- **蛋在柜台里等**：`TryProduceOrHatchEgg`（src/daycare.c:1138-1154）掷中之后调
  `TriggerPendingDaycareEgg`（:721-763）——蛋只是被"记下"（`offspringPersonality != 0` +
  `FLAG_PENDING_DAYCARE_EGG`），**不碰队伍**；检查也在掷骰前
  （`offspringPersonality == 0` 才继续掷）。`GiveEggFromDaycare`（:1133-1136 →
  `_GiveEggFromDaycare` :1063-1085）才是交给队伍的那一步，`RejectEggFromDayCare`
  （:982-985）把它丢掉；两者都走 `RemoveEggFromDayCare`（:976-980：标记清零 + 孵化计数清零）。
- **男的脚本**（data/maps/FourIsland/scripts.inc:70-113）：`GetDaycareMonNicknames` +
  `GetDaycareState` 分叉 —— 蛋在等：`DayCare_Text_DoYouWantEgg` 问两遍，YES 走
  `CalculatePlayerPartyCount` 的房间检查、`received the EGG` 的 fanfare、`GiveEggFromDaycare`；
  NO 则 `RejectEggFromDayCare`。有两个在托：念 `DayCare_Text_YourMonsAreDoingFine`，再
  `SetDaycareCompatibilityString` + `ShowFieldMessageStringVar4` 念相性那句。
- **相性那句**由分数选（`SetDaycareCompatibilityString`，:1338-1355）：70/50/20/0 →
  `GetAlongVeryWell` / `GetAlong` / `DontLikeOther` / `PlayOther` 四选一进 `gStringVar4`。
- **女的脚本**（data/maps/FourIsland_PokemonDayCare/scripts.inc:4-…）：一个在托 → 报等级、
  问要不要再托一只、问要不要取回；两个在托 → 报两只的等级、问取回；取回先过
  `ShowDaycareLevelMenu` 选槽（:1531-1549：tile (12,1) 的 17x5 窗，两行 mon + EXIT，
  A 给槽号、EXIT 与 B 给 `DAYCARE_EXITED_LEVEL_MENU`=2），再 `GetDaycareCost` 报
  `100 + 100 × 等级`，钱够才 `TakePokemonFromDaycare` + `SubtractMoneyFromVar0x8005`；
  取走第一槽时 `ShiftDaycareSlots`（:461-470）把第二只挪下来，于是接着问"另一只也带回去吗"。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 蛋的产生 | 掷中就直接 `party.push(egg)` + 弹 notice（注释里自己承认是骨架） | `daycare_egg: Option<Mon>` 存着 + `set_flag FLAG_PENDING_DAYCARE_EGG`；队伍不动 |
| 存档 | — | `SaveState.daycare_egg`（serde default，老档兼容） |
| 男柜台 | 无（手写 `daycare_interact`） | 语料脚本 + 6 个 special：`GetDaycareMonNicknames`、`GetDaycareState`、`GiveEggFromDaycare`、`RejectEggFromDayCare`、`SetDaycareCompatibilityString`、`ShowFieldMessageStringVar4` |
| 女柜台 | 同上 | 语料脚本 + 6 个 special：`GetDaycareCost`、`GetNumLevelsGainedFromDaycare`、`StoreSelectedPokemonInDaycare`、`TakePokemonFromDaycare`（含移槽）、`GetDaycareState`（共用）、`ShowDaycareLevelMenu` |
| 等级菜单 | 无 | 新 overlay `ScriptOverlay::DaycareLevel`：17x5 窗在 (12,1)，两行"昵称 + LvN"（N 是步数折算后的等级）+ EXIT 行，A/B 的答案进 VAR_RESULT |
| 常量表 | — | `token_value` 补 `DAYCARE_NO_MONS/EGG_WAITING/ONE_MON/TWO_MONS/LEVEL_MENU_EXIT/EXITED_LEVEL_MENU`——脚本的 `goto_if_eq VAR_RESULT, DAYCARE_*` 此前全都读成 0（这一条是这轮第一版代码"跑不通"的真因） |
| 抽取器 | — | `SPECIALS` +12，重生成：两台柜台从 `runnable: false` 变 true（object scripts 1226 → **1228**） |

手写 `daycare_interact` 仍然留着：A 键分支先试语料脚本，不成就回它（现在两台柜台都跑语料，
它只剩"脚本缺失时的兜底"这个身份；测试也还直接调它）。

## 三、留着的差距

1. **`GetDaycareMonNicknames` 的性别符号**：原作会 `AppendMonGenderSymbol`，端口只打昵称。
2. **等级菜单的排版**是近似值：行距 13px、光标在窗左缘，原作由 `ListMenuTemplate` 的
   `itemVerticalPadding`/`cursor_X` 决定；视觉 oracle 还没有这个场景。
3. **蛋的随机数次序**：原作 `TriggerPendingDaycareEgg` 只掷 offspringPersonality，蛋的
   IV/招式/物种在 `_GiveEggFromDaycare` 时才掷；端口在建"待领蛋"时就整只建好（M768 记过
   同类问题）。行为一致，掷点次序不同。
4. 邮件仍是随 mon 一起进槽（原作放在槽的 mailbox 里），与 M768 同一条。

## 四、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**（新增 2 条：男的
  交蛋 + 相性那句话；女的等级菜单选槽 + 费用 + 移槽；旧的育种用例改成"柜台里等蛋 → 交给
  队伍 → 孵化"）
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts 1228 runnable、
  非可跑脚本的 gap 列表 24 → **22** 条、校准 4/4
