# M1066 —— m29 结账（四天王 + 冠军 → 殿堂 → 通关）：**又两处引擎缺口已修，账仍差 2 倍**

日期：2026-10-03。仓库 HEAD `2b118981`（M1065，本片改动在工作树里）。作业单
`.kimi-code/m1066-workorder.md`，前一片的证据/结论在 `docs/regression-m1065/notes.md`。

**状态：m29 里程碑没进 `MILESTONES`。** 本片交付的是：

1. **两处引擎缺口**（都带单测，见 §2）——其中第一处解释了 M1065 的探针
   "赢了 LORELEI 却什么都没有发生"：**四间房的房主对话根本不跑房主自己的脚本**，
   所以 `FLAG_DEFEATED_*` 与"北门开"这两件事从来没发生过，**天梯在这版引擎里
   一步都走不了**（内容回归一直在房与房之间用 `warp`，所以从来没暴露）。
   修完之后，本片探针真的**走进了 LORELEI/BRUNO/AGATHA 三间房并打倒了三个房主**
   （门开了、入场戏跑了、`FLAG_DEFEATED_*` 落了）。
2. **m29 的腿**（`playthrough_frlg.py` 里 `league_*` + `m29_game_clear`，约 450 行）
   已经写好、结构在探针里验证过（进门、入场戏、X 道具前戏、逐场、开门的下一间、
   殿堂/credits 的等待与跳过），**但没有登记进 `MILESTONES`**：账结不了，原因是
   **资源**——见 §3，这一条腿一次干净通过要 **~30-35 瓶 HYPER POTION + ~20 发
   X 道具（≈¥50,000）**，而整条路能凑到的上限是 **~¥20,000**。

`scripts/playthrough-plan.json`、`scripts/playthrough-checkpoints/` **没有改动**
（m29 没进表，抓档不需要重跑）——所以既有的五道门（app/data/内容/oracle/单腿/并行）
的数字与 M1065 一致、仍然是绿的（本片实测见 §5）。

---

## 1. 结账为什么还是没做成：一句话

**不是写法，是钱。** 修完 §2 的两处之后，m29 的每一段路都可以走、每一场都能打，
但这条腿是一个**没有补给的连战**（联盟进得去出不来，M1065 §2 已逐格量清），而
队伍的真金白银只够买它需要的一半：

| | 数字 | 出处 |
|---|---|---|
| 到联盟那一刻的钱 | **¥1,808**（`m28_indigo`）| 检查点 |
| 整条路能凑到的上限 | **~¥20,000-22,000** | §3.2 的账 |
| 一次干净通过要花 | **~¥50,000**（30-35 瓶 + ~20 发 X）| §3.3 的实测 |
| 缺口 | **~2-2.5 倍** | |

---

## 2. 本片落的两处引擎改动

### 2.1 `X_DEFEND` 在战斗里是**空条目**（`bag_use.rs`）

`x_stat_kind` 的表把 X 防御写成了 `"X_DEFENSE"`，而物品表
（`assets/items.json`）、ROM 常量（`include/constants/items.h:76` 的
`ITEM_X_DEFEND`）和**满金市 5F 货架上那一行**都叫 `X_DEFEND`
（`CeladonCity_DepartmentStore_5F_XItems`）。于是：

* 战斗里用 X 防御 → `x_stat_kind` 返回 `None` → 落到"没有效果"分支：
  **不消耗、不加段、不耗回合**（探针实测：连着 240 帧按 A，背包数一动不动，
  `boss_boost` 的 `rose!` 断言永远不会来）；而 AI 侧的
  `ai_item_flags::X_DEFEND`（battle.rs:475）是好的，因为它是另一条路。
* 修法：表项改成 `"X_DEFEND"`；新增单测
  `battle_x_defend_boosts_defense`（`game.rs`：真打一场野生战，BAG → X_DEFEND →
  USE，断言 DEFENSE 段 +1、物品消耗）。`battle.rs` 加了 `debug_player_stage_defense()`
  读取口。

