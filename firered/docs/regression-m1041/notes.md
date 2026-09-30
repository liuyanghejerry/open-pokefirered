# M1041 —— 连续游玩 m19：宝可梦塔 → 富士 → **POKé FLUTE**

日期：2026-09-30。仓库 HEAD `81c257ce`（M1040 已提交，工作树干净）。作业单：用户点名第 3
条（*把连续游玩延伸下去*）的下一格，接 m18（结束时玩家在 `RocketHideout_B4F (20,4)`，
包里有 SILPH SCOPE）。

**一句话**：新增 **m19（`m19_poke_flute`）+ 3 个子边界**（`m19a_out` / `m19b_lavender` /
`m19c_tower`），把"出火箭队地下室 → 彩虹市 → 7 号路 → 地下通道 → 8 号路 → 紫堇镇 →
宝可梦塔 1F..7F（2F 的对手战、6F 的幽灵）→ 7F 的三个火箭队员 → 富士 → POKé FLUTE"
整条链写进驱动器。这一段照出 **一处端口保真缺口**（塔顶富士是端口手写的分支，缺
`FLAG_RESCUED_MR_FUJI`）与 **两处驱动侧的关卡事实**（塔顶不设边界就走不完；5F 的净化区
是塔里唯一（也是白屏的）治疗点）——§5。

## 1. 这一段的分支点与配方

### 1.0 起点（m18 末态）

玩家在 `RocketHideout_B4F (20,4)`。档里的队伍 **CHARIZARD L40（116 血上限、当时 28 血）**
+ ODDISH 19 / RATICATE 22 / PIDGEY 13；包里 `POTIONx4` / `ANTIDOTEx4` / `LIFT_KEY` /
`SILPH_SCOPE` / 一堆 TM，钱 18616。**没有 REVIVE，也没有比 POTION 更强的瓶子** ——
这条腿的第一件资源账就出在这里（§4.2）。

### 1.1 出地下室（`m19a_out`）

| 事实 | 证据 |
|---|---|
| 电梯垫在 B4F (20,23)，站位 **(20,24)** 面朝上按上 | M1038 §5 的 `hideout_lift(g, "B4F"/"B1F")` |
| 轿厢选 **B1F**（列表行 0），出垫 (2,5) 落 B1F **(24,25)** | 同上（M1038 泛化过的双向电梯） |
| B1F 落点 → 北上：**(24,26) → x20 列**（barrier 通道 (20..21,19..21) 已开，Grunt5 在 m18 的尾巴里倒下）→ B1F 北半 → **(13,2)** 按左踩 **(12,2)** 上游戏厅 | `b1f_to_gamecorner`（M1038 新增）；离线洪泛见 M1038 §5 |
| 游戏厅 → 彩虹市：踩 (9,13) 的南箭垫出 **(34,21)** | `gamecorner_to_celadon` |

B1F 的走廊到北半只有那条屏障通道（M1038 的洪泛：281 格一坨），所以这一段**必须先有
Grunt5 的败北**——m18 的尾巴保证了它。

### 1.2 彩虹市 → 紫堇镇（`m19b_lavender`）

新件的方向是 **m16 的镜像**（m16 从紫堇去彩虹）：

```
CeladonCity (59,13) → Route7 (0,3)        celadon_to_route7（m17 的老件）
Route7  (7,15) 按上 → UndergroundPath_WestEntrance (6,8)      [门格 (7,14)]
WestEntrance (7,5) 按上 → UndergroundPath_EastWestTunnel (3,4)
EastWestTunnel (75,3) 按右 → UndergroundPath_EastEntrance (7,4)   [洞的东端 (76,3)]
EastEntrance (6,7) 按下 → Route8 (13,4)                        [垫子 (5..7,8)]
Route8 (70,10) 按右 → LavenderTown (1,10)     route8_to_lavender（新）
```

* Route 7 的西门 (7,14) 从 **(7,15)** 进（`take_door` 的 approach），东门 (15,10) 是萨哈那侧
  （m17 走的）；
* 地下通道是 80×7 的走廊，西端 (3,4)、东端 (76,3) 各一个 `MB_*_STAIR_WARP`；
* **8 号路西行必须 `avoid=False`**：路上的训练家（Julia/Rich/Glenn/Paige/Ali…）的视线
  把 BFS 的唯一走廊封死——leg1 的 `walk(70,10)` 花了 **900 次重规划**才走"直接穿过去"
  那条兜底路（日志里那行 `[road] the sight lines close (70,10) … walking through`）。
