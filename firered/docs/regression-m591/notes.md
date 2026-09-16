# M591：第二枚徽章**没拿到**——被华蓝市那张地图挡死（附两个引擎修复）

目标是把连续回归推到 **m10 = 华蓝道馆（Misty / 蓝色徽章）**，有余力再吃 m11（华蓝市
的对手伏击）和 m12（5 号路 → 6 号路 → 枯叶市）。**三个都没做成**：m10 的代码写完、
在真局里跑过，最后**按"没做成要回退干净"整块撤掉**（`git checkout`，不留死代码）。
下面把"做成的（两个引擎 bug + 一条回归测试）"和"卡在哪（地图事实 + 实测记录）"
分开写清楚。

## 一、做成的（三个提交）

1. **打输的训练家战不再往下跑战后脚本**（`384db6c`）。原作的
   `CB2_EndTrainerBattle`（src/battle_setup.c:906-950）：普通对战一旦
   `IsPlayerDefeated` 就 `CB2_WhiteOut`——玩家在回血点醒来，等着这场战斗的事件
   脚本连同脚本上下文一起没了。端口的 `ScriptWait::Battle` 原来不管胜负，战斗
   一结束就让脚本继续跑下一条语句：于是**输给 Misty 之后，她脚本尾巴上的
   `goto_if_unset FLAG_GOT_TM03_FROM_MISTY, …_GiveTM03` 照跑**，TM03（和 TM 盒）
   在输了的情况下进包、旗标也立起来。同一个洞对所有训练家的"战后尾巴"都成立。
   修法照原作的例外清单：只有早期对手的 `RIVAL_BATTLE_HEAL_AFTER` 和 Trainer
   Tower 的输场面（脚本自己把玩家送走）两处允许脚本继续，其余在
   `ScriptWait::Battle` 里直接丢掉 `script_run`。新测试
   `a_lost_leader_battle_does_not_hand_over_the_tm`（L5 御三家挑战 Misty 输掉：
   无徽章、无 TM 旗标、包里没有 TM03、脚本已空、她也没被记成已击败）。
2. **野生怪带自己的招式表**（`d678efa`）。原作 `CreateMon` + `GiveMonInitialMoveset`
   （src/pokemon.c）给野生怪上的是它自己升级学招表的尾四条。端口的战斗构造器一律
   用占位 TACKLE 建敌方，而球是把战斗里那只复制进队的——于是**抓来的 ODDISH 只会
   TACKLE**（Misty 的水系正需要它的 ABSORB）。修在**遭遇建场**这一处
   （`start_wild_battle`：按 species/level 取 `moves_at_level` 的尾四条 + 真实 PP
   覆盖 `b.enemy.moves`），不动 `Battle::new_with_ivs` 的占位——13 个能力/招式单测
   都在用手搓的战斗，占位不动它们就不受影响（先试过改构造器，13 个测试的 RNG 流
   被打乱，是条弯路）。新测试 `a_wild_mon_carries_its_level_up_moves`。
3. **战斗内换人页的 A 语义**（`0d3f671`）：`POKéMON -> Down -> A` 必须离开换人页并把
   选中那只派上场（M590 的 `switch_menu_cursor_walks_the_single_layout` 只盖了
   光标，这条盖确认）。这是"领队换下去、替补顶上来"的回归。
4. **harness：包页要用 B 收起来**（`d108738`）。`battle_action` 原来只会「phase
   不是 menu 就按 A」——战斗里的背包是一整页、A 是它自己的确认键：一次没中的球
   把包留在屏幕上、光标还停在原来那行时，后面的 A 全在包里按下去（那次连按 A
   灌了一瓶伤药："It won't have any effect."，随后 90 次 A 被包吃掉，
   `battle_action("BAG")` 报「never reached BAG」）。修法：`phase == "bag"` 时
   按 B 退回动作菜单（`BattleBagAction::Close`）。这条是 m08 抓怪那趟的偶发
   （同一处 A9 也栽过），修完 m01–m09 连跑两遍全绿。

## 二、为什么 m10 / m11 / m12 都走不通（地图事实，都是实测）

华蓝市到"第二枚徽章"的每一条路都被地图挡住，而**这条腿上没有任何一处可以练级或
抓怪**（下面逐条给实测）：

- **5 号路（南边，ODDISH L13-15）**：进城只有 `CeruleanCity` 南缘的连接
  （`down: offset 0`，(16,39) ↔ Route 5 (16,0) 实测通）✓，但**从城里到不了南边**：
  南带（rows 33-34，组件 c3）与城市主体（c1）之间，row 32 的两个缺口一个是
  **(26,32) 的砍树**（旁边 (26,31)/(27,31) 还站着 Slowbro + Lass），另一个
  (39,40) 属于 c3；c1 与 c3 之间唯一的台阶在 **(36,20)**，而它是**南向**的
  （(36,19)→(36,21)，c3→c1 单向）——从城里只能跳下去、不能跳上来。
- **24/25 号路（北边，ODDISH L12-13）**：出城只有 (22..24, 0) 这一处
  （`up: offset 12`，实测 (23,0)+上 → Route 24 (11,39)）✓，但必经 **(22..24, 6)
  的对手伏击触发格**（`CeruleanCity/events.json` 的 coord trigger，
  `VAR_MAP_SCENE_CERULEAN_CITY_RIVAL == 0`）。旁边的 (26..28) 列看着能绕，其实
  在 row 1 是一排**南向台阶**（只能往下跳），北端到不了 row 0。