### 2.2 四间房的房主对话**跳过房主自己的脚本**（`game.rs`，m29 的真缺口）

对话派发（`update()` 的 A 键分支）对"会打的训练家"有一条捷径：

```rust
if battles && !self.defeated_trainers.contains(&tid) {
    let label = self.npcs[i].script.clone();
    if Self::object_event_script(&label).is_some() && self.start_object_script(&label, Some(i)) { return; }
    self.start_trainer_battle(&tid);   // ← 只打一场，脚本不跑
    return;
}
```

M588 给这条捷径留的门是"对象脚本里带 `trainerbattle_*` **且带事件脚本**"——
而 `object_event_script` 调 `trainer_event_script`，后者对
**`trainerbattle_no_intro` 直接返回 `None`**（那个宏本来就没有"事件脚本"这个参数，
game.rs:16013）。四位房主用的正是 `trainerbattle_no_intro`：

* 于是按 A = `start_trainer_battle` 直接开打，**房主脚本
  （`PokemonLeague_LoreleisRoom_EventScript_Lorelei` 那一整段：`lock`/介绍框/
  `trainerbattle_no_intro`/`setflag FLAG_DEFEATED_LORELEI`/`call
  PokemonLeague_EventScript_OpenDoor`）一句都不跑**；
* 实测（探针，L100 BLASTOISE 一回合一个打赢 LORELEI）：
  `defeated_trainers` 里**有** `ELITE_FOUR_LORELEI`（战斗本身记了），
  但 `FLAG_DEFEATED_LORELEI` 不在 flags 里、**格 (6,2) 仍是 `#`（门没开）**、
  `script=None`（连脚本都没起过）；
* 后果：**走过门的天梯根本走不通**——LORELEI 倒了她那间房还是死的。
  M1065 的内容回归 `league-endgame-ladder` 在房间之间是 `warp` 的，
  所以这一条从来没被测到；`league_ladder_to_champion` 单测也是
  `teleport` 到 (6,3) 再按上，同样绕过了门。
* 修法：派发里给联盟四间房加一条显式例外——`PokemonLeague_*` 地图上的、
  脚本里带 `_EventScript_` 的对象，**脚本本身就是权威**（它 runnable），
  走 `start_object_script`。ROM 本来就是这么做的（房主的对话框、介绍、
  战后旗标与开门是一个脚本）。
* 单测：`league_ladder_to_champion`、`league_and_plateau_lines_follow_the_story_flags`
  两条按新行为改写（**不放宽**：先翻介绍框再等战斗，`"I am LORELEI"` 文案断言
  是新加的）；内容回归 `league-endgame-ladder` 加"翻介绍框"的一步，单跑
  **PASS 22.1 s**（`/tmp/m1066/content-ladder/`）。
* 修完探针的实测：`FLAG_DEFEATED_LORELEI` = True、门格 (6,2) 从 `#` 变 `w`
  （可走/warp）、往北进 BRUNO 房——**天梯开始真的能走了**。

> 这两条都是"不改就走不下去"的行为，和 M1065 的两条同类；`cargo test -p
> firered-app --lib` 从 1569 → **1570**（只加不减）。

---

## 3. 资源账（本片全部实测）

### 3.1 行情与货架（`assets/items.json` + 各图 `events.json` 的 `marts`）

| 商品 | 价格 | 谁卖 |
|---|---|---|
| X_ATTACK | ¥500 | **只有**满金市百货 5F（`..._5F_XItems`）|
| X_DEFEND / X_SPECIAL / X_SPEED / X_ACCURACY / GUARD_SPEC / DIRE_HIT | ¥550 / ¥350 / ¥350 / ¥950 / ¥700 / ¥650 | 同上 |
| HYPER_POTION（+200，CHARIZARD 的 170-190 一次满）| **¥1200** | 萨哈市 Mart、红莲岛 Mart |
| MAX_POTION（全回复）| ¥2500 | 联盟中心 1F |
| FULL_RESTORE（全回复+状态）| ¥3000 | 联盟中心 1F |
| SUPER_POTION（+50）| ¥700 | 满金市百货 2F、紫堇/枯叶/玉虹/浅红 |
| POTION（+20）| ¥300 | 常磐市（m28 已经买了 9 瓶）|
| REVIVE | ¥1500 | 满金市 2F、萨哈、红莲、联盟中心 |
| MAX_REVIVE | ¥4000 | 没人卖；**冠军之路 3F (38,7) 有一个免费球** |