* 出彩虹前先在**彩虹中心**治一次（`celadon_center`），出紫堇后进**紫堇中心**再治一次
  （`heal_at_center(g, (6,5), "up", …, stand=(7,4))`，门格 (6,5) 不是垫子 (6,6)，M1037 §5.1）。

### 1.3 宝可梦塔（`m19c_tower` → 里程碑）

七层，楼梯在楼层间**左右交替**（离线量过，`/tmp/m1041/probe/tower_route.py`）：

| 层 | 上楼梯 | 站位（approach） | 按 | 落点 |
|---|---|---|---|---|
| 1F | (18,9) beh 0x6C | (18,10) 下方 | 上 | 2F (18,10) |
| 2F | (4,10) beh 0x6D | **(4,9) 上方** | **下** | 3F (4,10) |
| 3F | (18,10) beh 0x6C | (18,11) 下方 | 上 | 4F (18,10) |
| 4F | (4,10) beh 0x6D | (4,11) 下方 | 上 | 5F (4,10) |
| 5F | (18,10) beh 0x6C | (18,11) 下方 | 上 | 6F (18,10) |
| 6F | (11,16) beh 0x6D | (11,15) 上方 | 下 | 7F (11,16) |

* **楼梯是"踩上去就换图"的 standing warp**（`is_standing_warp` 覆盖 0x60..0x6F，
  `game.rs:586`）：所以 `tower_stair` 是"走到 approach → 按一次 → 校验目标图 + 落点"，
  与 m18 的电梯/楼梯同形。
* **2F 的楼梯必须从上方进**：`NAV_BLOCKED = set("#lwa~")`（`frlg.py:92`）把带 warp 事件的
  格子当不可走，而 2F 的 (4,11) 那个小口袋**只有穿过 (4,10) 楼梯本身才到得了**（离线：
  把 (4,10) 封掉后 (4,11) 不可达）。作业单里"从下方按上"的写法在这里会走死。
* **2F 的对手战不可绕**：他的两条走路触发格 (17,5)/(16,6) 是 2F **东厅与西侧楼梯之间
  唯一的连接**（离线：把 (16,6) 封掉后 (4,9) 不可达）。`tower_rival` 站到 (18,6) 的
  角落（row 6，不碰两条触发格），再**按两次左**走到 (16,6)：`press` 一次只走一格
  （leg1 的教训：按一次 + `step(40)` 只到 (17,6)，循环于是在 (18,6)↔(17,6) 之间打转）。
* **6F 的幽灵**（`PokemonTower_6F_EventScript_MarowakGhost`）的触发格是 (11,15) 与 (12,16)，
  正是通往 7F 楼梯 (11,16) 的**唯一两个邻居**（第三个邻居 (11,17) 是只有楼梯本身打得开的
  死角）⇒ 幽灵是硬关卡。端口的分支（`game.rs:24443`）：**包里有 SILPH SCOPE** →
  `setwildbattle SPECIES_MAROWAK, 30` + `StartMarowakBattle` + 置
  `VAR_MAP_SCENE_POKEMON_TOWER_6F=1` + `story_flags` 的 `marowak_calmed`；**没有** →
  "A ghostly figure blocks the way! The SILPH SCOPE would reveal it…" 并把玩家推回去。
  驱动侧要**先把战斗的对手读出来**：`tower_ghost` 先 `nav_to` 到 (12,15)（**把两条触发格
  用 `extra_blocked` 封掉**，路线 (11,14)→(12,14)→(12,15)），再按"下"自己踩触发格——
  否则触发格会在 `walk` 里点火，`road_battle` 把整场打完后 `foe` 就读不到了（leg2/3 的
  "the ghost's own fight was None"）。
* **7F**：富士在 (11,4)，站位 (11,5)。三个火箭队员 (9,6)/(9,10)/(13,8) 的视线横过 x11 走廊，
  所以上行路自己会开战；**没被走廊抓到的那个要搭话**（M1038 §8.1 的教训：有几个 movement
  type 不开视线）——`tower_seven` 按"计数涨了没有"判定（`FLAG_DEFEATED_*` 不在状态里）。
  富士自己的行会把玩家 warp 进**志愿者小屋 (4,7)**，小屋的富士 (3,3) 给琴（站位 (3,4)）。
* **5F 的净化区**是塔里唯一的治疗点，也是**白屏的醒来点**（`VAR_TEMP_1` 的 3×3 触发格
  跑 `HealPlayerParty`，(9,8) 那格把它重新武装）。`tower_purify` 在队长打不动下一段时
  才下到 5F 走一趟（`party_fit` 合格时零开销）；自由格用 **(11,8)**，因为 (11,9) 是
  Cleanse Tag 那个球的身位（leg7 的 `nav_to(11,9) failed after 40 replans`）。

