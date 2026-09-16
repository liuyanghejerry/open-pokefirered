# M592：第二枚徽章到手——m11（华蓝市对手伏击）+ m10（华蓝道馆 / Misty）

目标是把连续回归推到 **m10 = 华蓝道馆（Misty / Cascade Badge）**，顺路吃掉它是门的
**m11 = 华蓝市的对手伏击**。两个都成了：一趟 `status: pass`——**11/11 里程碑**
（m01–m09 + m11 + m10）、**553** 场战斗、**10** 次白屏、wall **502.7s**
（`/tmp/m592-g2`，对应提交 `e9adc75`；归档的那趟电池复跑同样是 `pass`、553 场、
**504.1s**，报告在本目录）。Misty **第一次尝试就被打下来**（ODDISH L16
的 ABSORB 吸着打）。下面分开写：M591 的诊断哪里错了、两条腿的配方、道馆的机关核实、
本轮修了什么、以及**为什么徽章链停在这里**。

## 一、M591 的"华蓝地图挡死"是误诊——障碍是玩家自己的驱虫喷雾

M591 §二 记的"Route 4 西侧口袋来回 240+ 步一次野怪都没出，疑似遭遇滚动没接上"
**不成立**（M591 §五 已更正，这里再钉一次事实）：Route 4 的野生等级 6-10，而当时
携行的领队是 L22+；`IsWildLevelAllowedByRepel`（`src/wild_encounter.c:601`，端口在
`game.rs:18734`）会把**低于领队等级的野怪全部挡掉**——那趟观测到的"零遭遇"正是
驱虫喷雾生效的样子。口袋草其实是通的，`route4_grass_rolls_encounters` 回归测试
（种子化 120 步内出货）钉住了它。所以 M591 归因错了：**缺的不是引擎，是策略——
练级/抓怪时别挂喷雾。**

## 二、m11 = 华蓝市的对手伏击（`CeruleanCity/events.json` (22..24, 6)）

伏击是第二枚徽章的门：Route 24 的草（m10 想要的 ODDISH 就在那儿）在它后面，而城里
没有别的可达草丛。这条腿按玩家的做法走通：

1. **回 Route 4 的东口袋练级**：Cerulean 西缘 `(0,20)` 按两次左 → `(107,10)`，草地上
   在 `x 74..84 / rows 11..16`；**不挂驱虫喷雾**（这就是 M591 卡死的地方）。
   CHARMELEON 先练到 **L26**（口袋草上的安全练级手，也是伏击里 PIDGEOTTO 的答案；
   18 场）。
2. **在同一个口袋里抓第二只**：RATTATA **L8**（`catch_partner`，先扔球再削弱），
   顶到队首练到 **L22**（17 场；路上 L20 进化成 RATICATE，所以按**槽位**跟踪而不是
   按名字）。
3. **打伏击**：PIDGEOTTO L17 → ABRA L16（只会 TELEPORT，白送）→ RATTATA L15 →
   **SQUIRTLE L18**。领队 CHARMELEON 用 EMBER；一到 SQUIRTLE 就换 RATICATE
   （QUICK_ATTACK 对水 1×，而 EMBER 只有 0.75×）。带伤药、四次重试的白屏梯子，
   **第一次就过**：钱 0 → **288**，包里拿到 **FAME_CHECKER**。
   断言：`cerulean_rival_done` 旗标、FAME_CHECKER 入包、钱变多、仍站在伏击格。

## 三、m10 = 华蓝道馆（第二枚徽章）

**机关核实：华蓝道馆没有机关。** 原作地图里馆内就是"水池 + 环池走道"：两个雕像
`(6,17)/(10,17)`、Gym Guy `(7,16)`、Picnicker Diana `(4,7)`（朝右、视线 4）、
Misty `(8,6)`，`coord_events` **是空的**（对比枯叶的垃圾桶、红莲的答题门）。所以
不需要开关/推桥那一套，只有两条视线战要走。门在 `(31,21)`：站 `(31,22)` 朝上。

配方（`m10_cascade`）：

1. **答案是一株草**：Route 24 草丛（`(3,20)..(4,30)`）抓 **ODDISH**（草/毒；
   `gym` 那次抓到 L12，招式 `['ABSORB', 'SWEET_SCENT']`）。升级学招一律拒绝，
   所以 ABSORB 不会丢。
2. **顶到队首**：`party_lead` —— 场地队伍菜单的行是
   `SetPartyMonFieldSelectionActions` 拼出来的（SUMMARY + 这只怪自己的场地技 +
   SWITCH + ITEM + CANCEL），ODDISH 带着 SWEET_SCENT，所以 SWITCH 是**第 2 行**；
   行数不按招式算是随机失败（见 §四）。
3. **在 24 号路草地换练到 L16**（19 场，L12 → L16；每场它打头，经验全归它）。
   24 号路上的训练家会拦住你：扫过去之后钱 ¥288 → **¥2,000**，包里多了 **NUGGET**，
   进馆前在 Cerulean 商店把伤药补满。