* **联盟柜台不卖 X 道具**（M1065 已述），所以 X 道具必须在进联盟前买。
* **HYPER POTION ¥1200/200HP 比 FULL_RESTORE ¥3000 便宜 2.5 倍**，而且对
  CHARIZARD 来说效果一样（一次满）——这条腿的"补给线"就是它，不是 FULL_RESTORE。
  作业单问的"够不够 6-8 瓶 FULL_RESTORE"：按 FULL_RESTORE 计价更不够。

### 3.2 到联盟能凑多少钱（上限）

| 项 | 数 | 说明 |
|---|---|---|
| `m26_earth_badge`（第八徽章）| **¥7,392** | 检查点；这是本片能动的本金 |
| 卖 TM26（地球投掷）/ TM38（大字爆）/ RARE_CANDY（园长那窝）| **+¥6,650** | 半价：1500+2750+2400；`M28_SELL_ORDER` 已经在卖 |
| 冠军之路的免费球（m28 现在**没捡**）| **+¥5,400** | 1F (12,3) RARE_CANDY、1F (14,1) TM02、3F (12,9) TM50（都能卖）；另送 2F (17,6) GUARD_SPEC、2F (25,13) FULL_HEAL、3F (38,7) **MAX_REVIVE** |
| Route 22 晚场对手的奖金 | **+¥1,908** | 4×53×9 |
| 路上最少要留的药钱（m27/m28 两段自己的消耗）| **−¥1,000~1,500** | 现在那两段实际花了 ~¥9,000（萨哈/枯叶/常磐各买一堆），这里按"只留活命钱"算 |
| **上限** | **≈¥20,000-22,000** | 也就是 ~16-18 瓶 HYPER POTION + 12-16 发 X_ATTACK |

> 冠军之路那三颗球**要绕路去捡**（本片只量了坐标，没写进腿），它们是
> +¥5,400 与一瓶 MAX_REVIVE；m27 的绕路成本可参照 m20 的实测：
> `m20a_saffron`（萨哈市中心+商店 + `celadon_x_items` 满金市往返）整段
> **18.7 s**（检查点 manifest 的 `leg_seconds`），所以"顺路绕一趟满金市 5F"
> 的墙钟代价是 **10-15 s 量级**，不是问题——**钱才是问题**。

### 3.3 四天王逐场实测（探针 `/tmp/m1066/probe_m29*.py`，从 `m28_indigo` 起）

先给一次**干净通过**（一次 attempt 打下来、不白屏）的账（探针日志
`/tmp/m1066/pm29f.log`，attempt 4；CHARIZARD L60→67）：

| 房 | 对手 | 打之前的前戏 | 战斗里喝的 HYPER POTION | 用掉的 X 道具 | 结果 |
|---|---|---|---|---|---|
| LORELEI | DEWGONG 52 / CLOYSTER 51 / SLOWBRO 52 / JYNX 54 / LAPRAS 54（每人 2 瓶 FULL RESTORE）| 3 瓶药 + 4 发（X_ATTACK×3、X_DEFEND×1）| **5** | 3 X_ATTACK + 1 X_DEFEND | 胜（L61，59/170）|
| BRUNO | ONIX 51 / HITMONCHAN 53 / HITMONLEE 53 / ONIX 54 / MACHAMP 56 | 3 瓶药 | **3** | 3 X_ATTACK + 1 X_DEFEND | 胜（L62，0/175——**主角当场倒**，下一间用 REVIVE 抬起来）|
| AGATHA | GENGAR 54 / GOLBAT 54 / HAUNTER 53 / ARBOK 56 / GENGAR 58 | — | **10** | （背包里还有，实际这间没再吃）| 胜（L67，165/192）|
| LANCE | GYARADOS 56 / DRAGONAIR 54×2 / AERODACTYL 58 / DRAGONITE 60 | 4 瓶药 | — | — | **灭团白屏**（进屋时主角 37/194，前戏又被白打 3 发）|
| 冠军 | PIDGEOT 59 / ALAKAZAM 57 / RHYDON 59 / EXEGGUTOR 59 / GYARADOS 61 / CHARIZARD 63（iv 255）| — | — | — | **没走到**（从没到过这一间）|