## 2. 驱动改动（每一处 + 理由）

改动：`scripts/playthrough_frlg.py`（新腿 + 1 组常量 + 10 个新件）。**m01–m18 一条断言没动**
（`git diff` 里那 18 段的旧 `require(` 行一条没删）。

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `MILESTONES` / `MILESTONE_FNS` / docstring | 加 **`m19_poke_flute`** | 表是单一真源 |
| 2 | `SUB_BOUNDARIES` | 加 m19 的 **3 个子边界**（出地下室 / 紫堇镇 / 塔的 6F） | 这条腿有四段长走（§3） |
| 3 | `TOWER_STAIRS` / `TOWER_GRUNTS` / `TOWER_*` 常量 | 塔的楼梯表（含 approach 与方向）、7F 三人的搭话位 | §1.3 的逐格量测 |
| 4 | `tower_floor` / `tower_kit` | 楼层号；"包里真有的那个瓶子" | 起点档只有 POTION（§4.2） |
| 5 | `tower_field` | 塔自己的场地循环（= `hideout_field`，名字归这条腿） | 与 m18 同形 |
| 6 | `tower_step` | `walk(..., avoid=False)` 的薄包装 + 白屏 mark | 塔的走廊就是视线的形状，绕不开 |
| 7 | `tower_gate` / `tower_stair` / `tower_climb` | 城门 / 一层楼梯 / 1F→6F（幂等：已过的楼层跳过） | 白屏梯子与"边界起跑的段"都要它 |
| 8 | `tower_rival` / `tower_ghost` / `tower_purify` / `tower_seven` / `house_flute` | 2F 对手、6F 幽灵（读 foe 的写法见 §1.3）、5F 净化区、7F、小屋的琴 | —— |
| 9 | `route8_to_lavender` / `celadon_to_lavender` | 彩虹→紫堇的短途（m16 的镜像） | §1.2 |
| 10 | `m19_poke_flute` | 这条腿 + 3 个子边界 + 白屏/Replan 双梯子 + 收尾的中心治疗 | 收尾治疗是给**下一段**的队伍（§4.2） |
| 11 | `m18_silph_scope` 的白屏梯子 | 重试前先把"回大路"的件走到**自己的切点**为止（`boundary_index(resume)`） | 并行门照出来的第二处（§5.8）：段只跑切点之后的件，白屏醒在中心时那些巷子会被走到错的图里 |

**明确没改的**：m01–m18 的断言、等级目标、`--output` 判定口径、
`--checkpoints`/`--from`/`--until`/子边界的语义（第 11 行只动 m18 的**重试路径**，
成功路径一行没变 —— 33 个档不受影响，§5.8）。**没动 `crates/`**（§5 的缺口是报出来的，
不是修的）。

## 3. 抓档与并行

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1041/capture-linear        # 线性，19 个里程碑 + 14 个子边界
python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --plan auto \
  --output /tmp/m1041/parallel2             # 重抓之后再跑；门控 19/19
```

**为什么必须重抓**：m19 的三个子边界档案不存在，`--plan auto` 的切点会落在
`m19a_out`/`m19b_lavender`/`m19c_tower` 上，没有档那些段跑不起来；而且 m19 改了
m18 之后的状态（多了琴、多了 SUPER_POTION 的采买），档的 sha256 会跟着动。

### 3.1 重抓那趟（2026-09-30 17:06 结束）

**PASS、19/19、484 战 / 17 白屏、1911.1 s（31.9 分）**；`scripts/playthrough-checkpoints/`
里 **33 个档**（19 里程碑 + 14 子边界）+ manifest（`engine_commit 81c257ce`、
`captured_at 2026-09-30T17:06:29+08:00`、`status pass`）。m19 自己的逐档时间
（manifest 的 `leg_seconds`，只算走位、不含段自己的 boot）：

```
m18_silph_scope 46.7 → m19a_out 2.8 → m19b_lavender 8.7 → m19c_tower 19.1 → m19_poke_flute 19.0
```

档的落点（manifest 的 `map/x/y`）：`m19a_out` = `CeladonCity (34,22)`（游戏厅门口）、
`m19b_lavender` = `LavenderTown (0,10)`（8 号路那头刚踩过界）、`m19c_tower` =
`PokemonTower_6F (18,10)`（刚从 5F 上来）、`m19_poke_flute` = `LavenderTown (6,5)`
（中心门口）。sha256 与旧集**全数不同**（引擎 `b442a606` → `81c257ce`，且这一段的状态
本身也变了）。

### 3.2 并行（`--plan auto`）

计划 **10 段**（`--list` 的切点来自 manifest 的逐档时间：m19 那三段走位一共 49.6 s，
`--budget 240` 下不需要切在 `m19a/b/c` 上，所以 `seg10` 是 `m18b_lift_key → m19_poke_flute`
一整段），唯一 `[warn]` 还是老的 `seg07_m10c_grind`（505 s 估计，m10 那条腿没有别的
子边界可切）。**第一趟（`/tmp/m1041/parallel`）红在 `seg10`**：见 §5.2 —— 修掉之后的
第二趟（`/tmp/m1041/parallel2`）**19/19**，见 §6。

## 4. 跑过的趟

单腿命令：

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --from m18_silph_scope --until m19_poke_flute --output /tmp/m1041/legN
```

