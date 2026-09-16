# M589：月见山的门与化石（m09 未接进里程碑，如实记录）

这一轮的目标是 **m09 = 月见山 1F → B1F →（化石二选一）→ 4 号路 → 华蓝市**，再往
m10（Misty）推。**m09 没做完**：化石、出洞、Route 4 → 华蓝三段都单独验过，
但连成一条"白屏能重来"的腿时还差一步。下面把做成的、验过的、卡住的分开写清楚。

## 一、做成了什么（已提交 `5300f69`）

- **月见山三层的门，一扇一扇量了出来**（拿端口的实时可达性表逐门 hop，不是猜的），
  写进 `exit_mt_moon` / `to_b2f_fossil` / `enter_mt_moon` 的注释：

      MtMoon_1F (5,6) <-> MtMoon_B1F (3,3)
      MtMoon_1F (19,14) <-> MtMoon_B1F (25,4)
      MtMoon_1F (31,16) <-> MtMoon_B1F (43,21)
      MtMoon_B1F (22,18) <-> MtMoon_B2F (25,21)   [B1F 西岛 -> 化石房]
      MtMoon_B1F (39,4)  <-> MtMoon_B2F (5,10)    [B1F 东岛 -> 化石房]
      MtMoon_B1F (17,5)  <-> MtMoon_B2F (31,11)
      MtMoon_B1F (26,36) <-> MtMoon_B2F (17,31)
      MtMoon_B1F (45,4)  -> Route 4 (32,5);  MtMoon_1F (18,37) -> Route 4 (19,5)

  三条**互相不连通**的洞内区域（`(3,3)+(22,18)`、`(25,4)+(17,5)`、
  `(43,21)+(26,36)`、`(39,4)+(45,4)` 各自成岛）就是这么 hop 出来的——这也说明了
  为什么"从洞里随便找个楼梯往下"会走到死胡同：**化石房的两个门只在 B1F 的西岛与
  东岛**，而通向 Route 4 的东岛门又和东岛只在同一条链上。走出洞的那条路是：
  化石房 → `(5,10)` → B1F 东岛 → `(45,4)` → Route 4。
- **化石二选一**：B2F (13,7)/(14,7) 的两颗化石，站在 `(13,8)` 朝上按 A，
  YES/NO 默认 YES → `DOME_FOSSIL` 进包 + `FLAG_GOT_DOME_FOSSIL` +
  `FLAG_GOT_FOSSIL_FROM_MT_MOON`（单点探针实测 ✓，见下）。
- **两处 harness 自愈**（都是这轮的白屏梯子撞出来的，值得留）：
  1. `nav_to` / `clear_prompts` 现在认 **`mode == "warp"`**：门/楼梯动画占着帧时
     不再判 "nav stuck"，等它演完再走。
  2. Route 4 **自己的宝可梦中心**接进 `to_mt_moon`：它的 `setrespawn`（M587）
     把"洞里白屏"的落点挪到洞口旁边，而不是走回 Pewter。

## 二、验过的（单点探针，都是实测）

| 步骤 | 结果 |
|---|---|
| B2F 化石对话 | `(13,8)` 朝上按 A → "Do you want the DOME FOSSIL?" → YES → `DOME_FOSSILx1` ✓ |
| B2F 化石房 → B1F 东岛 | `(5,11)` 朝上 → B1F `(39,4)` ✓ |
| B1F 东岛 → Route 4 | `(45,5)` 朝上 → Route 4 `(32,5)` ✓ |
| 1F 西口 → Route 4 | `(19,37)` 朝左踩上 `(18,37)` → Route 4 `(19,5)` ✓（注意这个门在
  地图南缘，**只能从侧面踩上去**，`enter_warp` 的"从下方进"在这块用不了） |
| 化石房 → 东岛长路 | `(13,12)` → `(44,24)`（东翼）→ `(30,11)` → `(31,11)` 这条
  102~75 格的路，BFS 与实走都通 ✓ |

## 三、卡在哪（m09 为什么没接进 `MILESTONES`）

`m09_cerulean` 的函数写完了（在 `playthrough_frlg.py` 里，注册那一行**故意没加**），
直线腿本身没问题；卡在**白屏梯子**上：

1. 进洞前先在 Route 4 中心回血（落点=洞口旁）✓ 这一步好了；
2. 但洞里打输/被磨死之后，"从 Route 4 中心 → 走回洞口 → 再下洞 → 走到化石房"
   这条重来的路线上，harness 还会掉链子：`enter_warp` 的 `expect_map` 断言在
   **白屏发生在半路**时会失败（状态读到的是新地图），重试几次后 `tries` 用尽。
   实测 5 次重试里通常能过 2~3 步，但很难一次走完整条腿。
3. 想过但没做完的两条路：(a) 先在一号层的草丛把 CHARMELEON 练到 L24
   （`grind_lead` 的 `recover` 要走"出洞→中心→回洞"，比别的地图贵）；
   (b) 把"白屏"做成 harness 的一等状态（`Game` 记一个 `whiteouts` 计数 +
   `nav_to` 认出 `mode == "warp"` 之后继续），让梯子不用靠断言失败来发现。

**没有碰引擎**：这一轮没发现新的引擎 bug（化石、门、Route 4 的行为都对）。
`content_regression` 的 `mt-moon-famechecker-page` 与 `game.rs` 的化石二选一测试
仍然覆盖着月见山的数据面。

## 四、数字

- 测试：app **1076** + data **271** ＝ **1347**（这一轮 +0；改的是 harness）。
- `verify_script_coverage.py`：对象 **1217/1250**、地图脚本 **175/209**、
  触发器 **463/491**、命令 **135**、special **57**（与 M588 相同——这一轮没动
  抽取器与资产）。
- 依赖表刷新到 `docs/regression-m589/dependencies.md`（M587 那份没动）：
  顶部与 M588 时基本一致，`map_script_2` 挡住 17；**被拒地图脚本 35 → 34**
  （M588 的 `GetPlayerFacingDirection` 落地后少了一条）。
- playthrough：注册的里程碑仍是 **m01–m08**，一趟 `status: pass`、
  wall **102.2s**、**113** 场战斗（m09 未注册，所以不进报告）。

## 五、下一刀

1. **把 m09 接上**：给 `Game` 加"白屏"一等状态（`whiteouts` 计数 + `nav_to`
   在 `mode == "warp"` 后继续），再让 `m09_cerulean` 的梯子用它；或者先在
   1F 草丛把等级垫到 L24 再一口气走完。
2. m09 一绿就按同一套路做 **m10 = 华蓝道馆（Misty / 蓝色徽章）**：馆里有
   Picnicker Diana 与 Swimmer Luis 的 sight 线（`cerulean_gym_misty_battle`
   里已经写过怎么走），Misty 的 STARYU L18 / STARMIE L21 对单只火系是硬仗 ——
   要么练到 L28+，要么在 24/25 号路抓一只草/电（那就先要一条"扔球"的
   harness 原语：`A -> BAG -> POKé BALL -> 目标`，端口 M545/M546 的背包流程在）。
3. m11 = 华蓝市对手伏击（进城西侧 (22..24,6) 的 coord 触发）——它在自然顺序上
   其实**先于**道馆。