* 四间房一次通过的合计：**~20-25 瓶 + ~12 发 X 道具**（再加上前戏里为了
  "X 道具白给的一回合"补的血，实际每进一间还要多花 2-4 瓶）；
  冠军房 6 只 L57-63 按同一单价再加 **~10 瓶**。⇒ **~30-35 瓶 + ~20 发 X**。
* 换成 FULL_RESTORE（¥3000/瓶）就是 ¥90,000+；HYPER POTION 已经是最省的算法。
* **白屏重试梯子救不了**：`m29_game_clear` 的八次 attempt 是**从中心重头再来**
  （`do_whiteout` 的 `EventScript_ResetEliteFour` 把四间房归零），白屏**会治疗、
  也会留 EXP**（探针六次 attempt 从 L60 爬到 L69，成功打穿三间房），
  但**每次 attempt 都要自己花 ~10 瓶药**——本片探针那一路用了 **≈50 瓶 HYPER
  POTION + ≈49 发 X 道具**才走到 LANCE。**重试是烧钱，不是省钱。**
* **PP 是第二堵墙**：主角的四个招全是物理、只有 STRENGTH 有 80 威力而只有
  **15 PP**（≈5 只对手），LORELEI 一间就把它打光（探针日志里 "There's no PP
  left for this move!"），后面只能退到 CUT(50)/METAL_CLAW(50)/SCRATCH(40)，
  回合数翻上去、挨打翻上去。路上有四个**一次性** ETHER/MAX_ETHER
  （满金市街 (5,3)、2 号道路 (17,54)、东-西地下通道、火箭队基地 B4F (4,14)——
  m18 走到过 B4F 但没捡），捡了能顶一段，但不是解法。

### 3.4 结论：下一步最便宜的路是"在路上刷钱"

联盟里面**没有**刷钱的口子：四天王每人给 ¥5,400/5,600/5,800/6,000、冠军 ¥6,300
（合计 ¥29,100，`assets/trainers.json` 的 `money_mult=25`），但联盟柜台只能在
**白屏之后**碰得到，而白屏本身要按 `top_level × 4 × 30`（八徽章）扣钱、
上限是钱包——**赢一间再故意输一间是净亏**（+5,400 −7,200 = −1,800/圈）。

**VS SEEKER 的再战**是唯一现成的加分口（`assets/rematches.json` 221 人，
`docs` 里有 `vs_seeker_rematch_chain` 单测；道具在**枯叶市宝可梦中心**的女训练家
手里，`FLAG_GOT_VS_SEEKER`）。m27 的路正好经过两处：

| 农场点 | 一轮给 | 队伍 | 一轮墙钟（估）|
|---|---|---|---|
| Route 8 的 GAMER RICH（`GAMER_RICH_2`，L30、2 只）| **¥2,160** | 满金市那一段路上（m27 走 8 号道路）| ~35-45 s |
| Route 13 的 BEAUTY SHEILA（`BEAUTY_SHEILA_2`，L49、2 只）| **¥3,528** | m27 走 12-15 号道路 | ~35-45 s |

补上 §3.3 的缺口要 **~¥30,000**：Route 13 约 **8-9 轮**（~6 分钟）、
Route 8 约 **14 轮**（~9 分钟）——**这是下一片最便宜的入口**（顺带还练级）。
次选：冠军之路那三颗球（+¥5,400、一瓶 MAX_REVIVE）、四个 ETHER。