| 趟 | 墙钟 | 红点 | 修法 |
|---|---|---|---|
| leg1 | 145.8 s | 2F 的对手没打：从 (18,6) 按一次左只走到 (17,6)，循环在 (18,6)↔(17,6) 打转 | **按两次左**（`press` 一次一格，§1.3） |
| leg2 | 40.4 s | 幽灵那一战读不到对手（`foe None`）：触发格在 `walk` 里点火，`road_battle` 把整场吃掉了 | 先等 `mode` 变成 `battle` 再读（leg2 的修法**不够**，见 leg3） |
| leg3 | 38.3 s | 同上；而且队伍在塔里白屏过一次（`battle_loop` 拿不到瓶子 —— 档里只有 POTION） | ①`tower_kit`：只报包里真有的瓶子；②`lavender_mart(super_potions=5)`：进塔前在紫堇补给（m16 的老写法） |
| leg4 | 38.2 s | 同上（`foe` 还是 None）：**触发格是 `walk` 踩的**，读 `battle` 的那个分支根本没进 | `tower_ghost` 自己走（`extra_blocked` 封掉两条触发格）到 (12,15)，再按"下"点火 |
| leg5 | 48.4 s | 幽灵打完了（`MAROWAK L30` ✓），但**白屏醒在 5F**，梯子重跑时 `celadon_to_lavender` 报"没有路" | `to_lavender` 认得"已经越过它"的局面（塔里/小屋里时只补边界，不走回头路） |
| leg6 | 61.5 s | 全流程走通、**拿到琴**，只红在断言：`FLAG_RESCUED_MR_FUJI` **没被置位** | 端口缺口（§5）：断言换成"小屋的琴（`FLAG_GOT_POKE_FLUTE` + `poke_flute`）+ `marowak_calmed`" |
| leg7 | 46.0 s | 7F 前的补血下到 5F 时 `nav_to(11,9) failed`（那是 Cleanse Tag 球的身位） | 自由格改 **(11,8)** |
| **leg8** | **66.7 s** | **PASS（exit 0）**：32 战 / 1 白屏，落点 `LavenderTown (6,5)`，包尾 `['SILPH_SCOPEx1','POKE_FLUTEx1']`，trainers 85、dex [65,7]、party `[('CHARIZARD',43,123),…]` | —— |

### 4.1 leg8 的关键原始输出

```
  [tower] the 2F rival is down: trainers 74, money 16496
  [tower] 6F's ghost is calmed (MAROWAK L30, the SILPH SCOPE in the bag): dex [63, 7], …
  [tower] 5F's purified zone: [('CHARIZARD', 0), ('ODDISH', 48), …] -> [('CHARIZARD', 121), …]
  [tower] attempt 1/3: whiteout: the party fainted, back at ('PokemonTower_5F', 10, 8) — back onto the road
  [tower] 6F's ghost is already calmed
  [tower] 7F's Rockets are down (1 of them fought here): trainers 85, money 22064
  [tower] Mr. FUJI is out of the Tower (the house at (4,7))
  [tower] the POKé FLUTE: money 22064, bag [..., 'POKE_FLUTEx1'], party [('CHARIZARD', 43, 46), …]
[ok] m19 at LavenderTown (6,5) t=66.7s
{"status": "pass", …, "battles": 32, "whiteouts": 1, "wall_seconds": 66.7, "segment": {"from": "m18_silph_scope", "until": "m19_poke_flute", …}}
```

`5F's purified zone: [CHARIZARD 0] → [121]` 这一行是这一段最有说服力的一格：**净化区把一只
倒下的队长治满了** —— 塔的七层里没有第二个治疗点，而白屏就醒在这儿。

### 4.2 资源账（这一段花了什么）