- **月见山（PARAS，B1F 西岛）**：从 Cerulean 走 Route 4 也回不去——Route 4 的
  台阶全是单向，Cerulean 侧落在两个小口袋里（c3 北马路 / c5 东侧草地），洞口
  (32,5) 在 c2，中间隔着只能往下跳的 (76,10) 一带。m09 那条"洞 → 华蓝"是单程。
- **伏击本身打不过（实测三次）**：领队 CHARMELEON L22-23（本局唯一战力）+ 一只
  L6 替补，对上对手的 PIDGEOTTO L17 / ABRA L16 / RATTATA L15 / **SQUIRTLE L18**。
  实测记录（`/tmp/h591rival.jsonl` 那次是 CHARMANDER L28 对照）：
  - PIDGEOTTO 的 **KEEN_EYE 让 SMOKESCREEN 直接失效**（"prevents ACCURACY loss!"），
    它反手 SAND_ATTACK 把我们的命中打下去，EMBER 连连 miss；
  - 对 SQUIRTLE：EMBER（火，0.5× + STAB ≈ 0.75×）一次只有 ~10-13，
    它的 WATER GUN（STAB ×2）一次 ~25-30，我们 ~59 HP 两下就掉一半；
    带 10 瓶伤药硬灌也灌不过（药 +20 < 挨 25-30）。
  - 钱包也不允许药战：m09 进城只剩 **¥1,792**（约 5 瓶伤药），城里没有训练家、
    也没有可达的草丛可以赚钱/练级。

## 三、电池与数字（`battery.log` 是原始输出）

- `content_regression.py`：**23/23 pass**。
- `visual_oracle.py`：**21 场景**，18 个 0px + `summary_flip` 26px +
  `battle_move_anim` 223px + `battle_move_anim_growl` 371px，**校准 3/3**。
- `playthrough_frlg.py`：**m01–m09 pass**（`MILESTONES` 回到 9 项——m10 撤掉）：
  wall **144.3s**、**120** 场战斗、**7** 次白屏，9/9 里程碑（
  `playthrough_report.json` / `playthrough_progress.json`）。
- 语料检查：`verify_script_coverage.py` 对象 1217/1250 runnable、地图
  163/209/175、触发器 463/491、0 problems、**注错校准 3/3**；
  `verify_story_text.py` 192 行 0 diff；`extract_* --check` up to date；
  pokemon/trainers 数据 0 diff。
- 本机测试：**app 1081 + data 271 = 1352**（M590 的 1349 + 换人页回归 + 输战不跑
  战后脚本 + 野生招式表三条测试，没破既有）。

## 四、下一刀（接着打第二枚徽章）

卡点是**队伍**不是代码：这条腿只有一只火系（+ 一只 L6 摆设），而伏击里的
SQUIRTLE L18 是它的天敌（EMBER 0.75× 有效、它的 WATER GUN ×2 + STAB）。

一条**新发现的端口缺口**挡在"唯一的练级路"上（本轮没修，留给下一刀）：

- Cerulean 西缘 (0,20) 按两次左真的能走回 Route 4 的 **c5 口袋**（实测 (107,10)），
  口袋里 **x 74..84 / rows 11..16 是草地**（网格是 `g`，Route 4 的遭遇表也在），
  **但从 (76,12) 到 (80,14) 来回走了 240+ 步、一次野怪都没出**（30 圈 × 8 格，
  按 rate 21 该出 ~26 次）。同一次构建里 Route 3 的草地是正常的（m08 那趟抓到
  了 JIGGLYPUFF），所以这更像是 **Route 4 的遭遇滚动没接上**（`g` 有了、表有了、
  就是不 roll）——下一刀先查这里：它是"练级 + 抓 EKANS/SPEAROW"的唯一可达草丛。
- 修好它之后的顺序：先把第二只（EKANS BITE 60 或 SPEAROW）顶到 L20+，再吃
  **m11 = 对手伏击**（这张地图上它本来就是必经的），之后 Route 24 的 ODDISH 才是
  m10 的水系答案。
- **m12（5 号路 → 6 号路 → 枯叶市）**依然在 Cerulean 南缘的**砍树 (26,32)** 后面：
  那一刀要先解决 CUT（或确认原作在这张图上还有别的南口）。

## 主代理复跑（推送前）

`cargo test -p firered-app` **1081 通过 / 0 失败**、`-p firered-data` **271 通过**；
content **23/23**；playthrough **9/9 里程碑**（m01–m09，120 场战斗、7 次白屏、
wall 145.3s——比 M590 那轮更省）；visual **21 场景**严格跑（`--strict`：
`strict exit=1`，仅 `battle_move_anim` 0.5807% 与 `battle_move_anim_growl` 0.9661%
两条 needs_review）+ 校准 3/3。

## 五、主代理复核：Route 4 草丛**不是**端口缺口（更正 §二 末段）

§二 末段记的"Route 4 西侧口袋来回 240+ 步一次野怪都没出，疑似遭遇滚动没接上"——
**这条不成立**，是主代理复核后确认的误诊：

- 新增回归测试 `route4_grass_rolls_encounters`（`game.rs`）：在 Route 4 (78,13) 的
  草地上带 L22 领队来回走，**120 步内就 roll 出了野怪**（种子化、可复跑）。
- 那趟"240+ 步零遭遇"的观测与 **REPEL 生效**完全一致：Route 4 的野生等级是
  6-10，领队 L22 时 `IsWildLevelAllowedByRepel` 会把它们**全部挡掉**
  （`src/wild_encounter.c`），端口的行为与原作一致；`[moon] repel up` 那行日志
  说明同一局的洞里确实用了驱虫喷雾。
- 结论：**"唯一练级点"其实是通的**，m10 的前置不是引擎修复，而是**策略**——
  在 Route 4 的草里练级/抓怪时别用驱虫喷雾。