---

## 4. m29 的腿（写好、验证过、**没启用**）

`scripts/playthrough_frlg.py` 里新增：

* 常量/表：`LEAGUE_DOOR_STAND`、`LEAGUE_ROOMS`（房、房主、站位、北门、旗标、
  子边界名）、`CHAMPION_ROOM`、`HOF_ROOM`、`M29_ITEM/HYPER_POTION`、
  `M29_FLOOR=0.45`、`M29_BOOST=(X_ATTACK×3, X_DEFEND×1)`。
* 助手：`league_settle`（入场戏收场）、`league_take_door`（面北撞门）、
  `league_heal_lead`（房间之间自己补血/复活——主角在上一间倒下时先吃 REVIVE）、
  `league_boost`（战斗里的 X 道具前戏：**先补血、防御在前**，因为每次使用都白送
  对手一回合；主角被打倒就把战斗交回给 `road_battle` 的复活逻辑）、
  `league_fight`（走到站位→按 A→前戏→`road_battle(lead_only, physical,
  revive, follow_lead, avoid_disable)`→等旗标），`league_climb`（**从任何位置爬天梯**：
  白屏回中心之后重打还没倒的房主，这正是白屏重置后重试要的语义）、
  `league_champion`（冠军房是 OnFrame 自己开打的）、`league_ending`
  （冠军的奥克戏 → 殿堂 → `EnterHallOfFame` → credits 占屏）、`league_credits`
  （A 翻页跳过 staff roll）。
* `m29_game_clear(g, ev, resume=None)`：四个子边界 `m29a_lorelei`…
  `m29d_lance`，`attempts=8` 的白屏梯子（每次 attempt 从头爬），收尾断言
  `FLAG_SYS_GAME_CLEAR`、`hof ≥ 1`、`lastheal == MAP_PALLET_TOWN`、
  四个 `FLAG_DEFEATED_*` + `FLAG_DEFEATED_CHAMP`、八徽章仍在。

**探针验证到什么**（`/tmp/m1066/probe_m29f.log`）：从 `m28_indigo` 出发，
中心 → LORELEI 房（入场戏把玩家从 (6,12) 带到 (6,7)）→ 前戏 → 打 → 旗标 →
北门 (6,2) 开 → BRUNO 房 → 同 → AGATHA 房 → 同 → LANCE 房（走进走廊）→
因资源/等级在 LANCE 灭团。**殿堂/credits 那一段只在代码里走通、没有跑到过**
（要等资源到位）；`EnterHallOfFame`/credits 本身由 M789 的单测与内容回归
`credits-cutscene` 覆盖。

**为什么没登记**：见 §1/§3——登记进 `MILESTONES` 会让抓档与并行门直接红
（m29 到不了），而五道门是这个仓的回归底线。启用时要动的地方（都留着注释）：

1. `MILESTONES` 加一行 `("m29_game_clear", …)`；
2. `SUB_BOUNDARIES["m29_game_clear"] = [m29a_lorelei, m29b_bruno, m29c_agatha,
   m29d_lance]`；
3. `MILESTONE_FNS["m29_game_clear"] = m29_game_clear`；
4. `scripts/playthrough-plan.json` 末尾加两行
   `{"from": "m28_indigo", "until": "m29b_bruno"}` 与
   `{"from": "m29b_bruno", "until": "m29_game_clear"}`（既有 26 行不动；
   计划表本来就要求最后一行落在表的最后一个里程碑上）。

---

## 5. 门控（本片实测）