* 起点：钱 18616、`POTIONx4`、**没有比 POTION 更强的瓶子**；
* 进塔前在紫堇商店补给 **SUPER_POTION ×5**（`[tower] the Tower's own kit` 那一行：买完钱
  16496、包尾 `SUPER_POTIONx5`），进塔时队伍满血；
* 塔里共 **12 个训练家**（`trainers 73 → 85`：2F 的对手、各层的 Channeler、7F 的三人）
  ＋ 若干野生怪 ⇒ leg8 的 `battles 32`；白屏 1 次（醒在 5F 的净化区）；
* 终点：钱 **22064**、trainers **85**、dex **[65, 7]**、包里多 **POKE_FLUTE**；
* 收尾在紫堇中心再治一次（**给下一段的队伍**：m19 的档就是下一段（西尔佛）的起跑线）。

### 4.3 稳定字段

m19 的终点（单腿）：`LavenderTown (6,5)`（中心门口）、bag 尾
`['SILPH_SCOPEx1', 'POKE_FLUTEx1']`、trainers 85、dex [65, 7]、money 22064、
party `[('CHARIZARD',43,123),('ODDISH',19,48),('RATICATE',23,63),('PIDGEY',14,37)]`。
线性/并行的对拍见 §6。

## 5. 照出来的坑

1. **端口缺口：塔顶的富士是手写分支，`FLAG_RESCUED_MR_FUJI` 永远不置位**（保真缺口，待查）。
   `crates/firered-app/src/game.rs:77290`：

   ```rust
   if self.npcs[i].script == "PokemonTower_7F_EventScript_MrFuji" {
       if self.story_flags.iter().any(|f| f == "marowak_calmed") {
           self.clear_flag("FLAG_HIDE_POKEHOUSE_FUJI");
           self.enter_map("LavenderTown_VolunteerPokemonHouse", 4, 7);
       } else if let Some(text) = … { … }
       return;
   }
   ```

   而 ROM 的 `PokemonTower_7F_EventScript_MrFuji`（`assets/scripts/objects.json` 里
   runnable）是 **`setflag FLAG_HIDE_TOWER_FUJI` + `clearflag FLAG_HIDE_POKEHOUSE_FUJI`
   + `setflag FLAG_RESCUED_MR_FUJI` + `msgbox` + `warp`**：端口只做了其中的 clearflag 与
   warp。后果：
   * `LavenderTown_House1_EventScript_CooltrainerF`、`LavenderTown_VolunteerPokemonHouse_
     EventScript_Youngster`、`SaffronCity_EventScript_DoorGuardGrunt`（`goto_if_set
     FLAG_RESCUED_MR_FUJI`）都读它 —— 前两个是台词，第三个端口另有 `marowak_calmed`
     的闸（`game.rs:31390`，所以**下一段（西尔佛）的门是开的**）；
   * 塔顶的富士**不会被 `removeobject`/置旗**（`FLAG_HIDE_TOWER_FUJI` 没置），再上 7F 找
     他还是一次 warp（幂等，但不保真）。
   本片**没动 `crates/`**：断言只挑端口真会写的（`marowak_calmed`、`FLAG_GOT_POKE_FLUTE`、
   `poke_flute`、琴在包里、小屋的富士在场），并在 `m19_poke_flute` 里写了 NOTE 指向本节。
2. **`press` 一次只走一格**：`g.d.press(dir)` 排一次按键（一格 ≈16 帧），想横穿两格要按
   两次（leg1：按一次 + `step(40)` 只到 (17,6)）。M1038 的"`press` 只是排队"是同一类账。
3. **触发格不能在"走位"里点火**（驱动侧，本片最贵的一课）：6F 的幽灵触发格就在通往楼梯的
   必经路上，如果让 `walk` 走过去，`road_battle` 会把整场打完、对手名字就没了。要断言的
   战斗必须**自己踩触发格**，并且 `nav_to` 时用 `extra_blocked` 把触发格封掉。
4. **`NAV_BLOCKED` 把楼梯/箭头格当墙**（`frlg.py:92`）：所以"楼梯的 approach"不总是它下
   面那格 —— 2F 的 (4,11) 只有穿过楼梯本身才到得了（§1.3）。新段的楼梯表要**离线洪泛先
   验一遍 approach 可达性**。
5. **塔里白屏醒在 5F 的净化区**（不是镇上的中心）：白屏梯子里的"回大路"件必须认得这个
   局面（leg5 的 `m19 has no road from ('PokemonTower_5F', 12, 9)`）。