4. **进馆**：馆内是"水池 + 环池走道"，**没有机关**（原作地图里就四个 NPC +
   两个雕像：Gym Guy `(7,16)`、**Luis `(10,12)` 朝左**、**Diana `(4,7)` 朝右**、
   Misty `(8,6)`，`coord_events` 是空的——对比枯叶的垃圾桶、红莲的答题门）。
   走道沿西侧车道 `x≈9` 上去，先撞上 **Luis**（HORSEA + SHELLDER）的视线，再是
   **Diana**（GOLDEEN）——她的视线（朝右 4 格）正好罩住 `(8,7)`；到 **`(8,7)`**
   停：**视线战会锁朝向**，"走到 (8,7)" 与"转身说话"必须分成两轮，否则 `face`
   失败；然后朝上按 A 挑 **Misty（STARYU L18 + STARMIE L21，带 SUPER_POTION）**。
   两条视线战由 `nav_to` 的 `battle_loop` 自己打完（所以日志里只留下 Misty 那行
   `[gym] LEADER MISTY`）。
5. **断言**：`FLAG_BADGE02_GET`、`FLAG_DEFEATED_MISTY`、`FLAG_GOT_TM03_FROM_MISTY`、
   包里 **TM03×1**、第一枚徽章仍在、徽章旗标总计 **2**。TM03 这条顺手当 M591
   "输给馆主不该拿 TM03"（`384db6c`）的**赢面回归**——赢面照拿，输面由
   `a_lost_leader_battle_does_not_hand_over_the_tm` 钉着。

## 四、本轮修的东西（全是 harness，**没有新引擎 bug**）

1. **`switch_in` 与第二只**（`6bee24c`）：战斗中把指定槽位换上场（带"空血槽会被
   换人页拒绝"的前置检查）；同批补上 `party_lead`、`item_price`、
   `grind_lead(item=…, avoid_grass=…)`、`catch_partner(species=…, run_from_others=…)`、
   `fight(moves=[…])`；`grind_lead` 的回血判断改成**整队**有人掉到一半就回中心。
2. **`party_lead` 的 SWITCH 行按招式算**（`1883365`）：原来写死"SWITCH 是第二行"。
   场地技会把行顶下去——ODDISH 的 SWEET_SCENT 让它在第 2 行，行按错时菜单会跑去
   "在野外用甜气"再回退，来回打圈（早几次跑里 ODDISH 有时能顶上去、有时 40 个回合
   动不了）。现在从状态里数这只怪的场地技个数：SWITCH 行 = 1 + 个数。
3. **道馆循环的三轮形状**（`e9adc75`）：`nav_to(8,7)` → 单独一轮 `face("up")`
   （视线战锁朝向时转身会失败，下一轮再拾起）→ 按 A；循环里 `clear_prompts`
   先清掉骑在场地菜单上的升级学招页。加上 `catch_partner` 的 `run_from_others`
   （没在找的野怪按 RUN 走，`battle_action("RUN")` 逃不掉也只是浪费一回合，
   下一轮再试）——Route 24 草地上 ODDISH vs ODDISH 的 ABSORB 消耗战就是这么
   绕开的（`battle_loop` 自己的 `used < potions` 药预算只用来兜底）。

## 五、为什么徽章链停在第二枚（用户拍板）

徽章链**到 m10 为止**，不往 m12（5 号路 → 6 号路 → 枯叶市）推。理由如实况：

- **成本在涨**：单次全流程已经 **500+ 秒**（M590 的 m09 一趟 169.6s，M591 的 m09
  144.3s，本轮 502.7s——多一条腿 + 两次练级）；再往上每一枚徽章都要新的练级点、
  新的抓怪与新的换练，harness 的墙钟时间还要涨。
- **慢变量都是这一轮暴露的**：白屏重试、练级时长、换练的成功率（场地技顶行）、
  视线战的时序——每一处都靠"跑一趟真局"验证，一趟 8-9 分钟。
- 剩下能显著提高保真度的工作**不依赖慢 harness**（脚本覆盖长尾、动画残留、音频、
  单打双打共用结算），下一刀去那里。

## 六、电池与测试

（数字见 `battery.log` 与本目录的四个 `*_report.json`；`content_report.json` 的
`engine_commit` 就是 `e9adc75`，playthrough 那条腿与 `/tmp/m592-g2` 逐条一致。）

- `content_regression.py`：**23/23**。
- `visual_oracle.py`：**21 场景**（18 个 0px + `summary_flip` 26px +
  `battle_move_anim` 223px = 0.5807% + `battle_move_anim_growl` 371px = 0.9661%，
  后两条 needs_review），校准 **3/3**。
- `playthrough_frlg.py`：**m01–m09 + m11 + m10 = 11/11 pass**，wall **504.1s**、
  553 场战斗、10 次白屏（`--strict` 未开，两条动画残留就是上面那 223/371px）。
- 语料：`verify_script_coverage.py` 对象 1217/1250 runnable（135 命令）、地图
  163/209/175、触发器 463/491、0 problems、注错校准 3/3；`verify_story_text.py`
  192 行 0 diff；`extract_* --check` 与 pokemon/trainers 数据 0 diffs。
- 本机测试：**app 1085 + data 271 = 1356** 全绿（0 失败；app 比 M591 的 1081 多
  4 条，来自期间别人的地图/引擎提交，本轮自己的改动全在 `scripts/` 里）。

## 七、仍未做

- **m12 与之后的徽章**：按拍板不做。南边 (26,32) 的砍树（CUT）仍是障碍。
- 战斗内用药**没有选怪页**（原作先开选怪页，端口直接作用在场上一只，
  `use_item_in_battle` 因此只收 `slot=0`）；Route 4 的跳台是写死的一处；
  M587/M590 的其余近似清单照旧。
- harness 仍是"真按键 + 整局重跑"，没有中途存档/回放（这也是徽章链停在这里的
  工程原因之一）。
