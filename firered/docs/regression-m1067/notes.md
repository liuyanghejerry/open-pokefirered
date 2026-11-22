# 13 号道路对战搜寻器与联盟前补给

从普通档在 13 号道路复战 BEAUTY SHEILA，取得实际奖金、补给并保存。首次联盟登记及最终 PP 补给办法见[通关路线](../regression-m1068/notes.md)。关都主线的最新实玩结果见[用例报告](../playthrough-cases/audit-2026-11-21.md)。

## VS SEEKER 腿（`m27ea_item` → `m27e_seeker`）

### 原作依据

* **道具**：枯叶市宝可梦中心 1F 的女人
  （`VermilionCity_PokemonCenter_1F_EventScript_VSSeekerWoman`，
  `data/maps/VermilionCity_PokemonCenter_1F/scripts.inc`）：无条件
  `setflag FLAG_GOT_VS_SEEKER` + `giveitem ITEM_VS_SEEKER`，之后再谈只念说明书。
  端口这条脚本在 runnable 集里，通用派发（M565）直接跑得动——实测"包里有
  `VS_SEEKERx1`、`FLAG_GOT_VS_SEEKER` 在位"。
* **充能**：`vs_seeker.c UpdateVsSeekerStepCounter`——道具在包里时每走一格
  +1，100 格满（`VS_SEEKER_CHARGE_STEPS`）；用一次清零。端口在
  `game.rs:31724` 与 `rematches.rs` 里实现，`vss` 字段可从 debug 状态读。
* **标记**：`CanUseVsSeeker` 扫视野里的已败可再战训练家（端口：8 格内、
  同图、`rematch_ready`）。
* **再战**：**对话**触发（`trainerbattle_rematch` → `GetRematchTrainerId`，
  `battle_setup.c:816-822` 的 `TRAINER_BATTLE_REMATCH` 分支）。链是
  `stages[1 + wins]`（`assets/rematches.json`），所以先打赢**基础战**才有第一场
  再战。单测 `vs_seeker_rematch_chain` / `vs_seeker_stage_progression` 是它的
  走位说明书。

### 农场点：Route 13 的 BEAUTY SHEILA

`BEAUTY_SHEILA_2` 是 CLEFAIRY / PERSIAN L49，赏金
`4 x money_mult 18 x 49 =` **¥3,528/轮**——比 Route 8 的 GAMER RICH（¥2,160）
高 63%，比 Route 15 的 BEAUTY GRACE（同为 ¥3,528）离商店近。本片实测：

| 项 | 实测 |
|---|---|
| 基础战（`BEAUTY_SHEILA`，L29 两只） | `money 3792 -> 5880`（**+¥2,088** ✔ 4×18×29） |
| 第 1 轮（`_2`） | `[seeker] SHEILA paid ¥3528` |
| 第 2 轮 | `[seeker] SHEILA paid ¥3528` |
| 一轮墙钟 | **~60 s**（100 步充能 ≈ 34 s + 战斗/走路） |

**走位**（都是量出来的，不是猜的）：

* 她的格子 `(42,7)` 把 Route 13 的**东西两半切开**——她的东邻 `(43,7)` 是
  BEAUTY LOLA 的格子，她南边 `(42,8..10)` 是她自己的视线、`(43,8..10)` 是
  LOLA 的视线。**唯一不穿过任何视线的落脚点是西侧的 `(41,7)`**，所以对话一律
  从西边（`SHEILA_STAND=(41,7)`，面朝右）。
* **充能道**是 Route 13 自己的 row-11 走廊：`(33,11)` ↔ `(62,11)`（再往东
  `x>=64` 是水，`nav_to` 会拒）。用道具的点在 `(36,11)`——离她 6 格，
  在八格标记以内、又在两条视线以外。
* 回农场的路：Fuchsia 东缘 `(46,21)` → Route 15 西袋 → 门房（`(8,11)` 右）
  → Route 15 东半 → Route 14 的 switchback（`(23,11)` 右）→ Route 13 →
  东北角 `(63,2)` 上 → Route 12 的门房北穿 → Lavender → Route 8 西 →
  Saffron。原路返回时用 Route 13 的 row-11 走廊。

### 本片踩到的三个坑（都已修，都是"不改就走不下去"）

1. **`special Script_TryGainNewFanFromCounter` 没实现** → LANCE 的房主脚本整条
   （包括 `setflag FLAG_DEFEATED_LANCE` 与 `OpenDoorLance` 的开门）被抽取器挡在
   `runnable` 之外。`check_sight_trainer` 里那句"已败但被标记的训练家会重新
   挑事"是端口自己的发明——原作 `CheckTrainer`（`src/trainer_see.c:105-116`）
   第一行就是 `if (GetTrainerFlagFromScriptPointer(script)) return FALSE;`：
   **败过的训练家永远不会再对视开战**，VS SEEKER 的再战只走对话。修掉之后，
   SHEILA 的视线不再是农场的障碍（她谈完话会转身面朝玩家，视线正好压在我们
   要走的那条走廊上）。
2. **`special GetStarterSpecies` 没实现** → 冠军房的 `OnFrame` 入场戏整条被挡，
   玩家从 LANCE 的房门进来站在 `(6,19)` 的入场台上、戏不跑（那格
   collision=1，真实游玩里连一步都走不动）。
3. **冠军的手写替身打错队伍**：端口原来把冠军挂在 `STORY_TRAINERS` 上、硬编码
   `CHAMPION_FIRST_CHARMANDER`；房里的脚本是按 `VAR_STARTER_MON` 选队的
   （本存档 = 2，玩家选的火龙 → 蓝队是**水箭龟线** `CHAMPION_FIRST_SQUIRTLE`）。
   修完这条，`..._ChampionsRoom_OnFrame` 自己会走位、翻介绍框、按存档选队开打，
   并且在战后 `setflag FLAG_DEFEATED_CHAMP`、走奥克戏、`warp` 进殿堂。

> 三条都是"不改就红"的行为；`cargo test -p firered-app --lib` 从 1570 → **1571**
> （净 +1：`lance_rooms_script_sets_the_flag_and_opens_the_door`；冠军两条旧测
> 按新行为改写，见 §5）。

---