6. **`FLAG_DEFEATED_*` 不在状态里**（M1038 §8.1 的老账）⇒ 7F 的三个队员只能按
   `trainers` 计数涨没涨来判定"打掉了没有"；`npc_at` 只能当提示（视线会把人从自己的格子
   上带走）。
7. **档里的瓶子可能是 POTION**：`ROAD_POTION = "SUPER_POTION"` 而 m18 的档里只有
   `POTIONx4` ⇒ `road_battle(item="SUPER_POTION")` 一滴都喝不上（leg3 的白屏）。
   `tower_kit` 的规矩：**报包里真有的瓶子**（`road_item`），并在进塔前补给。

### 5.8 并行门照出来的第二处：m18 的白屏梯子不认得"越过了自己的切点"

**现象**（本片第一趟并行，`/tmp/m1041/parallel/segments/seg10_m19_poke_flute.log`）：

```
[ckpt] segment starts from …/m18b_lift_key.json (21817 bytes)
  [hideout] attempt 1/3: whiteout: the party fainted, back at ('CeladonCity_PokemonCenter_1F', 7, 4) — back to the road
{"status": "fail", "error": "m18_silph_scope: AssertionError: the right press at (3, 3) never landed on (4, 3):
 at ('CeladonCity_PokemonCenter_1F', 3, 3); the tile ahead reads '#' …", "wall_seconds": 6.5}
```

**根因**（m18 的驱动侧，M1037 的老代码）：`--from m18b_lift_key` 的段只跑 `leg_parts` 里
**在切点之后**的那一件（`back_to_the_lift`），而"回大路"的那两件（`road_to_poster`、
`down_to_the_lift_key`）被**跳过**了。段的第一趟在 B3F/B2F 的巷子里被火箭队的视线打白屏
→ 醒在彩虹中心 → 梯子重跑 `back_to_the_lift` → `hideout_lane(HIDEOUT_BACK)` 的第一跳是
B4F 西半的 **(3,3)**，而玩家此刻在**彩虹中心**：`(3,3)` 在中心的网格里也是地板，
`(4,3)` 却是墙 ⇒ `the right press at (3,3) never landed on (4,3)`。
（线性跑不会踩到：`resume=None` 时所有件都会重跑，第一件就负责回大路。）

**修法**（`playthrough_frlg.py` 的 `m18_silph_scope` 梯子，只动重试路径）：

```python
        # The wake-up is a Poké Center, and a segment resuming at one of the
        # leg's own sub-boundaries skipped the parts that own the road back
        # *in* (`leg_parts`) …
        if resume is not None and not g.st()["map"].startswith("RocketHideout_"):
            edge = boundary_index(resume)
            for sid, fn in parts:
                if boundary_index(sid) > edge:
                    break
                fn()
```

**边界**（第二趟的教训，也是这段代码里最要紧的一格）：回大路要走到**恰好自己的切点**，
不能多走 —— 第一版写成"把所有件都跑一遍"，于是玩家被送到 **B4F 东半 (17,15)**，而重试
还要跑 `back_to_the_lift`（它的第一跳在 **B4F 西半**），B4F 两半**只有电梯连得通**（M1037
§1.3）⇒ `no path (17,15) -> (3,3)`（`/tmp/m1041/segfix.log`）。改成"跑到切点为止"之后：
`segfix2`（`--from m18b_lift_key --until m19_poke_flute`）**PASS、90.2 s、2 白屏、exit 0**
（`/tmp/m1041/segfix2.log`）。

**检查点要不要跟着重抓？** 不要：**只动重试路径**（成功路径一行没变，33 个档是这趟重抓
自己产出的），而"重试路径"只有**段**会走到 —— 这正是并行门要跑的东西（M1038 §6 的先例：
`b1f_barrier_grunt` 也是"只动 `m18c_lift` 之后"）。第二趟并行就在这 33 个档上跑的 §6。

