# M590：harness 补上玩家的战斗动作，月见山真的走得通了（m09 接线）

这一轮的目标是 **先给 harness 补战斗/背包原语，再用它们让 m09（月见山 1F →
B1F → 化石 → 4 号路 → 华蓝市）真的走通**。**做成了**：第一次一口气跑完
**m01–m09**（169.6s、132 场战斗、10 次白屏、exit 0），顺带修了四个引擎侧的
偏差（柜台对话、野外中毒节奏、跳台网格、化石旗标名）。

M589 的结论是"单只 CHARMELEON 撑不住这条腿"（199 场战斗 / 18 次白屏）。这一轮
不是把阈值调松，而是把**玩家会做的事**补进 harness，让这条腿靠它自己成立。

## 一、harness 新原语（都在 `scripts/frlg.py`，每个都有断言）

| 原语 | 走法 | 断言 |
|---|---|---|
| `battle_action(action)` | FIGHT/BAG/POKéMON/RUN，按 `battle.cursor` 走 | 光标到位才按 A |
| `bag_use(item)` | 换口袋 → 走到行 → A 开 USE 菜单 → A | 行必须在当前口袋里（行名来自 state） |
| `catch_mon(ball, balls, weaken)` | BAG → 球 → USE，先扔再削弱 | 按 `dex` 的 caught 数断定；球/战斗结束都有返回 |
| `use_item_in_battle(item, slot=0)` | BAG → 道具 → USE | 道具自己的"restored by N"那行 + 数量 -1 |
| `field_use_item(item, slot=0)` | START → BAG（开始菜单第 2 行）→ 口袋 → 行 → USE → 选怪 | 数量 -1（REPEL 实测 100 步零遭遇） |
| `shop_buy(item, qty)` | 货单上走到行 → A（多少）→ UP/DOWN 拨数量 → A（…Okay?）→ A 买 → A 收据 | 数量增量 == qty，钱只减不增；店员拒绝直接抛错 |
| `battle_loop(item=…, floor=…, potions=…)` | 连按 A 打完整场 | 血过半就喝一瓶（每场有预算）；PP 空了换下一格 |
| `nav_to(…, item=…, fight=False)` | 走路 | `fight=False` 时把遭遇战交还给调用者（抓怪那趟用） |

debug state 侧（M590 前两刀已提交）：`battle.cursor` / `move_cursor` /
`switch_cursor` 与 `phase == "bag"` 时的 `bag{pocket,pocket_name,cursor,rows,menu}`。

## 二、修的四个引擎偏差（都有单测）

1. **A 键隔着柜台说话**（`game.rs`，`20dbec1`）。原作
   `field_control_avatar.c:432-444`：正前方那格没有物件、而该格是 `MB_COUNTER`
   (0x80) 时，A 要找的对象在同一方向再往前一格。端口只有护士的"两格"特例，
   所以 **PewterCity_Mart 的店员（(2,3)，柜台 (2,4)）够不着**，商店根本开不了。
   新测试 `mart_clerk_talks_across_the_counter`；护士因此也改走通用分支。
2. **野外中毒每 5 步才掉 1 点**（`game.rs`，`1a1e8f5`）。原作
   `UpdatePoisonStepCounter`（field_control_avatar.c:709-732）让
   `VAR_POISON_STEP_COUNTER` 走 0..4，只有回绕到 0 的那一步才调用
   `DoPoisonFieldEffect`；`battle_setup.c:206` 在战斗开始时清零。端口按"每步 1 点"
   实现，等于把中毒伤害放大 5 倍——月见山 B1F/B2F 的 PARAS 常给 CHARMELEON 上毒，
   走两步就掉一截。测试 `field_poison_and_whiteout_chain` 已按新节奏改写。
3. **格子上看得见跳台**（`game.rs`，`31db055`）。`debug_map_snapshot` 原来把跳台
   并进 `'#'`（跳台是 `is_blocked`，但"跳下去"和"墙"是两回事）。Route 4 的下坡到
   华蓝一侧正是靠 `(76,10)` 那排跳台，BFS 直接 `no path`。现在
   `ledge_jump_direction` 命中就先发 `'l'`；新测试
   `the_grid_shows_ledges_as_their_own_char`。
4. **化石旗标用原作的名字**（`game.rs` + `story_text.rs` + `verify_story_text.py`，
   `31db055`）。端口自己写的是小写 story flag `got_fossil_from_mt_moon`，原作
   `include/constants/flags.h:587` 叫 `FLAG_GOT_FOSSIL_FROM_MT_MOON`。改名后
   harness 的断言与 debug state 的 `flags` 才对得上。

## 三、月见山的走法（这一轮的实测配方）

进洞前（m08 里，都是玩家自己的动作，没有任何 `give_*`）：

