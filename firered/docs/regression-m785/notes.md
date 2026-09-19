# M785 — 金黄四道闸、格斗道场、枯叶船票闸回语料

继续 M784 的做法：把"整张图的坐标行都是原作脚本、端口却在手写"的三组接进执行层。

## 一、原作执行层（照抄用）

- **金黄四道闸**（`Route5_SouthEntrance` / `Route6_NorthEntrance` / `Route7_EastEntrance` /
  `Route8_WestEntrance`，各三格）：`setvar VAR_TEMP_1, 0/1/2` + 玩家原地转向 +
  `waitmovement 0` → `…_GuardTrigger`：`goto_if_set FLAG_GOT_TEA` 走茶分支
  （`removeitem ITEM_TEA` → 走到守卫面前 → "Thanks, I'll share this TEA with the other
  guards" → **`setvar VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES, 1`**），否则
  "Gee, I'm thirsty…" → `Movement_BlockPlayerEntry`（各闸方向不同：Route8 是 `walk_right`）。
  注意：**闸读的是 `FLAG_GOT_TEA` 旗标，花的是背包里的 TEA**——茶女脚本同时给两者。
- **格斗道场**（`SaffronCity_Dojo/scripts.inc:3-19`，两格）：`setvar
  VAR_MAP_SCENE_SAFFRON_CITY_DOJO, 1` + 空手道大师原地转向 + `releaseall`（战斗是他自己的
  对象脚本，靠这张 var 武装）。
- **枯叶船票闸**（`VermilionCity/scripts.inc:174-216`，四格）：`CheckTicket{Left,Right}` →
  `…_CheckTicket`：水手与玩家互转 → `VAR_MAP_SCENE_VERMILION_CITY == 3` 时走**后日谈的
  七岛航线**分支（Rainbow/Tri-Pass 选择），否则问票：`FLAG_GOT_SS_TICKET` 有则"闪票 + 上船"
  并 `setvar VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER, 1`，没有则拒绝 + `WalkUpPier`
  （`walk_up`一格，`data/scripts/seagallop.inc:118-123`）；另两格 `ExitedTicketCheck`
  在离开该行时把检查重新武装。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script` | 三组都走手写（闸是 `bag.count("TEA")` 分支、道场只设 var、船票是拼出来的两句） | 各加一条地图闸走编译触发表；手写分支留作兜底 |
| 测试 | `tea_opens_saffron_gates` 用背包里的 TEA 当闸、`vermilion_ticket_check` 断言被推回南边一格 | 改成原作语义：闸读 `FLAG_GOT_TEA`、拒绝把玩家推到 (22,32)（`walk_up` 一格）、闪票后 var 被武装；两条都改成驱动整场语料 |

## 三、抓出来的偏差

1. **茶闸读的是旗标不是道具**：端口旧分支看 `bag.count("TEA") > 0`，原作是
   `goto_if_set FLAG_GOT_TEA`（脚本再把道具 `removeitem`）。只带茶不给旗标会被原版拒绝。
2. **船票闸的"推回去"方向**：端口的 `push_player_back(Up)` 把玩家推回南边一格；原作的
   `WalkUpPier` 是 `walk_up`——**往码头里面推一格**（(22,33) → (22,32)）。
3. 接上船票闸顺带解锁了**后日谈的七岛航线分支**（`VAR_MAP_SCENE_VERMILION_CITY == 3`）。

## 四、留着的差距

1. 手写兜底保留（与 M768-M784 同一政策）。
2. 七岛航线的 `special DrawSeagallopDestinationMenu` / `DoSeagallopFerryScene` 尚未实现，
   走到那条分支会在那里报缺口（下一轮可做）。

## 五、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
