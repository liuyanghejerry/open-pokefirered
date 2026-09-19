# M791 — m13 通流程：华蓝市南出口、地下通道、圣安奴号与秘技 01

M788 把 m13 挂起时的结论是「华蓝市主体到不了南边，只能走砍树那条道，而砍树要
本轮才拿到的秘技 01」。**游戏里不是这样**：城南那棵砍树是**近路**，正路是那间
被火箭队洗劫的房子（`CeruleanCity_House2`）后墙的洞——从洞出去到房后的院子，
再经 x = 35..40 的走廊、rows 18..19 的口袋、x = 39,40 的竖巷下到城南带与
Route 5。这一轮把路线走通，m13 进回归、通流程基线推到 **13/13**，并在端口里
钉了一条单元测试防止这个结论再被推翻。

## 一、原作事实（这次是怎么查的）

M788 的结论是「华蓝市主体到不了南边，只能走砍树那条道」，于是把 m13 挂起。这一轮
先按它的走法复核了一遍，**复核也支持它**：拿端口的 `GameMap`（碰撞位段直接来自
ROM 的地图数据）做 BFS，row 32 确实只有三格可走 —— (26,32)（砍树对象所在的格）
与 (39,40)；而 (39,40) 那条竖巷的北端只通到 rows 18..19 的口袋，口袋再往西被
x = 28..34 的墙封死。砍树格被树的对象占着，于是「城里 → 南边」在地形上只有树道。

但**玩法事实**不是这样。Bulbapedia 的 Route 5 条目写得很清楚：Gen I/III 里
Route 5 有两条进法 —— 「用 CUT 砍掉城南那几棵可砍的树」，**或「从那间被火箭队
洗劫的房子绕出去」**（"or by going around the city from the house attacked by the
Team Rocket Grunt"）。那间房子就是 `CeruleanCity_House2`：

| 事实 | 出处 |
|---|---|
| 华蓝东北那间被抢的房子（门被警察堵着，见过 BILL 后才让开） | 原作 `CeruleanCity_OnTransition` 在`FLAG_GOT_SS_TICKET` 没置位时把 `LOCALID_CERULEAN_POLICEMAN` 挪到 (30,12)——正好堵在门口 |
| 房子后墙的洞是**里面的一格 warp**：室内 (4,1) → 外面的 (31,8) | `CeruleanCity_House2/map.json` 的 `warp_events[3] = (4,1) dest_warp_id 9`，而华蓝城 `warp_events[9] = (31,8)`（两者互为 pair） |
| 洞外是**房后围起来的院子**（rows 5..7，x = 30..38），再往南经 x = 35..40 的走廊、rows 18..19 的口袋、x = 39,40 的竖巷下到城南带 | 端口的地图数据（与 ROM 的 `data/layouts/CeruleanCity/map.bin` **逐字节一致**，本轮核对过） |
| 城南带再往南就是 Route 5（下连接，offset 0） | `CeruleanCity/map.json` 的 connections |

所以砍树那条道是**近路**（正是 Slowbro/Lass 在拿票前堵住的那格），而城里到城南的
正路是**房子后墙的洞**。M788 漏的是这条：它把地形 BFS 的结果当成了玩法结论。

实走验证（调试协议，全部真按键）：

```
CeruleanCity (31,13) → nav (30,12) → 进 (30,11) 的门 → House2 室内
  → nav (4,2) → 出 (4,1) 的洞 → CeruleanCity (31,8)（院子）
  → nav_to(29,38)（经走廊 / 口袋 / 竖巷）→ 向下踏一格 → Route5 (29,0)
```

## 二、端口改了什么

`scripts/playthrough_frlg.py`（只有这一个文件）：