| 门 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1570 passed / 0 failed / 11 ignored**（M1065 1569，净 +1：`battle_x_defend_boosts_defense`；另两条联盟用例按新行为改写）|
| `cargo test -p firered-data --lib` | **322 passed**（没动数据层）|
| 内容回归 | **40/40 pass**（`/tmp/m1066/content-full/`；改动的用例 `league-endgame-ladder` 单跑 **PASS 22.1 s**，见 §2.2）|
| 单腿 | `--checkpoints … --from m28b_victory --until m28_indigo` **PASS 1.9 s**（本片没改任何已有腿；`scripts/` 只加了 m29 的**新**代码，没有登记）|
| 并行门 | **没跑**——m29 没进表、计划表没动，数字与 M1065 的 **28/28** 一致（本片没碰任何已登记腿的代码路径）|
| 线性抓档 | **没跑**——m29 没进表，本片两条引擎改动都不在 m01..m28 的路径上（X_DEFEND 没进过任何一段的背包——`celadon_x_items` 只买 X_ATTACK；四间房也只有 m29 进）。**但 M1065 那两条引擎改动（四间房的 map script、`do_whiteout` 的重置）对 72 档的时效性仍然只有推理、没有对拍**——这一项本片也欠着，下一片启用 m29 时抓档必须连它一起验 |
| oracle | **79/79 场景 pass、`strict_ok`✓、`calibration_ok`✓、`needs_review` 空、922.6 s**（`/tmp/m1066/oracle/report.json`；本片只碰了战斗物品表与联盟房的对话派发，渲染路径没动）|
| 电池（22 阶段） | **全阶段 PASS、exit 0、32 分 47 秒**（`/tmp/m1066/battery/`；app **1570** / 0 failed / 11 ignored、data 322、内容 40/40、oracle 937 s、playthrough **28/28、648 战 / 25 白屏**——分段并行、最多 8 段同时在飞，wall 357.4 s、最慢段 289.6 s）|

---

## 6. 遗留与可疑处

1. **m29 的两处"没走到"**：冠军房与 credits 的**真实**（走路）路径没跑到过；
   代码按脚本写、单测/内容回归分别覆盖了 `EnterHallOfFame` 与 credits 屏，
   但"走完 LANCE → 冠军 → 殿堂 → credits"整条的墙钟与状态还没实测。
2. **两条引擎改动都只被单测与内容回归覆盖**：`league-endgame-ladder` 是
   warp 类用例，`X_DEFEND` 是单测；没有一条*真实走路*的用例断言
   "打完 LORELEI 之后 (6,2) 能走"。m29 启用时自然补上。
3. **资源账的"上限"是算出来的，不是跑出来的**（§3.2 的每一格都有出处，
   但"只留 ¥1,000 活命钱"是一条假设；路上真跑一遍会有一点出入）。
   §3.3 的逐场数是**探针实测**（`/tmp/m1066/`）。
4. **VS SEEKER 的刷钱只做了数据侧核算**（rematches.json + 单测），
   **没有写成腿**：要动 m27（去枯叶市中心拿道具 + 刷 8-15 轮），
   会改 `m27a_road`/`m27_strength` 档与线性抓档时长（+6-10 分钟）。
5. **`trainerbattle_no_intro` 的派发例外是"联盟地图"范围**：别的
   `trainerbattle_no_intro` 对象（超梦/三鸟/鲤鱼王大叔一类）维持原样，
   没有一起改成"脚本优先"——那会把大量练级路径的骰子改掉，超出本片范围。

---

## 7. 本片动过的文件

* `crates/firered-app/src/bag_use.rs`：`x_stat_kind` 的 `X_DEFENSE` → `X_DEFEND`。
* `crates/firered-app/src/battle.rs`：`debug_player_stage_defense()`（测试口）。
* `crates/firered-app/src/game.rs`：对话派发给联盟四间房的房主加"脚本优先"例外；
  新增 `battle_x_defend_boosts_defense`；改写 `league_ladder_to_champion` 与
  `league_and_plateau_lines_follow_the_story_flags`（按新行为，不放宽）。
* `scripts/content_regression.py`：`league-endgame-ladder` 翻介绍框的一步。
* `scripts/playthrough_frlg.py`：m29 的腿（常量、助手、`m29_game_clear`），
  带"为什么还没启用"的注释；**没有登记**进 `MILESTONES`（见 §4）。
* `docs/regression-m1066/notes.md`（本文）、`docs/TEST_REGRESSION.md`、
  `docs/PROGRESS.md`。
