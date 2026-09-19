# M768 — 育婴屋（5 号道路）回语料：寄存/取回整条走脚本

5 号道路的育婴屋此前是**手写**的一条龙：A 键直接把最后一只塞进去、再按 A 取回，钱和等级
全是自造的一段 notice。原作这条链是 `data/scripts/day_care.inc` 的脚本 + 十来个 special
（费用、等级、昵称缓冲、队伍挑选都在里面）。这一轮把 special 补齐、让脚本接管，5 号道路的
柜台从此走语料；四岛那台双槽的仍走手写（它自己的 gap 还没补）。

## 一、原作执行层（照抄用）

- `Route5_PokemonDayCare_EventScript_DaycareMan`（data/scripts/day_care.inc:1-105）：问要不要
  寄养（YES/NO）→ 队伍不够就劝退 → `Which POKéMON should I raise?` → `fadescreen` +
  `special ChooseSendDaycareMon` + `waitstate` → 叫声（`specialvar VAR_0x8005,
  GetSelectedMonNicknameAndSpecies` + `playmoncry VAR_0x8005`）→ `PutMonInRoute5Daycare` →
  `incrementgamestat GAME_STAT_USED_DAYCARE`。回来那条：`GetNumLevelsGainedForRoute5DaycareMon`
  → 没长就说 "needs more time"、长了报 "grown by N" → `GetCostToWithdrawRoute5DaycareMon`
  → 钱够不够（`IsEnoughForCostInVar0x8005`）→ `TakePokemonFromRoute5Daycare` +
  `SubtractMoneyFromVar0x8005`。
- **费用是 `100 + 100 × 等级`**（`GetDaycareCostForSelectedMon`，src/daycare.c:578-587），
  不是"每级 100"——端口原来算错了。
- `TakeSelectedPokemonFromDaycare`（src/daycare.c:508-536）：`steps` 就是存在槽里的经验
  （`GetMonData(exp) + daycareMon->steps`，:520），等级按这段经验重算，**返回值是物种**
  （脚本拿去 `playmoncry`）。
- `GetCursorSelectionMonId()` 就是 `gSpecialVar_0x8004`：队伍页把选中的槽号写进去，
  `PutMonInRoute5Daycare` 读它。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 5 号道路柜台 | 手写 `daycare_interact`（自动挑最后一只、notice 报账） | 语料脚本；A 键先试 `start_object_script`，不成就回手写（四岛仍走这条） |
| special（11 个） | 无 | `CountPartyNonEggMons`、`CountPartyAliveNonEggMons_IgnoreVar0x8004Slot`、`IsThereMonInRoute5Daycare`、`GetSelectedMonNicknameAndSpecies`、`PutMonInRoute5Daycare`、`GetNumLevelsGainedForRoute5DaycareMon`、`GetCostToWithdrawRoute5DaycareMon`、`IsEnoughForCostInVar0x8005`、`SubtractMoneyFromVar0x8005`、`TakePokemonFromRoute5Daycare`、`ChooseSendDaycareMon` |
| 费用 | `100 × 等级` | `100 + 100 × 等级`（两处：脚本路径与手写路径共用 `settle_pickup_with_fee`） |
| `playmoncry` | 只认 `SPECIES_*` 名字 | 也认数字/变量（`species_token`）——脚本传的是 `VAR_0x8005` 里的物种 id |
| 抽取器 | — | `SPECIALS` 加 11 个名字，重生成 `assets/scripts/*.json`：`Route5_PokemonDayCare_EventScript_DaycareMan` 从 `runnable: false` 变 true（object scripts 1225 → **1226**） |

## 三、记下的两点

1. **邮件**：原作 `StorePokemonInDaycare`（:425-447）把邮件从 mon 身上摘下来存进槽自己的
   mailbox（盒装 mon 不能持有邮件），取回时再装回去。端口把整只 mon 搬进槽，邮件自然跟着
   ——行为等价，语义不同，笔记里记一笔。
2. **手写路径没删**：四岛的双槽育婴屋（`FourIsland_PokemonDayCare_EventScript_DaycareWoman`）
   还挂着 `GetDaycareMonNicknames` 之类的 gap，它继续走 `daycare_interact`；两条路共用
   `settle_pickup_with_fee`，所以费用修正在两边同时生效。

## 四、留着的差距

1. 四岛育婴屋的手写路径（等那一组 special：`GetDaycareMonNicknames`、
   `GetNumLevelsGainedForRoute5DaycareMon` 的双槽兄弟、`TakePokemonFromDaycare` 的换槽）。
2. 蛋的产出/孵化（`TryProduceOrHatchEgg` / `ShouldEggHatch`）在 M321 已落地，本轮只是让
   `daycare_step_tick` 继续跑。
3. `DaycareMon.steps` 当经验用是原作自己的模型（不是端口的近似）。

## 五、电池

- `cargo test -p firered-app --lib`：**1217 passed / 0 failed / 5 ignored**（新增 1 条 5 号
  道路整条脚本的用例；另把旧的寄存/取回用例改到四岛手写路径上，费用断言跟着原作公式走）
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**29/29**（本轮没加新用例：整条流程已由单元测试用真按键驱动）
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts 1226 runnable、
  非可跑脚本的 gap 列表 25 → **24** 条、校准 4/4