| 位置 | 之前 | 现在 |
|---|---|---|
| `MILESTONES` | 12 条，m13 未注册 | 加 `m13_captain_hm01`，13 条 |
| m13 | `m13_captain_hm01` 是空壳、正文放在未注册的 `_m13_draft` | 正文拆成三段可独立驱动的 helper：`m13_cerulean_south_lane` / `m13_underground_to_route6` / `m13_vermilion_to_captain`，`m13_captain_hm01` 串起来 |
| `cross()` | 是 `_m13_draft` 里的闭包 | 提到模块级（`cross(g, tile, direction, target)`），m13 的两处接缝与将来的腿共用 |
| 南出口 | 「走 (20,35) 的台阶跳下」（走不通） | 经**被劫房子的洞**：`nav_to(30,12)` → 进 (30,11) → 室内 `nav_to(4,2)` → 出 (4,1) 的洞（落在院子 (31,8)）→ `nav_to(29,38)` → 向下踏一格跨上 Route 5 |
| 港口闸 | `nav_to(22,33)` → `face("down")`（在 lockall 的场面里必然失败） | 站在 (22,32) 原地**向下**踏一格触发 `VermilionCity_EventScript_CheckTicketLeft`（水手的问询 + 亮票 + `setvar VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER, 1`），再向下踏一格上 (22,34) 的跳板 warp |
| 船内 | `nav_to(3,8)`（目标是 warp 格，规划器不会走上去） | 直接 `enter_warp(g, (3,8), "up")` 上 2F |
| 2F 对手 | 只 `page_scene` 等对白（实战里他要开打） | 按 m11 的写法驱动：`in_battle_chain` → `battle_state` → `fight(...)`，直到场面交还（`trainers` 计数增加 + 地图仍在本层） |
| 船长 | 原样保留（`(5,5)` 对大木… 对船长按 A，`page_scene` 收 HM01） | 同上 |

`crates/firered-app/src/game.rs` 加一条单元测试
`cerulean_reaches_route5_through_the_burgled_house_hole`：先验证树道走不通
（树的对象挡着 (26,32)），再走一遍正路——进 (30,11) 的门、出室内 (4,1) 的洞、
落在院子 (31,8)，沿 x = 35..40 的走廊 / rows 18..19 的口袋 / x = 39,40 的竖巷
逐段南下，最后从城南带跨到 Route 5。

## 三、测试与电池

- `cargo test -p firered-app --lib`：**1223 passed / 0 failed / 5 ignored**（+1 新用例）
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**13/13**（514 s；m13 段：华蓝城里 → 进被劫房子的门 → 出后墙的洞 →
  院子 → 走廊/口袋/竖巷 → 城南带 → Route 5 → 地下通道 → Route 6 → 枯叶港 →
  船票闸 → 1F/2F → 2F 对手战 → 船长 → **HM01**）
- 审计三件套不变（本轮不动脚本/资产）：`--check` up to date、1233 runnable、gap 17、校准 4/4

## 四、留着的差距

1. 这条腿只到**拿到秘技 01**：还没做「用砍树打开近路」的验证（树道的通行是
   对象被 `removeobject` 之后，`FLAG_TEMP_13` 那条链在 M773 的碎岩家族里，
   砍树本身更早就有），也没做船内的其余对手/道具。
2. 圣安奴号的**下层与离港**（船长剧情之后船开走、枯叶道馆那块）还没有腿；
   下一个自然里程碑是枯叶道馆（Lt. Surge）或 Route 11。
3. `docs/regression-m788/notes.md` 的结论已作废——那份笔记保留原样作为当时的
   记录，本条笔记是它的更正；更正后的判据是**玩法事实**（Bulbapedia 的 Route 5
   条目 + 房子后墙的洞这条 warp），不是地形 BFS —— 地形只说明「没票没斩时哪条道
   看着像唯一的」，不能推出玩法路线。
4. 顺带记下这次的两条排查手法（可复用）：把 `assets/maps/<map>/map.bin` 与参考
   仓库的 `data/layouts/<map>/map.bin` 做**逐字节比对**（本轮确认一致，排除了
   资产转写的嫌疑）；以及用调试协议的 `get_map` 网格 + `nav_to` 直接问「这一步
   能不能走到」，比读 ASCII 网格可靠得多。