- Route 2 草丛把 CHARMELEON 练到 L18；
- Pewter 商店隔着柜台买 **8 瓶伤药 + 4 个 REPEL**（训练家奖金付账：m07 出馆 ¥4,072、m08 进洞时还剩 ¥1,176；8+4 件共 ¥3,100）；
- Route 3 草丛**真扔球**抓一只做替补（`catch_mon`，实测抓到 PIDGEY L6；抓怪这趟
  的走位带白屏梯子，血少于 2/3 就回 Pewter 中心补）。

洞里（m09）：

- 门表沿用 M589（`docs/regression-m589/notes.md` §一）：1F `(5,6)` → B1F `(3,3)`；
  B1F `(22,18)` → B2F `(25,21)`；化石房 `(5,10)` → B1F 东岛；东岛 `(45,4)` → Route 4 `(32,5)`；
- 两段长路各点一个 REPEL（洞里野怪都在领队等级之下，100 步全静）；
- 化石：B2F `(13,8)` 朝上按 A → YES（默认行）→ `DOME_FOSSIL` +
  `FLAG_GOT_DOME_FOSSIL` + `FLAG_GOT_FOSSIL_FROM_MT_MOON`；
- 出洞到 Route 4 后**要跳一次台**：站 `(76,9)` 朝下按一次，跳两格落到 `(76,11)`
  （另一侧连通 `(106,10)` 的华蓝道口）；这是 `nav_to` 到不了的断口，本轮按实测写死；
- 整条腿套六次的白屏梯子（落点是 Route 4 自己的中心，M587），失败只重来不中断。

## 四、三电池与数字（`battery.log` 是原始输出）

- `content_regression.py`：**23/23 pass**（wall 19.0s）；`setup` 只做 fresh overworld
  的文档化准备（warp/give_*），本电池的 `calibration` 字段恒为 false（ROM oracle 模式未开）。
- `visual_oracle.py`：**21 场景**，**18 个 0px**，`summary_flip` 26px（历史遗留）、
  `battle_move_anim` 223px、`battle_move_anim_growl` 371px（两个 needs_review），
  **校准 3/3**（wall 106.8s）。
- `playthrough_frlg.py`：**m01–m09 pass**，wall **169.6s**、**132** 场战斗、
  **10** 次白屏、9/9 里程碑。里程碑快照（`playthrough_progress.json`）里 m08 是
  CHARMELEON L21 + PIDGEY L6 + `POTIONx8`/`REPELx4`，m09 是 CHARMELEON L22 +
  `DOME_FOSSILx1` + `POTIONx4`/`REPELx2`。
- 语料检查：`verify_script_coverage.py` 对象 **1217/1250 runnable**（135 命令）、
  地图 163 张图/209 标签/175 可跑、触发器 **463/491**、0 problems、**注错校准 3/3**；
  `verify_story_text.py` 192 行 0 diff；`extract_* --check` 均 up to date；
  `verify_pokemon_data.py` / `verify_trainers_data.py` 0 diff。
- 本机测试：**app 1078 + data 271 = 1349**（M590 前 1347；+柜台规则 +跳台网格两测试）。

## 五、如实记录：没做与已知差异

- **m10（Misty / 蓝色徽章）没做**。华蓝道馆的门与馆内走法（Picnicker Diana 的
  sight 线在 `game.rs` 的 `cerulean_gym_misty_battle` 测试里）已看过，但这一轮的
  预算全花在把 m09 做成真的，没有余力。
- **战斗内用药没有"选怪"页**：端口把战斗中的伤药直接作用在场上那只
  （`battle.rs` 的 in-battle medicine 路径），原作会先开队伍页。`use_item_in_battle`
  因此只收 `slot=0`，判据是道具自己的效果行。要补的话是端口侧的功能活，不是 harness。
- **Route 4 的跳台是本轮写死的一处**（`(76,9)` 朝下）：`nav_to` 的 BFS 不建模跳台
  （只有 `'l'` 标记），换一条腿要再量。
- **抓怪只抓一只**：m08 抓到的 PIDGEY L6 在洞里只是"领队倒下后多撑一回合"的
  替身，并没有练起来；真的要它出力得另练。

## 主代理复跑（推送前）

`cargo test -p firered-app` **1078 通过 / 0 失败**、`-p firered-data` **271 通过**；
content **23/23**；playthrough **9/9 里程碑**（m01–m09，终点 `CeruleanCity (0,20)`，
**132 场战斗、10 次白屏**、wall 170.4s，洞内还会买/用驱虫喷雾）；visual **21 场景**
严格跑（`--strict`：`strict exit=1`，仅 `battle_move_anim` 0.5807% 与
`battle_move_anim_growl` 0.9661% 两条 needs_review）+ 校准 3/3；覆盖审计：对象
1217/1250、地图脚本表 175/209、触发器 463/491（命令 135、special 57 不变）。