## 6. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `python3 -m py_compile scripts/playthrough_frlg.py` | ok | 本片 |
| m19 单腿（`--from m18_silph_scope --until m19_poke_flute`） | **PASS、exit 0、t=66.7 s**（32 战 / 1 白屏，8 趟里唯一一趟绿） | `/tmp/m1041/leg8.log`、`leg8/first-clear-report.json` |
| m18b→m19 段（`--from m18b_lift_key --until m19_poke_flute`） | **PASS、exit 0、t=90.2 s**（32 战 / 2 白屏，reached m18+m19） | `/tmp/m1041/segfix2.log`、`segfix2/first-clear-report.json` |
| 检查点重抓（19 里程碑 + 14 子边界） | **PASS、19/19、484 战 / 17 白屏 / 1911.1 s、33 档**（engine `81c257ce`） | `/tmp/m1041/capture-linear.log`、`scripts/playthrough-checkpoints/manifest.json` |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | **19/19（见 §6.1）** | `/tmp/m1041/parallel2.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（1.89 s） | `/tmp/m1041/evidence/unit-data.log` |
| `cargo test -p firered-app --lib` | **1509 passed / 0 failed / 11 ignored**（49.36 s） | `/tmp/m1041/evidence/unit-app.log` |
| 内容回归（`content_regression.py`） | **37/37 pass、0 fail**（63.4 s） | `/tmp/m1041/evidence/content.log`、`content-report.json` |

**没有跑**：`scripts/battery.sh`（作业单点名不跑）。

**父代理的完整电池（21 阶段）**：**全部阶段 PASS、30 分 34 秒**；`oracle` 905 s
（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough`
**332 s / 19/19**（battles 532 / whiteouts 11，只报）、`move_anim` 四层 PASS。
证据 `/tmp/m1041/battery/`，日志 `/tmp/m1041/battery-run.log`。

### 6.1 并行（`/tmp/m1041/parallel2.log`）

**19/19 全绿、exit 0**；计划 **10 段**（`--jobs 8`）、整场墙钟 **332.2 s（5.5 分）**、
`sum_segment_seconds` **1413.1 s**、最慢段 = `seg09_m18b_lift_key` **331.6 s**（10 段 > 8
路，有两段排队；整场 ≈ 最慢段），`battles 532 / whiteouts 11`（求和、只报不断言 —— RNG 不在
存档里）。

| 段 | from | until | 里程碑 | est(s) | 实测(s) | battles | whiteouts | 状态 |
|---|---|---|---|---|---|---|---|---|
| seg01_m05_dex | start | m05_dex | 5 | 27 | 26.2 | 8 | 2 | pass |
| seg02_m06_forest | m05_dex | m06_forest | 1 | 220 | 49.1 | 20 | 1 | pass |
| seg03_m08_route3 | m06_forest | m08_route3 | 2 | 133 | 134.3 | 96 | 2 | pass |
| seg04_m11a_grind | m08_route3 | m11a_grind | 1 | 199 | 102.2 | 93 | 0 | pass |
| seg05_m10a_kit | m11a_grind | m10a_kit | 1 | 234 | 253.4 | 201 | 2 | pass |
| seg06_m10b_caught | m10a_kit | m10b_caught | 0 | 32 | 25.1 | 7 | 0 | pass |
| seg07_m10c_grind | m10b_caught | m10c_grind | 0 | 505 | 111.3 | 13 | 0 | pass |
| seg08_m12_bill_ticket | m10c_grind | m12_bill_ticket | 2 | 222 | 288.0 | 33 | 0 | pass |
| seg09_m18b_lift_key | m12_bill_ticket | m18b_lift_key | 5 | 235 | 331.6 | 29 | 2 | pass |
| **seg10_m19_poke_flute** | m18b_lift_key | m19_poke_flute | **2** | 103 | **86.5** | 32 | 2 | **pass** |

`seg10` 就是本片的名字所在的那一段（m18 的尾巴 + 整条 m19）：**86.5 s、32 战、2 白屏、绿**。

### 6.2 稳定字段对拍（线性抓档那趟 vs 并行段）

| 里程碑 | map / x / y（线性 | 并行） | dex | 包尾 |
|---|---|---|---|
| m18_silph_scope | `RocketHideout_B4F (20,4)` \| `RocketHideout_B4F (20,4)` ✓ | [59,7] \| [59,7] ✓ | `LIFT_KEY/MOON_STONE/SILPH_SCOPE` 两份相同 ✓ |
| m19_poke_flute | `LavenderTown (6,5)` \| `LavenderTown (6,5)` ✓ | [65,7] \| [65,7] ✓ | `MOON_STONE/SILPH_SCOPE/POKE_FLUTE` 两份相同 ✓ |

不一样的只有 RNG 驱动的那些（money 26736 vs 22768、队伍等级/血线差一两级）——这正是
`playthrough_parallel.py` 的 `rng_note` 说的口径（随机流不在存档里，**只对拍 map/x/y 这类
稳定字段**）。

### 6.3 负例（更早的档必须红）

```
cp scripts/playthrough-checkpoints/m05_dex.json /tmp/m1041/ckpt-early/m18_silph_scope.json
python3 scripts/playthrough_frlg.py --checkpoints /tmp/m1041/ckpt-early \
    --from m18_silph_scope --until m19_poke_flute --output /tmp/m1041/negative
```

（结果见 `/tmp/m1041/negative.log`：拿 m05 的档冒充 m18 的起点 —— **exit 1**、
`m19_poke_flute: Replan: plan stale: m19 has no road from
('PalletTown_ProfessorOaksLab', 6, 4)`，三次重试都用尽。段从 `--from m18_silph_scope` 起跑时
m18 自己的腿不在段里（它只跑 m18 **之后**的里程碑），所以这条腿的第一跳就是"回彩虹市" ——
从大木研究所出发时它报"没有路"，正是要红的那个方向。）


## 7. 遗留（下一段从哪接）

m19 结束时玩家在 **紫堇镇中心门口 (6,5)**，拿着 **POKé FLUTE** 与 **SILPH SCOPE**。
用户清单第 3 条的下一格是**西尔佛公司 → 沼泽徽章**：

1. **西尔佛公司**（`SilphCo_1F..11F`）：门口那个守卫的闸是 `marowak_calmed`
   （`game.rs:31390`）—— **m19 已经把它打开了**；楼里是 **Card Key** 的电梯分层、
   **7F 的对手战**（`RIVAL_SILPH_CHARMANDER`，M783 的触发行）、**11F 的 Giovanni**
   （`BOSS_GIOVANNI_2`，胜后清 `FLAG_HIDE_SAFFRON_ROCKETS`）→ 萨哈市的火箭队消失。
2. **萨哈道馆**：11F 之后 `FLAG_HIDE_SAFFRON_ROCKETS` 置位 ⇒ m17 那条
   **"道馆门被故事锁"** 的断言会在这里红（这正是它的用途，见 m1033 notes §1.4/§5）——
   把它换成"进门 + 过传送阵"（走法在 m1033 notes §5，工具 `/tmp/m1033/probe/gym_pads.py`）。
3. **POKé FLUTE 的用处**还没走：12/16 号路的**卡比兽**（`Route12/scripts.inc` 的
   `…SnorlaxNoPokeFlute` 分支）——那两条路在后面（狩猎地带/双子岛）才需要。

**本片留下的账**：

* `docs/TEST_REGRESSION.md` 的里程碑清单、19/19 与档数（33）本片已一起改；`battery.sh` 的
  `playthrough` est 由 540 s 改成 **560 s**（最坏原子步的估计 505 s，实测整场 332.2 s）。
* **§5.1 的端口缺口**（`FLAG_RESCUED_MR_FUJI`）如果后续要修，动的是 `game.rs:77290`
  那一段（把三行旗标补上），与本片无关。
* **§5.8 的 m18 梯子修法只覆盖"醒来在镇/中心"这一种越界**。如果后续有段切在
  `m19a_out`/`m19b_lavender`/`m19c_tower` 上（比如 `--budget` 收紧到 <103 s），
  **m19 自己的梯子**也走同样的规则：`up_the_tower`/`the_ghost_and_the_flute` 里的
  `tower_climb` 是幂等的（认楼层号），`to_lavender` 认"已经越过它"；这一片**没有实测过**
  切在 m19 内部的段（计划 10 段里没切），是留给下一片的第一个抽查点。
* 塔里的**战斗骰子**是这条腿最大的方差源（八趟单腿里 1 白屏是常态，`seg10` 两趟都是
  2 白屏）：`tower_purify`（5F 的免费满治）＋紫堇的 5 个 SUPER_POTION 把它压住了，
  但队长一旦在 7F 三人面前倒下，还是要靠梯子重来。

## 8. 证据清单（`/tmp/m1041/`）

| 路径 | 内容 |
|---|---|
| `leg1.log` … `leg8.log`、`legN/first-clear-report.json` | 八趟单腿（每趟的红点与修法见 §4；leg8 = PASS） |
| `capture-linear.log`、`capture-linear/` | 检查点重抓（19 里程碑 + 14 子边界，33 档） |
| `parallel.log`、`parallel/segments/seg10_m19_poke_flute.log` | 第一趟并行（18/19，`seg10` 红：§5.8） |
| `segfix.log` / `segfix2.log`、`segfix2/first-clear-report.json` | §5.8 的两版修法与验证（第一版多走了一半地图；第二版 PASS 90.2 s） |
| `parallel2.log`、`parallel2/` | 第二趟并行（19/19，§6.1） |
| `probe/tower_route.py`、`probe/approach_check.py` | 塔的离线洪泛与"approach 可达性"检查（§1.3 的依据） |
| `evidence/unit-app.log`、`unit-data.log`、`content.log`、`content-report.json` | 门控日志（1509/321/37-37） |
